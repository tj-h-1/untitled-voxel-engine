use crate::camera::camera::Camera;

pub const PLAYER_SPEED: f32 = 100.0;
pub const PLAYER_SENSITIVITY: f32 = 0.003;
pub const PLAYER_RENDER_DISTANCE: i32 = 10; // how many chunks away from the player to load

pub fn apply_movement(camera: &mut Camera, direction: glam::Vec3, speed: f32, delta_time: f32) {
        // apply movement to the player position
        camera.pos += direction * speed * delta_time
}