use std::collections::HashMap;
use glam::IVec3;
use rand::RngExt;
use crate::chunk::Chunk;
use crate::chunk::ChunkMesh;


const WORLD_SIZE: i32 = 16; // number of chunks in each dimension (total chunks = WORLD_SIZE^3)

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

    pub fn generate_chunk(&mut self, chunk_pos: IVec3) {
        // generate a chunk at the given position
        let mut chunk: Chunk = Chunk::new(chunk_pos);
        chunk.generate_terrain(self.seed);
        self.chunks.insert(chunk_pos, chunk);
    }

    pub fn build_meshes(&mut self) {
        // build meshes for all chunks in the world
        for (pos, chunk) in &self.chunks {
            let mut mesh = ChunkMesh::new();
            mesh.build_mesh(&chunk, &self.chunks);
            self.meshes.insert(*pos, mesh);
        }
    }

    pub fn build_chunks(&mut self) {
        // build all chunks in the world
        for x in 0..WORLD_SIZE {
            for y in 0..WORLD_SIZE {
                for z in 0..16 {
                    let chunk_pos: IVec3 = IVec3::new(x, y, z);
                    self.generate_chunk(chunk_pos);
                }
            }
        }
    }
}
