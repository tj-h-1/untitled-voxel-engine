use glam::IVec3;

use noise::Perlin;
use noise::NoiseFn;

use std::collections::HashMap;
use std::sync::Arc;

use crate::renderer::vertex::Vertex;
use crate::world::block::Voxel;
use crate::world::block::BLOCK_AIR;
use crate::world::block::BLOCK_GRASS;
use crate::world::block::BLOCK_DIRT;
use crate::world::block::BLOCK_STONE;
use crate::world::block::block_color;

pub const CHUNK_LEN: usize = 16;
pub type TerrainHeights = [i32; CHUNK_LEN * CHUNK_LEN];
const CHUNK_SIZE: usize = CHUNK_LEN * CHUNK_LEN * CHUNK_LEN;
const TERRAIN_BASE_HEIGHT: i32 = 64;
const LARGE_HILL_AMPLITUDE: i32 = 48;
const MEDIUM_HILL_AMPLITUDE: i32 = 16;
const DETAIL_AMPLITUDE: i32 = 4;
pub const MAX_TERRAIN_CHUNK_Y: i32 =
    (TERRAIN_BASE_HEIGHT + LARGE_HILL_AMPLITUDE + MEDIUM_HILL_AMPLITUDE + DETAIL_AMPLITUDE)
        / CHUNK_LEN as i32;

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
            let previous = self.voxels[index];
            if previous == voxel {
                return;
            }

            self.voxels[index] = voxel;
            if voxel != BLOCK_AIR {
                self.has_solid = true;
            } else if previous != BLOCK_AIR {
                self.has_solid = self.voxels.iter().any(|&block| block != BLOCK_AIR);
            }
        }
    }

    // terrain generation function that fills the chunk with voxels based on a perlin noise function
    pub fn generate_terrain(&mut self, seed: u32) -> bool {
        let heights = terrain_heights_for_chunk(self.coords.x, self.coords.z, seed);
        self.generate_terrain_with_heights(&heights)
    }

    pub fn generate_terrain_with_heights(&mut self, heights: &TerrainHeights) -> bool {
        for x in 0..CHUNK_LEN {
            for z in 0..CHUNK_LEN {
                let height = heights[x * CHUNK_LEN + z];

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

pub fn max_terrain_chunk_y(chunk_x: i32, chunk_z: i32, seed: u32) -> i32 {
    terrain_heights_for_chunk(chunk_x, chunk_z, seed)
        .iter()
        .copied()
        .max()
        .unwrap()
        .div_euclid(CHUNK_LEN as i32)
}

pub fn terrain_heights_for_chunk(
    chunk_x: i32,
    chunk_z: i32,
    seed: u32,
) -> TerrainHeights {
    let perlin = Perlin::new(seed);
    let mut heights = [0; CHUNK_LEN * CHUNK_LEN];
    for x in 0..CHUNK_LEN {
        for z in 0..CHUNK_LEN {
            let world_x = (chunk_x as f64 * CHUNK_LEN as f64) + x as f64;
            let world_z = (chunk_z as f64 * CHUNK_LEN as f64) + z as f64;
            heights[x * CHUNK_LEN + z] = terrain_height(&perlin, world_x, world_z);
        }
    }

    heights
}

pub fn terrain_height_at(world_x: i32, world_z: i32, seed: u32) -> i32 {
    let perlin = Perlin::new(seed);
    terrain_height(&perlin, f64::from(world_x), f64::from(world_z))
}

fn terrain_height(perlin: &Perlin, world_x: f64, world_z: f64) -> i32 {
    let noise_val =
        perlin.get([world_x * 0.003, world_z * 0.003]) * LARGE_HILL_AMPLITUDE as f64
            + perlin.get([world_x * 0.015, world_z * 0.015]) * MEDIUM_HILL_AMPLITUDE as f64
            + perlin.get([world_x * 0.06, world_z * 0.06]) * DETAIL_AMPLITUDE as f64;

    TERRAIN_BASE_HEIGHT + noise_val as i32
}
    
pub struct ChunkMesh {

    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}

impl ChunkMesh {

    pub fn new() -> Self {
        Self {
            vertices: Vec::with_capacity(24),
            indices: Vec::with_capacity(36),
        }
    }

    

    pub fn build_mesh(&mut self, chunk: &Chunk, chunks: &HashMap<IVec3, Arc<Chunk>>) {
        let faces = [
            (IVec3::X, 1, 2),
            (-IVec3::X, 2, 1),
            (IVec3::Y, 2, 0),
            (-IVec3::Y, 0, 2),
            (IVec3::Z, 0, 1),
            (-IVec3::Z, 1, 0),
        ];

        for (normal, u_axis, v_axis) in faces {
            let axis = 3 - u_axis - v_axis;
            let stride = [CHUNK_LEN * CHUNK_LEN, CHUNK_LEN, 1][axis];
            let direction = normal[axis];
            let neighbour_chunk = chunks.get(&(chunk.coords + normal));
            let mut mask = [BLOCK_AIR; CHUNK_LEN * CHUNK_LEN];

            for slice in 0..CHUNK_LEN {
                let crosses_chunk_boundary = if direction > 0 {
                    slice == CHUNK_LEN - 1
                } else {
                    slice == 0
                };
                mask.fill(BLOCK_AIR);
                for v in 0..CHUNK_LEN {
                    for u in 0..CHUNK_LEN {
                        let mut local = IVec3::ZERO;
                        local[axis] = slice as i32;
                        local[u_axis] = u as i32;
                        local[v_axis] = v as i32;

                        let index = Chunk::coords_to_index(local);
                        let voxel = chunk.voxels[index];
                        if voxel == BLOCK_AIR {
                            continue;
                        }

                        let neighbour_voxel = if crosses_chunk_boundary {
                            neighbour_chunk.map_or(BLOCK_AIR, |neighbour| {
                                let neighbour_index = if direction > 0 {
                                    index - stride * (CHUNK_LEN - 1)
                                } else {
                                    index + stride * (CHUNK_LEN - 1)
                                };
                                neighbour.voxels[neighbour_index]
                            })
                        } else {
                            let neighbour_index = if direction > 0 {
                                index + stride
                            } else {
                                index - stride
                            };
                            chunk.voxels[neighbour_index]
                        };

                        if neighbour_voxel == BLOCK_AIR {
                            mask[v * CHUNK_LEN + u] = voxel;
                        }
                    }
                }

                for v in 0..CHUNK_LEN {
                    let mut u = 0;
                    while u < CHUNK_LEN {
                        let voxel = mask[v * CHUNK_LEN + u];
                        if voxel == BLOCK_AIR {
                            u += 1;
                            continue;
                        }

                        let mut width = 1;
                        while u + width < CHUNK_LEN
                            && mask[v * CHUNK_LEN + u + width] == voxel
                        {
                            width += 1;
                        }

                        let mut height = 1;
                        'height: while v + height < CHUNK_LEN {
                            for offset in 0..width {
                                if mask[(v + height) * CHUNK_LEN + u + offset] != voxel {
                                    break 'height;
                                }
                            }
                            height += 1;
                        }

                        for row in 0..height {
                            for column in 0..width {
                                mask[(v + row) * CHUNK_LEN + u + column] = BLOCK_AIR;
                            }
                        }

                        self.push_quad(chunk, normal, u_axis, v_axis, axis, slice, u, v, width, height, voxel);
                        u += width;
                    }
                }
            }
        }
    }

    pub fn wireframe_indices(&self) -> Vec<u32> {
        let mut indices = Vec::with_capacity(self.vertices.len() / 4 * 8);
        for quad in 0..self.vertices.len() / 4 {
            let base = (quad * 4) as u32;
            indices.extend_from_slice(&[
                base,
                base + 1,
                base + 1,
                base + 2,
                base + 2,
                base + 3,
                base + 3,
                base,
            ]);
        }
        indices
    }

    fn push_quad(
        &mut self,
        chunk: &Chunk,
        normal: IVec3,
        u_axis: usize,
        v_axis: usize,
        axis: usize,
        slice: usize,
        u: usize,
        v: usize,
        width: usize,
        height: usize,
        voxel: Voxel,
    ) {
        let mut local = IVec3::ZERO;
        local[axis] = slice as i32;
        local[u_axis] = u as i32;
        local[v_axis] = v as i32;

        let u_direction = unit_axis(u_axis).as_vec3();
        let v_direction = unit_axis(v_axis).as_vec3();
        let normal = normal.as_vec3();
        let center = chunk.coords.as_vec3() * CHUNK_LEN as f32 + local.as_vec3();
        let origin = center + normal * 0.5 - u_direction * 0.5 - v_direction * 0.5;
        let width = u_direction * width as f32;
        let height = v_direction * height as f32;
        let positions = [origin, origin + width, origin + width + height, origin + height];
        let color = block_color(voxel);
        let base = self.vertices.len() as u32;

        for position in positions {
            self.vertices.push(Vertex {
                pos: position.to_array(),
                color,
                normal: normal.to_array(),
            });
        }
        self.indices
            .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
}

fn unit_axis(axis: usize) -> IVec3 {
    let mut direction = IVec3::ZERO;
    direction[axis] = 1;
    direction
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terrain_generation_is_deterministic_for_a_seed() {
        let coords = IVec3::new(2, 0, -1);
        let mut first = Chunk::new(coords);
        let mut second = Chunk::new(coords);

        assert!(first.generate_terrain(1234));
        assert!(second.generate_terrain(1234));
        assert_eq!(first.voxels, second.voxels);
    }

    #[test]
    fn cached_terrain_heights_match_direct_generation() {
        let coords = IVec3::new(-3, 2, 5);
        let seed = 9876;
        let heights = terrain_heights_for_chunk(coords.x, coords.z, seed);
        let mut cached = Chunk::new(coords);
        let mut direct = Chunk::new(coords);

        assert_eq!(
            cached.generate_terrain_with_heights(&heights),
            direct.generate_terrain(seed)
        );
        assert_eq!(cached.voxels, direct.voxels);
    }

    #[test]
    fn terrain_column_top_bounds_generated_sections() {
        let coords = IVec3::new(3, 0, -2);
        let seed = 1234;
        let top_y = max_terrain_chunk_y(coords.x, coords.z, seed);
        let mut top_chunk = Chunk::new(IVec3::new(coords.x, top_y, coords.z));
        let mut above_chunk = Chunk::new(IVec3::new(coords.x, top_y + 1, coords.z));

        assert!(top_y <= MAX_TERRAIN_CHUNK_Y);
        assert!(top_chunk.generate_terrain(seed));
        assert!(!above_chunk.generate_terrain(seed));
    }

    #[test]
    fn mesh_hides_faces_between_adjacent_chunks() {
        let adjacent_voxels = [
            (IVec3::X, IVec3::new(15, 8, 8), IVec3::new(0, 8, 8)),
            (-IVec3::X, IVec3::new(0, 8, 8), IVec3::new(15, 8, 8)),
            (IVec3::Y, IVec3::new(8, 15, 8), IVec3::new(8, 0, 8)),
            (-IVec3::Y, IVec3::new(8, 0, 8), IVec3::new(8, 15, 8)),
            (IVec3::Z, IVec3::new(8, 8, 15), IVec3::new(8, 8, 0)),
            (-IVec3::Z, IVec3::new(8, 8, 0), IVec3::new(8, 8, 15)),
        ];

        for (normal, local, neighbour_local) in adjacent_voxels {
            let mut chunk = Chunk::new(IVec3::ZERO);
            chunk.set_voxel(local, BLOCK_STONE);
            let mut neighbour = Chunk::new(normal);
            neighbour.set_voxel(neighbour_local, BLOCK_STONE);

            let mut chunks = HashMap::new();
            chunks.insert(chunk.coords, Arc::new(chunk.clone()));
            chunks.insert(neighbour.coords, Arc::new(neighbour));

            let mut mesh = ChunkMesh::new();
            mesh.build_mesh(&chunk, &chunks);

            assert_eq!(mesh.indices.len(), 30, "face between {normal:?} chunks");
        }
    }

    #[test]
    fn greedy_mesh_merges_solid_chunk_faces_with_outward_winding() {
        use glam::Vec3;

        let mut chunk = Chunk::new(IVec3::ZERO);
        chunk.voxels.fill(BLOCK_STONE);
        chunk.has_solid = true;

        let mut chunks = HashMap::new();
        chunks.insert(chunk.coords, Arc::new(chunk.clone()));

        let mut mesh = ChunkMesh::new();
        mesh.build_mesh(&chunk, &chunks);

        assert_eq!(mesh.vertices.len(), 24);
        assert_eq!(mesh.indices.len(), 36);
        let wireframe_indices = mesh.wireframe_indices();
        assert_eq!(wireframe_indices.len(), 48);
        assert_eq!(&wireframe_indices[..8], &[0, 1, 1, 2, 2, 3, 3, 0]);
        for triangle in mesh.indices.chunks_exact(3) {
            let a = Vec3::from_array(mesh.vertices[triangle[0] as usize].pos);
            let b = Vec3::from_array(mesh.vertices[triangle[1] as usize].pos);
            let c = Vec3::from_array(mesh.vertices[triangle[2] as usize].pos);
            let normal = Vec3::from_array(mesh.vertices[triangle[0] as usize].normal);

            assert!((b - a).cross(c - a).dot(normal) > 0.0);
        }
    }
}