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
    pub view_proj: [[f32; 4]; 4],
    pub light_dir: [f32; 3],
    pub _padding: f32,
}

impl Camera {

    pub fn forward(&self) -> Vec3 {
        Vec3::new(
            self.yaw.sin() * self.pitch.cos(),
            self.pitch.sin(),
            -self.yaw.cos() * self.pitch.cos(),
        ).normalize()
    }

    pub fn movement_forward(&self) -> Vec3 {
        Vec3::new(
            self.yaw.sin(),
            0.0,
            -self.yaw.cos(),
        ).normalize()
    }

    pub fn build_view_mat(&self) -> Mat4 {

        let view_mat: Mat4 = Mat4::look_to_rh(
            self.pos,
            self.forward(),
            Vec3::Y,
        );

        view_mat
    }

    pub fn build_proj_mat(surface_config: &SurfaceConfiguration) -> Mat4 {

        let proj_mat: Mat4 = Mat4::perspective_rh(
            90.0_f32.to_radians(),
            surface_config.width as f32 / surface_config.height as f32,
            0.1,
            10000.0,
        );
        proj_mat
    }

    pub fn build_view_proj_mat(view: Mat4, projection: Mat4) -> [[f32; 4]; 4] {

        let view_proj_mat: Mat4 = projection * view;
        return view_proj_mat.to_cols_array_2d();
    }

    
}

impl CameraUniform {
    pub fn new() -> Self {

        Self {

            view_proj: Mat4::IDENTITY.to_cols_array_2d(),
            light_dir: Vec3::new(-0.4, -1.0, -0.3).normalize().to_array(),
            _padding: 0.0,
        }
    }

    pub fn update_view_proj(&mut self, camera: &Camera, surface_config: &SurfaceConfiguration) {

        let view_mat: Mat4 = camera.build_view_mat();
        let proj_mat: Mat4 = Camera::build_proj_mat(surface_config);
        self.view_proj = Camera::build_view_proj_mat(view_mat, proj_mat);
    }

}
