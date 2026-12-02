use std::collections::HashMap;
use glam::{IVec2, IVec3};
use rand::RngExt;
use crate::world::block::{BLOCK_AIR, Voxel};
use crate::world::chunk::{CHUNK_LEN, Chunk};
use crate::world::chunk::ChunkMesh;




pub struct World {

    pub chunks: HashMap<IVec3, Chunk>,
    pub meshes: HashMap<IVec3, ChunkMesh>,
    pub seed: u32,
    terrain_column_tops: HashMap<IVec2, i32>,
}

impl World {

    pub fn new() -> World {
        Self {
            chunks: HashMap::new(),
            meshes: HashMap::new(),
            seed: 0,
            terrain_column_tops: HashMap::new(),
        }
    }

    pub fn generate_seed(&mut self) {
        // generate a random seed for terrain generation
        self.seed = rand::rng().random();
        println!("Generated seed: {}", self.seed);
    }

    pub fn voxel_at(&self, world_coords: IVec3) -> Option<Voxel> {
        let chunk_coords = Self::chunk_coords_for_voxel(world_coords);
        let local_coords = Self::local_coords_for_voxel(world_coords);
        self.chunks
            .get(&chunk_coords)
            .and_then(|chunk| chunk.get_voxel(local_coords))
    }

    pub fn set_voxel(&mut self, world_coords: IVec3, voxel: Voxel) -> bool {
        let chunk_coords = Self::chunk_coords_for_voxel(world_coords);
        let local_coords = Self::local_coords_for_voxel(world_coords);
        let Some(chunk) = self.chunks.get_mut(&chunk_coords) else {
            return false;
        };
        let Some(previous) = chunk.get_voxel(local_coords) else {
            return false;
        };
        if previous == voxel {
            return false;
        }

        chunk.set_voxel(local_coords, voxel);
        true
    }

    pub fn chunk_coords_for_voxel(world_coords: IVec3) -> IVec3 {
        let chunk_len = CHUNK_LEN as i32;
        IVec3::new(
            world_coords.x.div_euclid(chunk_len),
            world_coords.y.div_euclid(chunk_len),
            world_coords.z.div_euclid(chunk_len),
        )
    }

    pub fn is_solid_or_unloaded(&self, world_coords: IVec3) -> bool {
        if let Some(voxel) = self.voxel_at(world_coords) {
            return voxel != BLOCK_AIR;
        }

        let chunk_coords = Self::chunk_coords_for_voxel(world_coords);
        let column = IVec2::new(chunk_coords.x, chunk_coords.z);
        self.terrain_column_tops
            .get(&column)
            .map_or(true, |top_y| chunk_coords.y <= *top_y)
    }

    pub fn retain_terrain_columns(&mut self, columns: &std::collections::HashSet<IVec2>) {
        self.terrain_column_tops
            .retain(|column, _| columns.contains(column));
    }

    pub fn set_terrain_column_top(&mut self, column: IVec2, top_y: i32) {
        self.terrain_column_tops.insert(column, top_y);
    }

    fn local_coords_for_voxel(world_coords: IVec3) -> IVec3 {
        let chunk_len = CHUNK_LEN as i32;
        IVec3::new(
            world_coords.x.rem_euclid(chunk_len),
            world_coords.y.rem_euclid(chunk_len),
            world_coords.z.rem_euclid(chunk_len),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::block::BLOCK_STONE;

    #[test]
    fn voxel_edits_use_euclidean_chunk_coordinates_and_update_solid_state() {
        let mut world = World::new();
        world.chunks.insert(IVec3::new(-1, 0, 0), Chunk::new(IVec3::new(-1, 0, 0)));

        assert!(world.set_voxel(IVec3::new(-1, 0, 0), BLOCK_STONE));
        assert_eq!(world.voxel_at(IVec3::new(-1, 0, 0)), Some(BLOCK_STONE));
        assert!(world.chunks[&IVec3::new(-1, 0, 0)].has_solid);

        assert!(world.set_voxel(IVec3::new(-1, 0, 0), BLOCK_AIR));
        assert!(!world.chunks[&IVec3::new(-1, 0, 0)].has_solid);
        assert_eq!(world.voxel_at(IVec3::new(-1, 0, 0)), Some(BLOCK_AIR));
    }

    #[test]
    fn unloaded_sections_are_solid_below_terrain_and_air_above_it() {
        let mut world = World::new();
        world.set_terrain_column_top(IVec2::ZERO, 4);

        assert!(world.is_solid_or_unloaded(IVec3::new(0, 64, 0)));
        assert!(!world.is_solid_or_unloaded(IVec3::new(0, 144, 0)));
    }
}
