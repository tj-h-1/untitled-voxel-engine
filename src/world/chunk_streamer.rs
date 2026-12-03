use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

use glam::{IVec2, IVec3};

use crate::player::PLAYER_RENDER_DISTANCE;
use crate::world::block::Voxel;
use crate::world::chunk::{
    AMBIENT_OCCLUSION_RADIUS, CHUNK_LEN, Chunk, ChunkMesh, TerrainHeights,
    terrain_heights_for_chunk,
};
use crate::world::world::World;

const MAX_WORKERS: usize = 4;

#[derive(Clone, Copy)]
enum PendingJob {
    Generate(IVec3),
    Mesh(IVec3, u64, bool),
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
    chunk: Option<Arc<Chunk>>,
    neighbours: HashMap<IVec3, Arc<Chunk>>,
    voxel_overrides: Vec<(IVec3, Voxel)>,
    terrain_heights: Arc<TerrainHeights>,
}

struct WorkerResult {
    pos: IVec3,
    revision: u64,
    kind: ResultKind,
    chunk: Option<Arc<Chunk>>,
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
                    let mut chunk =
                        task.chunk.unwrap_or_else(|| Arc::new(Chunk::new(task.pos)));
                    if generated {
                        let chunk = Arc::make_mut(&mut chunk);
                        chunk.generate_terrain_with_heights(&task.terrain_heights);
                        for (local_coords, voxel) in &task.voxel_overrides {
                            chunk.set_voxel(*local_coords, *voxel);
                        }
                    }

                    let mesh = if chunk.has_solid {
                        let mut chunks = task.neighbours;
                        chunks.insert(task.pos, Arc::clone(&chunk));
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
    terrain_columns: HashMap<IVec2, i32>,
    terrain_heights: HashMap<IVec2, Arc<TerrainHeights>>,
    pending: VecDeque<PendingJob>,
    queued_generations: HashSet<IVec3>,
    generating: HashSet<IVec3>,
    queued_mesh_jobs: HashMap<IVec3, (u64, bool)>,
    latest_mesh_revision: HashMap<IVec3, u64>,
    next_revision: u64,
    in_flight: usize,
    completed_generations: usize,
    completed_meshes: usize,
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
            terrain_columns: HashMap::new(),
            terrain_heights: HashMap::new(),
            pending: VecDeque::new(),
            queued_generations: HashSet::new(),
            generating: HashSet::new(),
            queued_mesh_jobs: HashMap::new(),
            latest_mesh_revision: HashMap::new(),
            next_revision: 0,
            in_flight: 0,
            completed_generations: 0,
            completed_meshes: 0,
        }
    }

    pub fn take_completed_counts(&mut self) -> (usize, usize) {
        (
            std::mem::take(&mut self.completed_generations),
            std::mem::take(&mut self.completed_meshes),
        )
    }

    pub fn voxel_edited(&mut self, world: &World, voxel_pos: IVec3) {
        let changed_chunk = World::chunk_coords_for_voxel(voxel_pos);
        self.queue_edited_chunk_mesh(world, changed_chunk);

        let chunk_len = CHUNK_LEN as i32;
        let local = IVec3::new(
            voxel_pos.x.rem_euclid(chunk_len),
            voxel_pos.y.rem_euclid(chunk_len),
            voxel_pos.z.rem_euclid(chunk_len),
        );
        let (x_offsets, x_count) = affected_axis_offsets(local.x);
        let (y_offsets, y_count) = affected_axis_offsets(local.y);
        let (z_offsets, z_count) = affected_axis_offsets(local.z);
        for &x in &x_offsets[..x_count] {
            for &y in &y_offsets[..y_count] {
                for &z in &z_offsets[..z_count] {
                    if x != 0 || y != 0 || z != 0 {
                        self.queue_solid_chunk_mesh(
                            world,
                            changed_chunk + IVec3::new(x, y, z),
                        );
                    }
                }
            }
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
        let columns = horizontal_region(player_chunk);
        self.terrain_columns
            .retain(|column, _| columns.contains(column));
        self.terrain_heights
            .retain(|column, _| columns.contains(column));
        for column in &columns {
            if !self.terrain_heights.contains_key(column) {
                let heights = Arc::new(terrain_heights_for_chunk(
                    column.x,
                    column.y,
                    world.seed,
                ));
                let top_y = heights
                    .iter()
                    .copied()
                    .max()
                    .unwrap()
                    .div_euclid(CHUNK_LEN as i32);
                self.terrain_heights.insert(*column, heights);
                self.terrain_columns.insert(*column, top_y);
            }
            let top_y = self.terrain_columns[column];
            world.set_terrain_column_top(*column, top_y);
        }
        world.retain_terrain_columns(&columns);
        self.desired = desired_region(player_chunk, &columns, &self.terrain_columns);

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
        self.queued_mesh_jobs
            .retain(|pos, _| self.desired.contains(pos));

        let missing: Vec<IVec3> = self
            .desired
            .iter()
            .filter(|pos| {
                !world.chunks.contains_key(pos)
                    && !self.queued_generations.contains(pos)
                    && !self.generating.contains(pos)
            })
            .copied()
            .collect();
        for pos in missing {
            self.queued_generations.insert(pos);
            self.pending.push_back(PendingJob::Generate(pos));
        }
        prioritize_pending_jobs(&mut self.pending, player_chunk);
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
                        self.completed_generations += 1;
                        world.chunks.insert(result.pos, chunk);
                        match result.mesh {
                            Some(mesh) => {
                                self.completed_meshes += 1;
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

                    self.completed_meshes += 1;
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
            let column = IVec2::new(job.pos().x, job.pos().z);
            let terrain_heights = Arc::clone(
                self.terrain_heights
                    .get(&column)
                    .expect("desired chunks have cached terrain heights"),
            );
            let task = match job {
                PendingJob::Generate(pos) => {
                    self.generating.insert(pos);
                    WorkerTask {
                        pos,
                        revision: 0,
                        kind: ResultKind::Generated,
                        chunk: None,
                        neighbours: neighbour_snapshot(world, pos),
                        voxel_overrides: world.voxel_overrides_for_chunk(pos),
                        terrain_heights,
                    }
                }
                PendingJob::Mesh(pos, revision, _) => {
                    let Some(chunk) = world.chunks.get(&pos).cloned() else {
                        continue;
                    };
                    WorkerTask {
                        pos,
                        revision,
                        kind: ResultKind::Meshed,
                        chunk: Some(chunk),
                        neighbours: neighbour_snapshot(world, pos),
                        voxel_overrides: Vec::new(),
                        terrain_heights,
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
                PendingJob::Mesh(pos, revision, _) => {
                    if self.queued_mesh_jobs.get(&pos).map(|queued| queued.0) != Some(revision) {
                        continue;
                    }
                    self.queued_mesh_jobs.remove(&pos);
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
        self.enqueue_mesh(pos, false);
    }

    fn queue_urgent_mesh(&mut self, pos: IVec3) {
        self.enqueue_mesh(pos, true);
    }

    fn enqueue_mesh(&mut self, pos: IVec3, urgent: bool) {
        if let Some((_, queued_urgent)) = self.queued_mesh_jobs.get(&pos) {
            if *queued_urgent || !urgent {
                return;
            }
        }

        self.next_revision = self.next_revision.wrapping_add(1);
        self.latest_mesh_revision.insert(pos, self.next_revision);
        self.queued_mesh_jobs
            .insert(pos, (self.next_revision, urgent));
        let job = PendingJob::Mesh(pos, self.next_revision, urgent);
        if urgent {
            self.pending.push_front(job);
        } else {
            self.pending.push_back(job);
        }
    }

    fn queue_edited_chunk_mesh(&mut self, world: &World, pos: IVec3) {
        if self.desired.contains(&pos) && world.chunks.contains_key(&pos) {
            self.queue_urgent_mesh(pos);
        }
    }

    fn queue_solid_chunk_mesh(&mut self, world: &World, pos: IVec3) {
        if self.desired.contains(&pos)
            && world.chunks.get(&pos).is_some_and(|chunk| chunk.has_solid)
        {
            self.queue_urgent_mesh(pos);
        }
    }
}

impl PendingJob {
    fn pos(self) -> IVec3 {
        match self {
            Self::Generate(pos) | Self::Mesh(pos, _, _) => pos,
        }
    }
}

fn neighbour_snapshot(world: &World, pos: IVec3) -> HashMap<IVec3, Arc<Chunk>> {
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

fn affected_chunks(pos: IVec3) -> [IVec3; 27] {
    std::array::from_fn(|index| {
        let x = (index / 9) as i32 - 1;
        let y = ((index / 3) % 3) as i32 - 1;
        let z = (index % 3) as i32 - 1;
        pos + IVec3::new(x, y, z)
    })
}

fn affected_axis_offsets(local: i32) -> ([i32; 3], usize) {
    let mut offsets = [0; 3];
    let mut count = 1;
    let chunk_len = CHUNK_LEN as i32;

    if local < AMBIENT_OCCLUSION_RADIUS {
        offsets[count] = -1;
        count += 1;
    }
    if local >= chunk_len - AMBIENT_OCCLUSION_RADIUS {
        offsets[count] = 1;
        count += 1;
    }

    (offsets, count)
}

fn prioritize_pending_jobs(pending: &mut VecDeque<PendingJob>, player_chunk: IVec3) {
    let mut urgent_mesh_jobs = VecDeque::new();
    let mut generation_jobs = Vec::new();
    let mut mesh_jobs = Vec::new();
    for job in pending.drain(..) {
        match job {
            PendingJob::Generate(_) => generation_jobs.push(job),
            PendingJob::Mesh(_, _, true) => urgent_mesh_jobs.push_back(job),
            PendingJob::Mesh(_, _, false) => mesh_jobs.push(job),
        }
    }

    generation_jobs.sort_unstable_by_key(|job| generation_priority(job.pos(), player_chunk));
    mesh_jobs.sort_unstable_by_key(|job| generation_priority(job.pos(), player_chunk));
    pending.extend(urgent_mesh_jobs);
    pending.extend(generation_jobs);
    pending.extend(mesh_jobs);
}

fn generation_priority(pos: IVec3, player_chunk: IVec3) -> (i128, i64, i32) {
    let dx = i128::from(pos.x) - i128::from(player_chunk.x);
    let dz = i128::from(pos.z) - i128::from(player_chunk.z);
    let horizontal_distance = dx * dx + dz * dz;
    let vertical_distance = (i64::from(pos.y) - i64::from(player_chunk.y)).abs();

    (horizontal_distance, vertical_distance, pos.y)
}

fn horizontal_region(player_chunk: IVec3) -> HashSet<IVec2> {
    let radius = PLAYER_RENDER_DISTANCE;
    let min_x = player_chunk.x.saturating_sub(radius);
    let max_x = player_chunk.x.saturating_add(radius);
    let min_z = player_chunk.z.saturating_sub(radius);
    let max_z = player_chunk.z.saturating_add(radius);
    let radius_squared = i64::from(radius) * i64::from(radius);
    let mut columns = HashSet::new();

    for x in min_x..=max_x {
        for z in min_z..=max_z {
            let dx = i64::from(x) - i64::from(player_chunk.x);
            let dz = i64::from(z) - i64::from(player_chunk.z);
            if dx * dx + dz * dz > radius_squared {
                continue;
            }

            columns.insert(IVec2::new(x, z));
        }
    }

    columns
}

fn desired_region(
    player_chunk: IVec3,
    columns: &HashSet<IVec2>,
    terrain_columns: &HashMap<IVec2, i32>,
) -> HashSet<IVec3> {
    let radius = PLAYER_RENDER_DISTANCE;
    let min_y = player_chunk.y.saturating_sub(radius);
    let max_y = player_chunk.y.saturating_add(radius);
    let mut desired = HashSet::new();

    for column in columns {
        let Some(&terrain_top_y) = terrain_columns.get(column) else {
            continue;
        };
        let column_max_y = max_y.min(terrain_top_y);
        if min_y > column_max_y {
            continue;
        }

        for y in min_y..=column_max_y {
            desired.insert(IVec3::new(column.x, y, column.y));
        }
    }

    desired
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn desired_region_uses_horizontal_radius_and_skips_empty_upper_sections() {
        let player_chunk = IVec3::new(0, 4, 0);
        let columns = horizontal_region(player_chunk);
        let terrain_columns = columns
            .iter()
            .map(|column| (*column, crate::world::chunk::MAX_TERRAIN_CHUNK_Y))
            .collect();
        let desired = desired_region(player_chunk, &columns, &terrain_columns);

        assert_eq!(desired.len(), 317 * 15);
        assert!(desired.contains(&IVec3::new(10, 4, 0)));
        assert!(!desired.contains(&IVec3::new(10, 4, 1)));
        assert!(desired.contains(&IVec3::new(
            0,
            crate::world::chunk::MAX_TERRAIN_CHUNK_Y,
            0
        )));
        assert!(!desired.contains(&IVec3::new(
            0,
            crate::world::chunk::MAX_TERRAIN_CHUNK_Y + 1,
            0
        )));
        assert!(!desired.contains(&IVec3::new(0, -7, 0)));
    }

    #[test]
    fn desired_region_is_empty_above_the_vertical_render_range_of_terrain() {
        let player_chunk = IVec3::new(
            0,
            crate::world::chunk::MAX_TERRAIN_CHUNK_Y + PLAYER_RENDER_DISTANCE + 1,
            0,
        );
        let columns = horizontal_region(player_chunk);
        let terrain_columns = columns
            .iter()
            .map(|column| (*column, crate::world::chunk::MAX_TERRAIN_CHUNK_Y))
            .collect();
        let desired = desired_region(player_chunk, &columns, &terrain_columns);

        assert!(desired.is_empty());
    }

    #[test]
    fn desired_region_stops_at_each_columns_local_terrain_top() {
        let player_chunk = IVec3::new(0, 4, 0);
        let columns = horizontal_region(player_chunk);
        let terrain_columns = columns.iter().map(|column| (*column, 2)).collect();
        let desired = desired_region(player_chunk, &columns, &terrain_columns);

        assert_eq!(desired.len(), 317 * 9);
        assert!(desired.contains(&IVec3::new(0, 2, 0)));
        assert!(!desired.contains(&IVec3::new(0, 3, 0)));
    }

    #[test]
    fn neighbour_snapshots_share_chunk_allocations() {
        let mut world = World::new();
        let chunk = Arc::new(Chunk::new(IVec3::ZERO));
        let original = Arc::clone(&chunk);
        world.chunks.insert(IVec3::ZERO, chunk);

        let snapshot = neighbour_snapshot(&world, IVec3::ZERO);

        assert!(Arc::ptr_eq(&snapshot[&IVec3::ZERO], &original));
    }

    #[test]
    fn affected_chunk_set_includes_diagonals_for_ambient_occlusion() {
        let affected = affected_chunks(IVec3::ZERO);

        assert_eq!(affected.len(), 27);
        assert!(affected.contains(&IVec3::new(1, 1, 1)));
        assert!(affected.contains(&IVec3::new(-1, -1, -1)));
    }

    #[test]
    fn ambient_occlusion_edit_invalidation_stops_at_its_sampling_radius() {
        assert_eq!(affected_axis_offsets(2), ([0, -1, 0], 2));
        assert_eq!(affected_axis_offsets(3), ([0, 0, 0], 1));
        assert_eq!(affected_axis_offsets(13), ([0, 1, 0], 2));
    }

    #[test]
    fn pending_generation_is_prioritized_near_the_current_player_column() {
        let player_chunk = IVec3::new(0, 4, 0);
        let mut pending = VecDeque::from([
            PendingJob::Generate(IVec3::new(10, 4, 0)),
            PendingJob::Generate(IVec3::new(1, 4, 0)),
            PendingJob::Generate(IVec3::new(0, 3, 0)),
            PendingJob::Mesh(IVec3::new(10, 4, 0), 1, false),
            PendingJob::Mesh(IVec3::new(10, 4, 0), 2, true),
            PendingJob::Generate(player_chunk),
        ]);

        prioritize_pending_jobs(&mut pending, player_chunk);

        assert!(matches!(
            pending.pop_front(),
            Some(PendingJob::Mesh(_, _, true))
        ));
        assert!(matches!(
            pending.pop_front(),
            Some(PendingJob::Generate(pos)) if pos == player_chunk
        ));
        assert!(matches!(
            pending.pop_front(),
            Some(PendingJob::Generate(pos)) if pos == IVec3::new(0, 3, 0)
        ));
        assert!(matches!(
            pending.pop_front(),
            Some(PendingJob::Generate(pos)) if pos == IVec3::new(1, 4, 0)
        ));
        assert!(matches!(
            pending.pop_front(),
            Some(PendingJob::Generate(pos)) if pos == IVec3::new(10, 4, 0)
        ));
        assert!(matches!(
            pending.pop_front(),
            Some(PendingJob::Mesh(_, _, false))
        ));
    }
}
