use glam::Mat4;
use glam::Vec3;

use wgpu::SurfaceConfiguration;

pub struct Camera {
    pub pos: Vec3,
    pub yaw: f32,
    pub pitch: f32,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct CameraUniform {
    view_proj: [[f32; 4]; 4],
}

impl Camera {
    pub fn build_view_mat(&self) -> Mat4 {

        let view_mat: Mat4 = Mat4::look_to_rh(
            self.pos,
            Vec3 {
                x: self.yaw.sin() * self.pitch.cos(),
                y: self.pitch.sin(),
                z: -self.yaw.cos() * self.pitch.cos(),
            },
            Vec3::Y,
        );

        return view_mat;
    }

    pub fn build_proj_mat(surface_config: &SurfaceConfiguration) -> Mat4 {

        let proj_mat: Mat4 = Mat4::perspective_rh(
            60.0_f32.to_radians(),
            surface_config.width as f32 / surface_config.height as f32,
            0.1,
            100.0,
        );
        return proj_mat;
    }

    pub fn build_view_proj_mat(view: Mat4, projection: Mat4) -> [[f32; 4]; 4] {

        let view_proj_mat: Mat4 = projection * view;
        return view_proj_mat.to_cols_array_2d();
    }

    pub fn forward(&self) -> Vec3 {
        Vec3::new(
            self.yaw.sin() * self.pitch.cos(),
            self.pitch.sin(),
            -self.yaw.cos() * self.pitch.cos(),
        ).normalize()
    }
}

impl CameraUniform {
    pub fn new() -> Self {

        Self {

            view_proj: Mat4::IDENTITY.to_cols_array_2d(),
        }
    }

    pub fn update_view_proj(&mut self, camera: &Camera, surface_config: &SurfaceConfiguration) {

        let view_mat: Mat4 = camera.build_view_mat();
        let proj_mat: Mat4 = Camera::build_proj_mat(surface_config);
        self.view_proj = Camera::build_view_proj_mat(view_mat, proj_mat);
    }

}
