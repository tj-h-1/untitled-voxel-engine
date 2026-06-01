use std::collections::HashMap;
use std::collections::HashSet;
use glam::IVec3;
use rand::RngExt;
use crate::world::chunk::Chunk;
use crate::world::chunk::ChunkMesh;
use crate::player::PLAYER_RENDER_DISTANCE;




pub struct World {

    pub chunks: HashMap<IVec3, Chunk>,
    pub meshes: HashMap<IVec3, ChunkMesh>,
    pub seed: u32,
}

impl World {

    pub fn new() -> World {
        Self {
            chunks: HashMap::new(),
            meshes: HashMap::new(),
            seed: 0,
        }
    }

    pub fn generate_seed(&mut self) {
        // generate a random seed for terrain generation
        self.seed = rand::rng().random();
        println!("Generated seed: {}", self.seed);
    }

    pub fn generate_chunk(&mut self, chunk_pos: IVec3) -> bool {
        // generate a chunk at the given position
        let mut chunk: Chunk = Chunk::new(chunk_pos);
        let has_solid: bool = chunk.generate_terrain(self.seed);
        self.chunks.insert(chunk_pos, chunk);
        has_solid
    }

    pub fn update(&mut self, player_chunk: IVec3) -> Vec<IVec3> {
        let mut remeshed: Vec<IVec3> = Vec::new();
        let mut chunks_to_load: Vec<IVec3> = Vec::new();
        let mut chunks_to_unload: Vec<IVec3> = Vec::new();
        
        for x in player_chunk.x - PLAYER_RENDER_DISTANCE..=player_chunk.x + PLAYER_RENDER_DISTANCE {
            for y in player_chunk.y - PLAYER_RENDER_DISTANCE..=player_chunk.y + PLAYER_RENDER_DISTANCE {
                for z in player_chunk.z - PLAYER_RENDER_DISTANCE..=player_chunk.z + PLAYER_RENDER_DISTANCE {
                    let chunk_pos = IVec3::new(x, y, z);
                    if !self.chunks.contains_key(&chunk_pos) {
                        chunks_to_load.push(chunk_pos);
                    }
                }
            }
        }
    
        for chunk_pos in self.chunks.keys() {
            if (chunk_pos.x - player_chunk.x).abs() > PLAYER_RENDER_DISTANCE
                || (chunk_pos.y - player_chunk.y).abs() > PLAYER_RENDER_DISTANCE
                || (chunk_pos.z - player_chunk.z).abs() > PLAYER_RENDER_DISTANCE
            {
                chunks_to_unload.push(*chunk_pos);
            }
        }
    
        for pos in chunks_to_unload {
            self.chunks.remove(&pos);
            self.meshes.remove(&pos);
        }
    
        let neighbours: [IVec3; 6] = [
            IVec3::new(1, 0, 0), IVec3::new(-1, 0, 0),
            IVec3::new(0, 1, 0), IVec3::new(0, -1, 0),
            IVec3::new(0, 0, 1), IVec3::new(0, 0, -1),
        ];
    
        // Pass 1: generate all new chunks first so neighbours exist when meshing
        let mut to_remesh: HashSet<IVec3> = HashSet::new();
        for pos in chunks_to_load {
            self.generate_chunk(pos);
            to_remesh.insert(pos);
            for offset in neighbours {
                let neighbour_pos = pos + offset;
                if self.chunks.contains_key(&neighbour_pos) {
                    to_remesh.insert(neighbour_pos);
                }
            }
        }
    
        // Pass 2: mesh everything now that all chunks are present
        for pos in to_remesh {
            if self.chunks[&pos].has_solid {
                let mut mesh = ChunkMesh::new();
                mesh.build_mesh(&self.chunks[&pos], &self.chunks);
                self.meshes.insert(pos, mesh);
            }
            remeshed.push(pos);
        }
    
        remeshed
    }

    pub fn get_chunk_data(&self, chunk_pos: IVec3) -> &ChunkMesh {
        // get the mesh data for a chunk at the given position
        &self.meshes[&chunk_pos]
    }
}
