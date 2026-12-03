use glam::{IVec3, Vec3};

use crate::camera::camera::Camera;
use crate::input::input::MoveKeys;
use crate::world::world::World;

pub const PLAYER_SPEED: f32 = 6.0;
pub const PLAYER_SPRINT_SPEED: f32 = 9.0;
pub const PLAYER_FLY_SPEED: f32 = 15.0;
pub const PLAYER_SENSITIVITY: f32 = 0.003;
pub const PLAYER_RENDER_DISTANCE: i32 = 10;

const PLAYER_RADIUS: f32 = 0.3;
const PLAYER_HEIGHT: f32 = 1.8;
pub const PLAYER_EYE_HEIGHT: f32 = 1.62;
const GRAVITY: f32 = 24.0;
const JUMP_SPEED: f32 = 8.5;
const MAX_FALL_SPEED: f32 = 45.0;
const MAX_COLLISION_STEP: f32 = 0.2;

pub struct Player {
    pub feet: Vec3,
    pub vertical_velocity: f32,
    pub on_ground: bool,
}

impl Player {
    pub fn new(camera_position: Vec3) -> Self {
        Self {
            feet: camera_position - Vec3::Y * PLAYER_EYE_HEIGHT,
            vertical_velocity: 0.0,
            on_ground: false,
        }
    }

    pub fn camera_position(&self) -> Vec3 {
        self.feet + Vec3::Y * PLAYER_EYE_HEIGHT
    }

    pub fn intersects_voxel(&self, voxel: IVec3) -> bool {
        let epsilon = 0.001;
        let block_min = voxel.as_vec3() - Vec3::splat(0.5);
        let block_max = voxel.as_vec3() + Vec3::splat(0.5);
        let player_min = self.feet + Vec3::new(-PLAYER_RADIUS, 0.0, -PLAYER_RADIUS);
        let player_max = self.feet + Vec3::new(PLAYER_RADIUS, PLAYER_HEIGHT, PLAYER_RADIUS);

        player_min
            .cmplt(block_max - Vec3::splat(epsilon))
            .all()
            && block_min
                .cmplt(player_max - Vec3::splat(epsilon))
                .all()
    }

    pub fn update(
        &mut self,
        world: &World,
        camera: &Camera,
        keys: &MoveKeys,
        delta_time: f32,
        flight_mode: bool,
    ) {
        let delta_time = delta_time.clamp(0.0, 0.05);
        let forward = camera.movement_forward();
        let right = forward.cross(Vec3::Y).normalize_or_zero();
        let mut movement = Vec3::ZERO;

        if keys.w_press {
            movement += forward;
        }
        if keys.s_press {
            movement -= forward;
        }
        if keys.d_press {
            movement += right;
        }
        if keys.a_press {
            movement -= right;
        }

        if flight_mode {
            if keys.space_press {
                movement.y += 1.0;
            }
            if keys.lshift_press {
                movement.y -= 1.0;
            }
            if movement != Vec3::ZERO {
                self.feet += movement.normalize() * PLAYER_FLY_SPEED * delta_time;
            }
            self.vertical_velocity = 0.0;
            self.on_ground = false;
            return;
        }

        movement.y = 0.0;
        if movement != Vec3::ZERO {
            let speed = if keys.lshift_press {
                PLAYER_SPRINT_SPEED
            } else {
                PLAYER_SPEED
            };
            movement = movement.normalize() * speed * delta_time;
            self.move_axis(world, 0, movement.x);
            self.move_axis(world, 2, movement.z);
        }

        if self.on_ground && keys.space_press {
            self.vertical_velocity = JUMP_SPEED;
            self.on_ground = false;
        }
        self.vertical_velocity =
            (self.vertical_velocity - GRAVITY * delta_time).max(-MAX_FALL_SPEED);
        let vertical_step = self.vertical_velocity * delta_time;
        if self.move_axis(world, 1, vertical_step) {
            if self.vertical_velocity < 0.0 {
                self.on_ground = true;
            }
            self.vertical_velocity = 0.0;
        } else {
            self.on_ground = false;
        }
    }

    fn move_axis(&mut self, world: &World, axis: usize, distance: f32) -> bool {
        if distance == 0.0 {
            return false;
        }

        let steps = (distance.abs() / MAX_COLLISION_STEP).ceil().max(1.0) as usize;
        let step = distance / steps as f32;
        for _ in 0..steps {
            let mut candidate = self.feet;
            candidate[axis] += step;
            if collides(world, candidate) {
                return true;
            }
            self.feet = candidate;
        }
        false
    }
}

fn collides(world: &World, feet: Vec3) -> bool {
    let epsilon = 0.0001;
    let min = IVec3::new(
        (feet.x - PLAYER_RADIUS + 0.5 + epsilon).floor() as i32,
        (feet.y + 0.5 + epsilon).floor() as i32,
        (feet.z - PLAYER_RADIUS + 0.5 + epsilon).floor() as i32,
    );
    let max = IVec3::new(
        (feet.x + PLAYER_RADIUS + 0.5 - epsilon).floor() as i32,
        (feet.y + PLAYER_HEIGHT + 0.5 - epsilon).floor() as i32,
        (feet.z + PLAYER_RADIUS + 0.5 - epsilon).floor() as i32,
    );

    for x in min.x..=max.x {
        for y in min.y..=max.y {
            for z in min.z..=max.z {
                if world.is_solid_or_unloaded(IVec3::new(x, y, z)) {
                    return true;
                }
            }
        }
    }

    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::block::BLOCK_STONE;
    use crate::world::chunk::Chunk;
    use glam::{IVec2, Vec2};
    use std::sync::Arc;

    fn camera() -> Camera {
        Camera {
            pos: Vec3::ZERO,
            yaw: 0.0,
            pitch: 0.0,
        }
    }

    #[test]
    fn player_falls_and_stops_on_a_solid_block() {
        let mut world = World::new();
        let mut chunk = Chunk::new(IVec3::ZERO);
        chunk.set_voxel(IVec3::ZERO, BLOCK_STONE);
        world.chunks.insert(IVec3::ZERO, Arc::new(chunk));
        let mut player = Player::new(Vec3::new(0.0, 3.0, 0.0));

        for _ in 0..120 {
            player.update(&world, &camera(), &MoveKeys::new(), 1.0 / 60.0, false);
        }

        assert!(player.on_ground);
        assert!((player.feet.y - 0.5).abs() < 0.01);
    }

    #[test]
    fn player_cannot_walk_through_a_solid_wall() {
        let mut world = World::new();
        let mut chunk = Chunk::new(IVec3::ZERO);
        chunk.set_voxel(IVec3::new(0, 0, 0), BLOCK_STONE);
        chunk.set_voxel(IVec3::new(1, 1, 0), BLOCK_STONE);
        chunk.set_voxel(IVec3::new(1, 2, 0), BLOCK_STONE);
        world.chunks.insert(IVec3::ZERO, Arc::new(chunk));
        let mut player = Player::new(Vec3::new(0.0, 2.12, 0.0));
        player.feet.y = 0.5;
        let mut keys = MoveKeys::new();
        keys.d_press = true;

        player.update(&world, &camera(), &keys, 0.05, false);

        assert!(player.feet.x < 0.3);
    }

    #[test]
    fn player_jumps_from_the_ground() {
        let mut world = World::new();
        let mut chunk = Chunk::new(IVec3::ZERO);
        chunk.set_voxel(IVec3::ZERO, BLOCK_STONE);
        world.chunks.insert(IVec3::ZERO, Arc::new(chunk));
        let mut player = Player::new(Vec3::new(0.0, 0.5 + PLAYER_EYE_HEIGHT, 0.0));
        player.on_ground = true;
        let mut keys = MoveKeys::new();
        keys.space_press = true;

        player.update(&world, &camera(), &keys, 1.0 / 60.0, false);

        assert!(player.feet.y > 0.5);
        assert!(!player.on_ground);
    }

    #[test]
    fn left_shift_increases_walking_speed() {
        let mut world = World::new();
        for x in -2..=2 {
            for z in -2..=2 {
                world.set_terrain_column_top(IVec2::new(x, z), 0);
            }
        }
        let start = Vec3::new(0.0, 100.0, 0.0);
        let mut walk_keys = MoveKeys::new();
        walk_keys.w_press = true;
        let mut walk_player = Player::new(start + Vec3::Y * PLAYER_EYE_HEIGHT);
        walk_player.update(&world, &camera(), &walk_keys, 0.05, false);

        let mut sprint_keys = MoveKeys::new();
        sprint_keys.w_press = true;
        sprint_keys.lshift_press = true;
        let mut sprint_player = Player::new(start + Vec3::Y * PLAYER_EYE_HEIGHT);
        sprint_player.update(&world, &camera(), &sprint_keys, 0.05, false);

        let walk_delta = walk_player.feet - start;
        let sprint_delta = sprint_player.feet - start;
        let walk_distance = Vec2::new(walk_delta.x, walk_delta.z).length();
        let sprint_distance = Vec2::new(sprint_delta.x, sprint_delta.z).length();
        assert!(sprint_distance > walk_distance * 1.49);
    }

    #[test]
    fn flight_mode_moves_vertically_without_gravity() {
        let world = World::new();
        let mut player = Player::new(Vec3::ZERO);
        let mut keys = MoveKeys::new();
        keys.space_press = true;

        player.update(&world, &camera(), &keys, 0.05, true);

        assert!(player.feet.y > -PLAYER_EYE_HEIGHT);
        assert_eq!(player.vertical_velocity, 0.0);
    }

    #[test]
    fn player_hitbox_prevents_placing_blocks_inside_the_player() {
        let player = Player::new(Vec3::new(0.0, 0.5 + PLAYER_EYE_HEIGHT, 0.0));

        assert!(player.intersects_voxel(IVec3::new(0, 1, 0)));
        assert!(!player.intersects_voxel(IVec3::new(1, 1, 0)));
        assert!(!player.intersects_voxel(IVec3::ZERO));
    }
}
