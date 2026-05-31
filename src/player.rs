use crate::camera::camera::Camera;

pub const PLAYER_SPEED: f32 = 100.0;

pub fn apply_movement(camera: &mut Camera, direction: glam::Vec3, speed: f32, delta_time: f32) {
        // apply movement to the player position
        camera.pos += direction * speed * delta_time
}