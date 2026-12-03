use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::Path;
use std::sync::Arc;

use glam::{IVec2, IVec3};
use rand::RngExt;
use crate::world::block::{BLOCK_AIR, BLOCK_STONE, Voxel};
use crate::world::chunk::{CHUNK_LEN, Chunk};
use crate::world::chunk::ChunkMesh;

const SAVE_MAGIC: &[u8; 4] = b"UVEW";
const SAVE_VERSION: u32 = 1;
const SAVE_HEADER_LEN: usize = 20;
const SAVE_ENTRY_LEN: usize = 13;

pub struct World {

    pub chunks: HashMap<IVec3, Arc<Chunk>>,
    pub meshes: HashMap<IVec3, ChunkMesh>,
    pub seed: u32,
    terrain_column_tops: HashMap<IVec2, i32>,
    edited_voxels: HashMap<IVec3, HashMap<IVec3, Voxel>>,
}

impl World {

    pub fn new() -> World {
        Self {
            chunks: HashMap::new(),
            meshes: HashMap::new(),
            seed: 0,
            terrain_column_tops: HashMap::new(),
            edited_voxels: HashMap::new(),
        }
    }

    pub fn load(path: impl AsRef<Path>) -> io::Result<Option<Self>> {
        let bytes = match fs::read(path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error),
        };

        if bytes.len() < SAVE_HEADER_LEN || &bytes[..4] != SAVE_MAGIC {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid world save header",
            ));
        }

        let version = u32::from_le_bytes(bytes[4..8].try_into().unwrap());
        if version != SAVE_VERSION {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("unsupported world save version {version}"),
            ));
        }

        let seed = u32::from_le_bytes(bytes[8..12].try_into().unwrap());
        let count = u64::from_le_bytes(bytes[12..20].try_into().unwrap());
        let count = usize::try_from(count).map_err(|_| {
            io::Error::new(io::ErrorKind::InvalidData, "world save is too large")
        })?;
        let expected_len = SAVE_HEADER_LEN
            .checked_add(count.checked_mul(SAVE_ENTRY_LEN).ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidData, "world save is too large")
            })?)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "world save is too large"))?;
        if bytes.len() != expected_len {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "world save has an invalid length",
            ));
        }

        let mut world = Self::new();
        world.seed = seed;
        for entry in bytes[SAVE_HEADER_LEN..].chunks_exact(SAVE_ENTRY_LEN) {
            let world_coords = IVec3::new(
                i32::from_le_bytes(entry[0..4].try_into().unwrap()),
                i32::from_le_bytes(entry[4..8].try_into().unwrap()),
                i32::from_le_bytes(entry[8..12].try_into().unwrap()),
            );
            let voxel = entry[12];
            if voxel > BLOCK_STONE {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("world save contains unknown block id {voxel}"),
                ));
            }

            let chunk_coords = Self::chunk_coords_for_voxel(world_coords);
            let local_coords = Self::local_coords_for_voxel(world_coords);
            if world
                .edited_voxels
                .entry(chunk_coords)
                .or_default()
                .insert(local_coords, voxel)
                .is_some()
            {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "world save contains duplicate voxel edits",
                ));
            }
        }

        Ok(Some(world))
    }

    pub fn save(&self, path: impl AsRef<Path>) -> io::Result<()> {
        let mut edits: Vec<(IVec3, Voxel)> = self
            .edited_voxels
            .iter()
            .flat_map(|(chunk_coords, chunk_edits)| {
                chunk_edits.iter().map(|(local_coords, voxel)| {
                    (
                        *chunk_coords * CHUNK_LEN as i32 + *local_coords,
                        *voxel,
                    )
                })
            })
            .collect();
        edits.sort_unstable_by_key(|(coords, _)| (coords.x, coords.y, coords.z));

        let count = u64::try_from(edits.len()).map_err(|_| {
            io::Error::new(io::ErrorKind::InvalidInput, "too many voxel edits to save")
        })?;
        let mut bytes = Vec::with_capacity(SAVE_HEADER_LEN + edits.len() * SAVE_ENTRY_LEN);
        bytes.extend_from_slice(SAVE_MAGIC);
        bytes.extend_from_slice(&SAVE_VERSION.to_le_bytes());
        bytes.extend_from_slice(&self.seed.to_le_bytes());
        bytes.extend_from_slice(&count.to_le_bytes());
        for (coords, voxel) in edits {
            bytes.extend_from_slice(&coords.x.to_le_bytes());
            bytes.extend_from_slice(&coords.y.to_le_bytes());
            bytes.extend_from_slice(&coords.z.to_le_bytes());
            bytes.push(voxel);
        }

        let path = path.as_ref();
        let temp_path = path.with_extension("uve.tmp");
        fs::write(&temp_path, bytes)?;
        fs::rename(temp_path, path)
    }

    pub fn voxel_overrides_for_chunk(&self, chunk_coords: IVec3) -> Vec<(IVec3, Voxel)> {
        self.edited_voxels
            .get(&chunk_coords)
            .map(|edits| edits.iter().map(|(coords, voxel)| (*coords, *voxel)).collect())
            .unwrap_or_default()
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

        Arc::make_mut(chunk).set_voxel(local_coords, voxel);
        self.edited_voxels
            .entry(chunk_coords)
            .or_default()
            .insert(local_coords, voxel);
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
        world.chunks.insert(
            IVec3::new(-1, 0, 0),
            Arc::new(Chunk::new(IVec3::new(-1, 0, 0))),
        );

        assert!(world.set_voxel(IVec3::new(-1, 0, 0), BLOCK_STONE));
        assert_eq!(world.voxel_at(IVec3::new(-1, 0, 0)), Some(BLOCK_STONE));
        assert!(world.chunks[&IVec3::new(-1, 0, 0)].has_solid);

        assert!(world.set_voxel(IVec3::new(-1, 0, 0), BLOCK_AIR));
        assert!(!world.chunks[&IVec3::new(-1, 0, 0)].has_solid);
        assert_eq!(world.voxel_at(IVec3::new(-1, 0, 0)), Some(BLOCK_AIR));
    }

    #[test]
    fn voxel_edits_do_not_mutate_shared_worker_snapshots() {
        let mut world = World::new();
        let chunk = Arc::new(Chunk::new(IVec3::ZERO));
        let worker_snapshot = Arc::clone(&chunk);
        world.chunks.insert(IVec3::ZERO, chunk);

        assert!(world.set_voxel(IVec3::ZERO, BLOCK_STONE));

        assert_eq!(worker_snapshot.get_voxel(IVec3::ZERO), Some(BLOCK_AIR));
        assert_eq!(world.voxel_at(IVec3::ZERO), Some(BLOCK_STONE));
        assert!(!Arc::ptr_eq(
            world.chunks.get(&IVec3::ZERO).unwrap(),
            &worker_snapshot
        ));
    }

    #[test]
    fn unloaded_sections_are_solid_below_terrain_and_air_above_it() {
        let mut world = World::new();
        world.set_terrain_column_top(IVec2::ZERO, 4);

        assert!(world.is_solid_or_unloaded(IVec3::new(0, 64, 0)));
        assert!(!world.is_solid_or_unloaded(IVec3::new(0, 144, 0)));
    }

    #[test]
    fn save_load_preserves_seed_and_voxel_edits() {
        let path = std::env::temp_dir().join(format!("uve-world-{}.save", std::process::id()));
        let mut world = World::new();
        world.seed = 12345;
        let chunk_coords = IVec3::new(-1, 2, 0);
        let mut chunk = Chunk::new(chunk_coords);
        chunk.set_voxel(IVec3::new(15, 3, 4), BLOCK_STONE);
        world.chunks.insert(chunk_coords, Arc::new(chunk));
        assert!(world.set_voxel(IVec3::new(-1, 35, 4), BLOCK_AIR));

        world.save(&path).unwrap();
        assert!(world.set_voxel(IVec3::new(-1, 35, 4), BLOCK_STONE));
        world.save(&path).unwrap();
        let loaded = World::load(&path).unwrap().unwrap();
        fs::remove_file(path).unwrap();

        assert_eq!(loaded.seed, 12345);
        assert_eq!(
            loaded.voxel_overrides_for_chunk(chunk_coords),
            vec![(IVec3::new(15, 3, 4), BLOCK_STONE)]
        );
    }
}
