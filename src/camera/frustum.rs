use glam::Mat4;
use glam::Vec3;
use glam::Vec4;
use glam::IVec3;

use crate::world::chunk::CHUNK_LEN;
pub struct Frustum {
    pub planes: [Vec4; 6],
}

impl Frustum {
    pub fn from_matrix(matrix: Mat4) -> Self {
        let planes = [
            matrix.row(3) + matrix.row(0), // left
            matrix.row(3) - matrix.row(0), // right
            matrix.row(3) + matrix.row(1), // bottom
            matrix.row(3) - matrix.row(1), // top
            matrix.row(3) + matrix.row(2), // near
            matrix.row(3) - matrix.row(2), // far
        ];
        Self { planes }
    }

    pub fn is_chunk_visible(&self, chunk_coords: IVec3) -> bool {
        let min = chunk_coords.as_vec3() * CHUNK_LEN as f32;
        let max = (chunk_coords + IVec3::splat(1)).as_vec3() * CHUNK_LEN as f32;

        for plane in &self.planes {
            // find the positive vertex - the corner furthest in the plane's normal direction
            let positive = Vec3::new(
                if plane.x >= 0.0 { max.x } else { min.x },
                if plane.y >= 0.0 { max.y } else { min.y },
                if plane.z >= 0.0 { max.z } else { min.z },
            );
            // if even the positive vertex is outside this plane, chunk is invisible
            if plane.dot(positive.extend(1.0)) < -7.5 { // add a small epsilon to avoid culling chunks that are just barely outside the frustum
                return false;
            }
        }
        true
    }
}