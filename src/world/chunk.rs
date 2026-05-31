use glam::IVec3;

use noise::Perlin;
use noise::NoiseFn;

use std::collections::HashMap;

type Voxel = u8;

pub const CHUNK_LEN: usize = 32;
const CHUNK_SIZE: usize = CHUNK_LEN * CHUNK_LEN * CHUNK_LEN;

pub const BLOCK_AIR: u8 = 0;
pub const BLOCK_GRASS: u8 = 1;
pub const BLOCK_DIRT: u8 = 2;
pub const BLOCK_STONE: u8 = 3;


#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub pos: [f32; 3],
    pub color: [f32; 3],
}

pub struct Chunk {

    // chunk coordinates in world space
    pub coords: IVec3,
    pub voxels: [Voxel; CHUNK_SIZE],
}

impl Chunk {
    
    pub fn new(coords: IVec3) -> Self {
        Self {
            coords,
            voxels: [BLOCK_AIR; CHUNK_SIZE],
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
    pub fn generate_terrain(&mut self, seed: u32) {
        // randomly generate terrain using perlin noise and seed
        let perlin: Perlin = Perlin::new(seed);
        for x in 0..CHUNK_LEN {
            for z in 0..CHUNK_LEN {
                let world_x: f64 = (self.coords.x as f64 * CHUNK_LEN as f64) + x as f64;
                let world_z: f64 = (self.coords.z as f64 * CHUNK_LEN as f64) + z as f64;
                let height: i32 = (perlin.get([world_x / 50.0, world_z / 50.0]) * 10.0).floor() as i32 + 10; // scale and shift noise to get height
                for y in 0..CHUNK_LEN {
                    let world_y: i32 = (self.coords.y * CHUNK_LEN as i32) + y as i32;
                    if world_y == height {
                        self.set_voxel(IVec3::new(x as i32, y as i32, z as i32), BLOCK_GRASS);
                    }
                    else if world_y > height {
                        self.set_voxel(IVec3::new(x as i32, y as i32, z as i32), BLOCK_AIR);
                    } else if  world_y >= height - 6 {
                        self.set_voxel(IVec3::new(x as i32, y as i32, z as i32), BLOCK_DIRT);
                    } else {
                        self.set_voxel(IVec3::new(x as i32, y as i32, z as i32), BLOCK_STONE);
                    }
                }
            }
        }
    }
}
    
pub struct ChunkMesh {

    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}

impl ChunkMesh {

    pub fn new() -> Self {
        Self {
            vertices: Vec::new(),
            indices: Vec::new(),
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
                                self.vertices.push(Vertex { pos: [world_x - 0.5, world_y + 0.5, world_z + 0.5], color: color,}); 
                                self.vertices.push(Vertex { pos: [world_x - 0.5, world_y - 0.5, world_z + 0.5], color: color,}); 
                                self.vertices.push(Vertex { pos: [world_x + 0.5, world_y - 0.5, world_z + 0.5], color: color,}); 
                                self.vertices.push(Vertex { pos: [world_x + 0.5, world_y + 0.5, world_z + 0.5], color: color,}); 
                                self.indices.extend_from_slice(&[b, b+1, b+2, b, b+2, b+3]);
                            }
                            
                            // face 2
                            if get_voxel_global(chunks, chunk.coords, local_coords + IVec3::new(0, 0, -1)) == 0 {
                                let b: u32 = self.vertices.len() as u32;
                                self.vertices.push(Vertex { pos: [world_x - 0.5, world_y + 0.5, world_z - 0.5], color: color,}); 
                                self.vertices.push(Vertex { pos: [world_x + 0.5, world_y + 0.5, world_z - 0.5], color: color,}); 
                                self.vertices.push(Vertex { pos: [world_x + 0.5, world_y - 0.5, world_z - 0.5], color: color,}); 
                                self.vertices.push(Vertex { pos: [world_x - 0.5, world_y - 0.5, world_z - 0.5], color: color,}); 
                                self.indices.extend_from_slice(&[b, b+1, b+2, b, b+2, b+3]);
                            }
                            
                            // face 3
                            if get_voxel_global(chunks, chunk.coords, local_coords + IVec3::new(-1, 0, 0)) == 0 {
                                let b: u32 = self.vertices.len() as u32;
                                self.vertices.push(Vertex { pos: [world_x - 0.5, world_y + 0.5, world_z + 0.5], color: color,});
                                self.vertices.push(Vertex { pos: [world_x - 0.5, world_y + 0.5, world_z - 0.5], color: color,}); 
                                self.vertices.push(Vertex { pos: [world_x - 0.5, world_y - 0.5, world_z - 0.5], color: color,}); 
                                self.vertices.push(Vertex { pos: [world_x - 0.5, world_y - 0.5, world_z + 0.5], color: color,});
                                self.indices.extend_from_slice(&[b, b+1, b+2, b, b+2, b+3]);
                            }

                            // face 4
                            if get_voxel_global(chunks, chunk.coords, local_coords + IVec3::new(1, 0, 0)) == 0 {
                                let b: u32 = self.vertices.len() as u32;
                                self.vertices.push(Vertex { pos: [world_x + 0.5, world_y + 0.5, world_z + 0.5], color: color,}); 
                                self.vertices.push(Vertex { pos: [world_x + 0.5, world_y - 0.5, world_z + 0.5], color: color,});
                                self.vertices.push(Vertex { pos: [world_x + 0.5, world_y - 0.5, world_z - 0.5], color: color,});
                                self.vertices.push(Vertex { pos: [world_x + 0.5, world_y + 0.5, world_z - 0.5], color: color,});
                                self.indices.extend_from_slice(&[b, b+1, b+2, b, b+2, b+3]);
                            }
                            

                            // face 5
                            if get_voxel_global(chunks, chunk.coords, local_coords + IVec3::new(0, 1, 0)) == 0 {
                                let b: u32 = self.vertices.len() as u32;
                                self.vertices.push(Vertex { pos: [world_x - 0.5, world_y + 0.5, world_z + 0.5], color: color,});
                                self.vertices.push(Vertex { pos: [world_x + 0.5, world_y + 0.5, world_z + 0.5], color: color,});
                                self.vertices.push(Vertex { pos: [world_x + 0.5, world_y + 0.5, world_z - 0.5], color: color,});
                                self.vertices.push(Vertex { pos: [world_x - 0.5, world_y + 0.5, world_z - 0.5], color: color,});
                                self.indices.extend_from_slice(&[b, b+1, b+2, b, b+2, b+3]);
                            }

                            // face 6
                            if get_voxel_global(chunks, chunk.coords, local_coords + IVec3::new(0, -1, 0)) == 0 {
                                let b: u32 = self.vertices.len() as u32;
                                self.vertices.push(Vertex { pos: [world_x - 0.5, world_y - 0.5, world_z + 0.5], color: color,});
                                self.vertices.push(Vertex { pos: [world_x - 0.5, world_y - 0.5, world_z - 0.5], color: color,}); 
                                self.vertices.push(Vertex { pos: [world_x + 0.5, world_y - 0.5, world_z - 0.5], color: color,}); 
                                self.vertices.push(Vertex { pos: [world_x + 0.5, world_y - 0.5, world_z + 0.5], color: color,}); 
                                self.indices.extend_from_slice(&[b, b+1, b+2, b, b+2, b+3]);
                            }
                    }
                }
            }
        }
    }
}

pub fn block_color(block_type: Voxel) -> [f32; 3] {

    match block_type {
        BLOCK_AIR => [0.0, 0.0, 1.0],
        BLOCK_GRASS => [0.074, 0.08, 0.0275],
        BLOCK_DIRT => [0.074, 0.0353, 0.0275],
        BLOCK_STONE => [0.1, 0.1, 0.1],
        _ => [1.0, 0.0, 1.0],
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