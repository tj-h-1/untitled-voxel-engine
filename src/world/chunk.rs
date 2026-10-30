use glam::IVec3;

use noise::Perlin;
use noise::Simplex;
use noise::NoiseFn;

use std::collections::HashMap;

use crate::renderer::vertex::Vertex;
use crate::world::block::Voxel;
use crate::world::block::BLOCK_AIR;
use crate::world::block::BLOCK_GRASS;
use crate::world::block::BLOCK_DIRT;
use crate::world::block::BLOCK_STONE;
use crate::world::block::block_color;

pub const CHUNK_LEN: usize = 16;
const CHUNK_SIZE: usize = CHUNK_LEN * CHUNK_LEN * CHUNK_LEN;

#[derive(Clone)]
pub struct Chunk {

    // chunk coordinates in world space
    pub coords: IVec3,
    pub voxels: [Voxel; CHUNK_SIZE],
    pub has_solid: bool,
}

impl Chunk {
    
    pub fn new(coords: IVec3) -> Self {
        Self {
            coords,
            voxels: [BLOCK_AIR; CHUNK_SIZE],
            has_solid: false,
        }
    }

    pub fn is_in_bounds(local_coords: IVec3) -> bool {

        return local_coords.cmplt(IVec3::splat(CHUNK_LEN as i32)).all() && local_coords.cmpge(IVec3::splat(0)).all();
    }

    pub fn coords_to_index(local_coords: IVec3) -> usize {

        return 
            (local_coords.x as usize * CHUNK_LEN * CHUNK_LEN) + 
            (local_coords.y as usize * CHUNK_LEN) + 
            local_coords.z as usize;
    }

    pub fn get_voxel(&self, local_coords: IVec3) -> Option<Voxel> {

         if Self::is_in_bounds(local_coords) {

            let index: usize = Self::coords_to_index(local_coords);
            return Some(self.voxels[index]);
        } else {

            return None; // handle out-of-bounds case as appropriate
        };
    }

    pub fn set_voxel(&mut self, local_coords: IVec3, voxel: Voxel) {

         if Self::is_in_bounds(local_coords) {

            let index: usize = Self::coords_to_index(local_coords);
            self.voxels[index] = voxel;
        }
    }

    // terrain generation function that fills the chunk with voxels based on a perlin noise function
    pub fn generate_terrain(&mut self, seed: u32) -> bool {
        // randomly generate terrain using perlin noise and seed
        let perlin: Perlin = Perlin::new(seed);
        for x in 0..CHUNK_LEN {
            for z in 0..CHUNK_LEN {
                let world_x: f64 = (self.coords.x as f64 * CHUNK_LEN as f64) + x as f64;
                let world_z: f64 = (self.coords.z as f64 * CHUNK_LEN as f64) + z as f64;

                let noise_val = 
                    perlin.get([world_x * 0.003, world_z * 0.003]) * 48.0   // large rolling hills
                  + perlin.get([world_x * 0.015, world_z * 0.015]) * 16.0   // medium hills
                  + perlin.get([world_x * 0.06,  world_z * 0.06])  * 4.0;   // small surface detail
                            
                let height: i32 = 64 + noise_val as i32;

                for y in 0..CHUNK_LEN {
                    let world_y: i32 = (self.coords.y * CHUNK_LEN as i32) + y as i32;
                    if world_y == height {
                        self.set_voxel(IVec3::new(x as i32, y as i32, z as i32), BLOCK_GRASS);
                        self.has_solid = true;
                    }
                    else if world_y > height {
                        self.set_voxel(IVec3::new(x as i32, y as i32, z as i32), BLOCK_AIR);
                    } else if  world_y >= height - 6 {
                        self.set_voxel(IVec3::new(x as i32, y as i32, z as i32), BLOCK_DIRT);
                        self.has_solid = true;
                    } else {
                        self.set_voxel(IVec3::new(x as i32, y as i32, z as i32), BLOCK_STONE);
                        self.has_solid = true;
                    }
                }
            }
        }
        self.has_solid
    }
}
    
pub struct ChunkMesh {

    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}

impl ChunkMesh {

    pub fn new() -> Self {
        Self {
            vertices: Vec::with_capacity(8192),
            indices: Vec::with_capacity(12288),
        }
    }

    

    pub fn build_mesh(&mut self, chunk: &Chunk, chunks: &HashMap<IVec3, Chunk>) {

        // iterate through voxels in the chunk and generate vertices and indices for all visible voxel faces
        for x in 0..CHUNK_LEN {
            for y in 0..CHUNK_LEN {
                for z in 0..CHUNK_LEN {
                    let local_coords: IVec3 = IVec3::new(x as i32, y as i32, z as i32);
                        let voxel: u8 = chunk.get_voxel(local_coords).unwrap();

                        let world_x = chunk.coords.x as f32 * CHUNK_LEN as f32 + x as f32;
                        let world_y = chunk.coords.y as f32 * CHUNK_LEN as f32 + y as f32;
                        let world_z = chunk.coords.z as f32 * CHUNK_LEN as f32 + z as f32;

                        if voxel != 0 { // if the voxel is not empty
                            // generate vertices and indices 
                            // and only render face if neighbour voxel is empty or out of bounds
                            // face 1
                            let color: [f32; 3] = block_color(voxel);
                            if get_voxel_global(chunks, chunk.coords, local_coords + IVec3::new(0, 0, 1)) == 0 {
                                let b: u32 = self.vertices.len() as u32;
                                self.vertices.push(Vertex { pos: [world_x - 0.5, world_y + 0.5, world_z + 0.5], color: color, normal: [0.0, 0.0, 1.0] }); 
                                self.vertices.push(Vertex { pos: [world_x - 0.5, world_y - 0.5, world_z + 0.5], color: color, normal: [0.0, 0.0, 1.0] }); 
                                self.vertices.push(Vertex { pos: [world_x + 0.5, world_y - 0.5, world_z + 0.5], color: color, normal: [0.0, 0.0, 1.0] }); 
                                self.vertices.push(Vertex { pos: [world_x + 0.5, world_y + 0.5, world_z + 0.5], color: color, normal: [0.0, 0.0, 1.0] }); 
                                self.indices.extend_from_slice(&[b, b+1, b+2, b, b+2, b+3]);
                            }
                            
                            // face 2
                            if get_voxel_global(chunks, chunk.coords, local_coords + IVec3::new(0, 0, -1)) == 0 {
                                let b: u32 = self.vertices.len() as u32;
                                self.vertices.push(Vertex { pos: [world_x - 0.5, world_y + 0.5, world_z - 0.5], color: color, normal: [0.0, 0.0, -1.0] }); 
                                self.vertices.push(Vertex { pos: [world_x + 0.5, world_y + 0.5, world_z - 0.5], color: color, normal: [0.0, 0.0, -1.0] }); 
                                self.vertices.push(Vertex { pos: [world_x + 0.5, world_y - 0.5, world_z - 0.5], color: color, normal: [0.0, 0.0, -1.0] }); 
                                self.vertices.push(Vertex { pos: [world_x - 0.5, world_y - 0.5, world_z - 0.5], color: color, normal: [0.0, 0.0, -1.0] }); 
                                self.indices.extend_from_slice(&[b, b+1, b+2, b, b+2, b+3]);
                            }
                            
                            // face 3
                            if get_voxel_global(chunks, chunk.coords, local_coords + IVec3::new(-1, 0, 0)) == 0 {
                                let b: u32 = self.vertices.len() as u32;
                                self.vertices.push(Vertex { pos: [world_x - 0.5, world_y + 0.5, world_z + 0.5], color: color, normal: [-1.0, 0.0, 0.0] });
                                self.vertices.push(Vertex { pos: [world_x - 0.5, world_y + 0.5, world_z - 0.5], color: color, normal: [-1.0, 0.0, 0.0] }); 
                                self.vertices.push(Vertex { pos: [world_x - 0.5, world_y - 0.5, world_z - 0.5], color: color, normal: [-1.0, 0.0, 0.0] }); 
                                self.vertices.push(Vertex { pos: [world_x - 0.5, world_y - 0.5, world_z + 0.5], color: color, normal: [-1.0, 0.0, 0.0] });
                                self.indices.extend_from_slice(&[b, b+1, b+2, b, b+2, b+3]);
                            }

                            // face 4
                            if get_voxel_global(chunks, chunk.coords, local_coords + IVec3::new(1, 0, 0)) == 0 {
                                let b: u32 = self.vertices.len() as u32;
                                self.vertices.push(Vertex { pos: [world_x + 0.5, world_y + 0.5, world_z + 0.5], color: color, normal: [1.0, 0.0, 0.0] }); 
                                self.vertices.push(Vertex { pos: [world_x + 0.5, world_y - 0.5, world_z + 0.5], color: color, normal: [1.0, 0.0, 0.0] });
                                self.vertices.push(Vertex { pos: [world_x + 0.5, world_y - 0.5, world_z - 0.5], color: color, normal: [1.0, 0.0, 0.0] });
                                self.vertices.push(Vertex { pos: [world_x + 0.5, world_y + 0.5, world_z - 0.5], color: color, normal: [1.0, 0.0, 0.0] });
                                self.indices.extend_from_slice(&[b, b+1, b+2, b, b+2, b+3]);
                            }
                            

                            // face 5
                            if get_voxel_global(chunks, chunk.coords, local_coords + IVec3::new(0, 1, 0)) == 0 {
                                let b: u32 = self.vertices.len() as u32;
                                self.vertices.push(Vertex { pos: [world_x - 0.5, world_y + 0.5, world_z + 0.5], color: color, normal: [0.0, 1.0, 0.0] });
                                self.vertices.push(Vertex { pos: [world_x + 0.5, world_y + 0.5, world_z + 0.5], color: color, normal: [0.0, 1.0, 0.0] });
                                self.vertices.push(Vertex { pos: [world_x + 0.5, world_y + 0.5, world_z - 0.5], color: color, normal: [0.0, 1.0, 0.0] });
                                self.vertices.push(Vertex { pos: [world_x - 0.5, world_y + 0.5, world_z - 0.5], color: color, normal: [0.0, 1.0, 0.0] });
                                self.indices.extend_from_slice(&[b, b+1, b+2, b, b+2, b+3]);
                            }

                            // face 6
                            if get_voxel_global(chunks, chunk.coords, local_coords + IVec3::new(0, -1, 0)) == 0 {
                                let b: u32 = self.vertices.len() as u32;
                                self.vertices.push(Vertex { pos: [world_x - 0.5, world_y - 0.5, world_z + 0.5], color: color, normal: [0.0, -1.0, 0.0] });
                                self.vertices.push(Vertex { pos: [world_x - 0.5, world_y - 0.5, world_z - 0.5], color: color, normal: [0.0, -1.0, 0.0] }); 
                                self.vertices.push(Vertex { pos: [world_x + 0.5, world_y - 0.5, world_z - 0.5], color: color, normal: [0.0, -1.0, 0.0] }); 
                                self.vertices.push(Vertex { pos: [world_x + 0.5, world_y - 0.5, world_z + 0.5], color: color, normal: [0.0, -1.0, 0.0] }); 
                                self.indices.extend_from_slice(&[b, b+1, b+2, b, b+2, b+3]);
                            }
                    }
                }
            }
        }
    }
}


    // check neighbouring chunks for voxel at local_coords and return the voxel type, treating out-of-bounds as air
    pub fn get_voxel_global(chunks: &HashMap<IVec3, Chunk>, chunk_coords: IVec3, local_coords: IVec3) -> Voxel {
        let mut target_chunk_coords: IVec3 = chunk_coords;
        let mut target_local_coords: IVec3 = local_coords;

        for i in 0..3 {
            if target_local_coords[i] < 0 {
                target_chunk_coords[i] -= 1;
                target_local_coords[i] += CHUNK_LEN as i32;
            } else if target_local_coords[i] >= CHUNK_LEN as i32 {
                target_chunk_coords[i] += 1;
                target_local_coords[i] -= CHUNK_LEN as i32;
            }
        }

        if let Some(target_chunk) = chunks.get(&target_chunk_coords) { 
            return target_chunk.get_voxel(target_local_coords).unwrap_or(BLOCK_AIR);
        } else {
            return BLOCK_AIR; // treat out-of-bounds as air
        }
    }