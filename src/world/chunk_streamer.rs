use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

use glam::IVec3;

use crate::player::PLAYER_RENDER_DISTANCE;
use crate::world::chunk::{Chunk, ChunkMesh};
use crate::world::world::World;

const MAX_WORKERS: usize = 4;

#[derive(Clone, Copy)]
enum PendingJob {
    Generate(IVec3),
    Mesh(IVec3, u64),
}

#[derive(Clone, Copy)]
enum ResultKind {
    Generated,
    Meshed,
}

struct WorkerTask {
    pos: IVec3,
    revision: u64,
    kind: ResultKind,
    seed: u32,
    chunk: Option<Chunk>,
    neighbours: HashMap<IVec3, Chunk>,
}

struct WorkerResult {
    pos: IVec3,
    revision: u64,
    kind: ResultKind,
    chunk: Option<Chunk>,
    mesh: Option<ChunkMesh>,
}

struct WorkerPool {
    job_sender: Option<Sender<WorkerTask>>,
    result_receiver: Receiver<WorkerResult>,
    handles: Vec<JoinHandle<()>>,
}

impl WorkerPool {
    fn new(worker_count: usize) -> Self {
        let (job_sender, job_receiver) = mpsc::channel::<WorkerTask>();
        let (result_sender, result_receiver) = mpsc::channel::<WorkerResult>();
        let job_receiver = Arc::new(Mutex::new(job_receiver));
        let mut handles = Vec::with_capacity(worker_count);

        for worker_id in 0..worker_count {
            let job_receiver = Arc::clone(&job_receiver);
            let result_sender = result_sender.clone();
            let handle = thread::Builder::new()
                .name(format!("chunk-worker-{worker_id}"))
                .spawn(move || loop {
                    let task = {
                        let receiver = job_receiver.lock().unwrap();
                        receiver.recv()
                    };
                    let Ok(task) = task else {
                        break;
                    };

                    let generated = matches!(task.kind, ResultKind::Generated);
                    let mut chunk = task.chunk.unwrap_or_else(|| Chunk::new(task.pos));
                    if generated {
                        chunk.generate_terrain(task.seed);
                    }

                    let mesh = if chunk.has_solid {
                        let mut chunks = task.neighbours;
                        chunks.insert(task.pos, chunk.clone());
                        let mut mesh = ChunkMesh::new();
                        mesh.build_mesh(&chunk, &chunks);
                        Some(mesh)
                    } else {
                        None
                    };

                    let result = WorkerResult {
                        pos: task.pos,
                        revision: task.revision,
                        kind: task.kind,
                        chunk: generated.then_some(chunk),
                        mesh,
                    };
                    if result_sender.send(result).is_err() {
                        break;
                    }
                })
                .expect("failed to start chunk worker");
            handles.push(handle);
        }

        Self {
            job_sender: Some(job_sender),
            result_receiver,
            handles,
        }
    }

    fn submit(&self, task: WorkerTask) -> bool {
        self.job_sender
            .as_ref()
            .is_some_and(|sender| sender.send(task).is_ok())
    }
}

impl Drop for WorkerPool {
    fn drop(&mut self) {
        self.job_sender.take();
        for handle in self.handles.drain(..) {
            let _ = handle.join();
        }
    }
}

pub struct ChunkStreamer {
    workers: WorkerPool,
    worker_count: usize,
    player_chunk: Option<IVec3>,
    desired: HashSet<IVec3>,
    pending: VecDeque<PendingJob>,
    queued_generations: HashSet<IVec3>,
    generating: HashSet<IVec3>,
    latest_mesh_revision: HashMap<IVec3, u64>,
    next_revision: u64,
    in_flight: usize,
}

impl ChunkStreamer {
    pub fn new() -> Self {
        let worker_count = thread::available_parallelism()
            .map(|count| count.get().saturating_sub(1).clamp(1, MAX_WORKERS))
            .unwrap_or(2);

        Self {
            workers: WorkerPool::new(worker_count),
            worker_count,
            player_chunk: None,
            desired: HashSet::new(),
            pending: VecDeque::new(),
            queued_generations: HashSet::new(),
            generating: HashSet::new(),
            latest_mesh_revision: HashMap::new(),
            next_revision: 0,
            in_flight: 0,
        }
    }

    pub fn update(&mut self, world: &mut World, player_chunk: IVec3) -> Vec<IVec3> {
        let mut changed = Vec::new();

        if self.player_chunk != Some(player_chunk) {
            self.player_chunk = Some(player_chunk);
            self.reconcile_region(world, player_chunk, &mut changed);
        }

        self.collect_results(world, &mut changed);
        self.dispatch_jobs(world);
        let mut seen = HashSet::with_capacity(changed.len());
        changed.retain(|pos| seen.insert(*pos));
        changed
    }

    fn reconcile_region(
        &mut self,
        world: &mut World,
        player_chunk: IVec3,
        changed: &mut Vec<IVec3>,
    ) {
        self.desired.clear();
        for x in player_chunk.x - PLAYER_RENDER_DISTANCE..=player_chunk.x + PLAYER_RENDER_DISTANCE {
            for y in
                player_chunk.y - PLAYER_RENDER_DISTANCE..=player_chunk.y + PLAYER_RENDER_DISTANCE
            {
                for z in player_chunk.z - PLAYER_RENDER_DISTANCE
                    ..=player_chunk.z + PLAYER_RENDER_DISTANCE
                {
                    self.desired.insert(IVec3::new(x, y, z));
                }
            }
        }

        let unloaded: Vec<IVec3> = world
            .chunks
            .keys()
            .filter(|pos| !self.desired.contains(pos))
            .copied()
            .collect();
        for pos in unloaded {
            world.chunks.remove(&pos);
            world.meshes.remove(&pos);
            changed.push(pos);
        }

        self.pending.retain(|job| self.desired.contains(&job.pos()));
        self.queued_generations
            .retain(|pos| self.desired.contains(pos));
        self.latest_mesh_revision
            .retain(|pos, _| self.desired.contains(pos));

        let mut missing: Vec<IVec3> = self
            .desired
            .iter()
            .filter(|pos| {
                !world.chunks.contains_key(pos)
                    && !self.queued_generations.contains(pos)
                    && !self.generating.contains(pos)
            })
            .copied()
            .collect();
        missing.sort_unstable_by_key(|pos| distance_squared(*pos, player_chunk));

        for pos in missing {
            self.queued_generations.insert(pos);
            self.pending.push_back(PendingJob::Generate(pos));
        }
    }

    fn collect_results(&mut self, world: &mut World, changed: &mut Vec<IVec3>) {
        loop {
            let result = match self.workers.result_receiver.try_recv() {
                Ok(result) => result,
                Err(TryRecvError::Empty | TryRecvError::Disconnected) => break,
            };
            self.in_flight = self.in_flight.saturating_sub(1);

            match result.kind {
                ResultKind::Generated => {
                    self.generating.remove(&result.pos);
                    if !self.desired.contains(&result.pos) || world.chunks.contains_key(&result.pos)
                    {
                        continue;
                    }

                    if let Some(chunk) = result.chunk {
                        world.chunks.insert(result.pos, chunk);
                        match result.mesh {
                            Some(mesh) => {
                                world.meshes.insert(result.pos, mesh);
                            }
                            None => {
                                world.meshes.remove(&result.pos);
                            }
                        }
                        changed.push(result.pos);

                        for pos in affected_chunks(result.pos) {
                            if world.chunks.get(&pos).is_some_and(|chunk| chunk.has_solid) {
                                self.queue_mesh(pos);
                            }
                        }
                    }
                }
                ResultKind::Meshed => {
                    if !self.desired.contains(&result.pos)
                        || self.latest_mesh_revision.get(&result.pos) != Some(&result.revision)
                    {
                        continue;
                    }

                    match result.mesh {
                        Some(mesh) if !mesh.indices.is_empty() => {
                            world.meshes.insert(result.pos, mesh);
                        }
                        _ => {
                            world.meshes.remove(&result.pos);
                        }
                    }
                    changed.push(result.pos);
                }
            }
        }
    }

    fn dispatch_jobs(&mut self, world: &World) {
        while self.in_flight < self.worker_count {
            let Some(job) = self.next_valid_job(world) else {
                break;
            };
            let task = match job {
                PendingJob::Generate(pos) => {
                    self.generating.insert(pos);
                    WorkerTask {
                        pos,
                        revision: 0,
                        kind: ResultKind::Generated,
                        seed: world.seed,
                        chunk: None,
                        neighbours: neighbour_snapshot(world, pos),
                    }
                }
                PendingJob::Mesh(pos, revision) => {
                    let Some(chunk) = world.chunks.get(&pos).cloned() else {
                        continue;
                    };
                    WorkerTask {
                        pos,
                        revision,
                        kind: ResultKind::Meshed,
                        seed: world.seed,
                        chunk: Some(chunk),
                        neighbours: neighbour_snapshot(world, pos),
                    }
                }
            };

            if self.workers.submit(task) {
                self.in_flight += 1;
            } else {
                break;
            }
        }
    }

    fn next_valid_job(&mut self, world: &World) -> Option<PendingJob> {
        while let Some(job) = self.pending.pop_front() {
            match job {
                PendingJob::Mesh(pos, revision) => {
                    if self.desired.contains(&pos)
                        && self.latest_mesh_revision.get(&pos) == Some(&revision)
                        && world.chunks.contains_key(&pos)
                    {
                        return Some(job);
                    }
                }
                PendingJob::Generate(pos) => {
                    self.queued_generations.remove(&pos);
                    if self.desired.contains(&pos)
                        && !world.chunks.contains_key(&pos)
                        && !self.generating.contains(&pos)
                    {
                        return Some(job);
                    }
                }
            }
        }
        None
    }

    fn queue_mesh(&mut self, pos: IVec3) {
        self.next_revision = self.next_revision.wrapping_add(1);
        self.latest_mesh_revision.insert(pos, self.next_revision);
        self.pending
            .push_front(PendingJob::Mesh(pos, self.next_revision));
    }
}

impl PendingJob {
    fn pos(self) -> IVec3 {
        match self {
            Self::Generate(pos) | Self::Mesh(pos, _) => pos,
        }
    }
}

fn neighbour_snapshot(world: &World, pos: IVec3) -> HashMap<IVec3, Chunk> {
    affected_chunks(pos)
        .into_iter()
        .filter_map(|neighbour| {
            world
                .chunks
                .get(&neighbour)
                .cloned()
                .map(|chunk| (neighbour, chunk))
        })
        .collect()
}

fn affected_chunks(pos: IVec3) -> [IVec3; 7] {
    [
        pos,
        pos + IVec3::X,
        pos - IVec3::X,
        pos + IVec3::Y,
        pos - IVec3::Y,
        pos + IVec3::Z,
        pos - IVec3::Z,
    ]
}

fn distance_squared(left: IVec3, right: IVec3) -> i64 {
    let x = i64::from(left.x) - i64::from(right.x);
    let y = i64::from(left.y) - i64::from(right.y);
    let z = i64::from(left.z) - i64::from(right.z);
    x * x + y * y + z * z
}
