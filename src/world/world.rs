use std::collections::HashMap;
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

        // update the loaded chunks based on the player's current chunk position, unload chunks that are too far and load new chunks that are now in range
        let mut remeshed: Vec<IVec3> = Vec::new();
        let mut chunks_to_load: Vec<IVec3> = Vec::new();
        let mut chunks_to_unload: Vec<IVec3> = Vec::new();

        // load chunks that are in render distance but not currently loaded
        for x in player_chunk.x - PLAYER_RENDER_DISTANCE..=player_chunk.x + PLAYER_RENDER_DISTANCE {
            for y in player_chunk.y - PLAYER_RENDER_DISTANCE..=player_chunk.y + PLAYER_RENDER_DISTANCE {
                for z in player_chunk.z - PLAYER_RENDER_DISTANCE..=player_chunk.z + PLAYER_RENDER_DISTANCE {
                    let chunk_pos: IVec3 = IVec3::new(x, y, z);
                    if !self.chunks.contains_key(&chunk_pos) {
                        chunks_to_load.push(chunk_pos);
                    }
                }
            }
        }
        // unload chunks that are outside the render distance and currently loaded
        for chunk_pos in self.chunks.keys() {
            if (chunk_pos.x - player_chunk.x).abs() > PLAYER_RENDER_DISTANCE
                || (chunk_pos.y - player_chunk.y).abs() > PLAYER_RENDER_DISTANCE
                || (chunk_pos.z - player_chunk.z).abs() > PLAYER_RENDER_DISTANCE
            {
                chunks_to_unload.push(*chunk_pos);
            }
        }
        // unload and load chunks
        for pos in chunks_to_unload {
            self.chunks.remove(&pos);
            self.meshes.remove(&pos);
        }

        for pos in chunks_to_load {
            let neighbours: [IVec3; 6] = [
                IVec3::new(1,0,0), IVec3::new(-1,0,0),
                IVec3::new(0,1,0), IVec3::new(0,-1,0),
                IVec3::new(0,0,1), IVec3::new(0,0,-1),
            ];

                // collect the neighbours that need remeshing
                let mut to_remesh: Vec<IVec3> = Vec::new();
                for offset in neighbours {
                    let neighbour_pos = pos + offset;
                    if self.chunks.contains_key(&neighbour_pos) {
                        to_remesh.push(neighbour_pos);
                    }
                }
                // mesh the new chunk and add it to the meshes
                let has_solid: bool = self.generate_chunk(pos);
                if has_solid {
                    let mut mesh = ChunkMesh::new();
                    mesh.build_mesh(&self.chunks[&pos], &self.chunks);
                    self.meshes.insert(pos, mesh);
                }
                remeshed.push(pos);

                // remesh the chunk and its neighbours
                for neighbour_pos in to_remesh {
                    if self.chunks[&neighbour_pos].has_solid {
                        let mut mesh = ChunkMesh::new();
                        mesh.build_mesh(&self.chunks[&neighbour_pos], &self.chunks);
                        self.meshes.insert(neighbour_pos, mesh);
                    }
                    remeshed.push(neighbour_pos);
                }
        }
        remeshed
    }
    
    
    pub fn get_chunk_data(&self, chunk_pos: IVec3) -> &ChunkMesh {
        // get the mesh data for a chunk at the given position
        &self.meshes[&chunk_pos]
    }
}
