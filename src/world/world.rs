use std::collections::HashMap;
use glam::IVec3;
use rand::RngExt;
use crate::world::chunk::Chunk;
use crate::world::chunk::ChunkMesh;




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

}
