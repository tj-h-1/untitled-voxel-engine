use glam::IVec3;


type Voxel = u8;

const CHUNK_LEN: usize = 32;
const CHUNK_SIZE: usize = CHUNK_LEN * CHUNK_LEN * CHUNK_LEN;

pub struct Chunk {

    // chunk coordinates in world space
    pub coords: IVec3,
    pub voxels: [Voxel; CHUNK_SIZE],
}

impl Chunk {
    
    pub fn new(coords: IVec3) -> Self {
        Self {
            coords,
            voxels: [0; CHUNK_SIZE],
        }
    }

    pub fn is_in_bounds(local_coords: IVec3) -> bool {
        return local_coords.cmplt(IVec3::splat(CHUNK_LEN as i32)).all() && local_coords.cmpge(IVec3::splat(0)).all();
    }

    pub fn coords_to_index(local_coords: IVec3) -> usize {
        return (local_coords.x as usize * CHUNK_LEN * CHUNK_LEN) + (local_coords.y as usize * CHUNK_LEN) + local_coords.z as usize;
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
}