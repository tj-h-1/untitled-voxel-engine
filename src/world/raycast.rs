use glam::{IVec3, Vec3};

use crate::world::block::BLOCK_AIR;
use crate::world::world::World;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RayHit {
    pub block: IVec3,
    pub previous_empty: Option<IVec3>,
}

pub fn raycast(world: &World, origin: Vec3, direction: Vec3, max_distance: f32) -> Option<RayHit> {
    if max_distance <= 0.0
        || !max_distance.is_finite()
        || !origin.is_finite()
        || !direction.is_finite()
    {
        return None;
    }

    let direction = direction.normalize_or_zero();
    if direction == Vec3::ZERO {
        return None;
    }

    let grid_origin = origin + Vec3::splat(0.5);
    let mut cell = grid_origin.floor().as_ivec3();
    if is_solid(world, cell) {
        return Some(RayHit {
            block: cell,
            previous_empty: None,
        });
    }

    let step = [
        direction.x.signum() as i32,
        direction.y.signum() as i32,
        direction.z.signum() as i32,
    ];
    let direction = [direction.x, direction.y, direction.z];
    let origin = [grid_origin.x, grid_origin.y, grid_origin.z];
    let mut next_boundary = [0.0; 3];
    let mut delta = [0.0; 3];

    for axis in 0..3 {
        if step[axis] == 0 {
            next_boundary[axis] = f32::INFINITY;
            delta[axis] = f32::INFINITY;
        } else {
            let boundary = if step[axis] > 0 {
                cell[axis] as f32 + 1.0
            } else {
                cell[axis] as f32
            };
            next_boundary[axis] = (boundary - origin[axis]) / direction[axis];
            delta[axis] = 1.0 / direction[axis].abs();
        }
    }

    let mut previous_empty = Some(cell);
    loop {
        let axis = (0..3)
            .min_by(|&left, &right| next_boundary[left].total_cmp(&next_boundary[right]))
            .expect("three ray axes");
        let distance = next_boundary[axis];
        if distance > max_distance {
            return None;
        }

        cell[axis] += step[axis];
        next_boundary[axis] += delta[axis];
        if is_solid(world, cell) {
            return Some(RayHit {
                block: cell,
                previous_empty,
            });
        }
        previous_empty = Some(cell);
    }
}

fn is_solid(world: &World, voxel: IVec3) -> bool {
    world
        .voxel_at(voxel)
        .is_some_and(|block| block != BLOCK_AIR)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::block::BLOCK_STONE;
    use crate::world::chunk::Chunk;
    use std::sync::Arc;

    #[test]
    fn raycast_returns_hit_and_previous_empty_voxel() {
        let mut world = World::new();
        let mut chunk = Chunk::new(IVec3::ZERO);
        chunk.set_voxel(IVec3::new(3, 0, 0), BLOCK_STONE);
        world.chunks.insert(IVec3::ZERO, Arc::new(chunk));

        let hit = raycast(&world, Vec3::ZERO, Vec3::X, 6.0).unwrap();

        assert_eq!(hit.block, IVec3::new(3, 0, 0));
        assert_eq!(hit.previous_empty, Some(IVec3::new(2, 0, 0)));
    }

    #[test]
    fn raycast_does_not_hit_beyond_reach() {
        let mut world = World::new();
        let mut chunk = Chunk::new(IVec3::ZERO);
        chunk.set_voxel(IVec3::new(3, 0, 0), BLOCK_STONE);
        world.chunks.insert(IVec3::ZERO, Arc::new(chunk));

        assert!(raycast(&world, Vec3::ZERO, Vec3::X, 2.4).is_none());
    }

    #[test]
    fn raycast_handles_negative_world_coordinates() {
        let mut world = World::new();
        let mut chunk = Chunk::new(IVec3::new(-1, 0, 0));
        chunk.set_voxel(IVec3::new(15, 0, 0), BLOCK_STONE);
        world.chunks.insert(chunk.coords, Arc::new(chunk));

        let hit = raycast(&world, Vec3::new(1.0, 0.0, 0.0), -Vec3::X, 4.0).unwrap();

        assert_eq!(hit.block, IVec3::new(-1, 0, 0));
        assert_eq!(hit.previous_empty, Some(IVec3::ZERO));
    }
}
