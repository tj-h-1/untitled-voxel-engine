use std::sync::Arc;
use std::time::Instant;

use wgpu::Device;
use wgpu::Queue;
use wgpu::RenderPipeline;
use wgpu::Surface;
use wgpu::SurfaceConfiguration;
use wgpu::TextureView;
use wgpu::BindGroup;
use wgpu::Texture;
use wgpu::Buffer;

use winit::window::Window;

use glam::IVec3;

use crate::camera::camera::Camera;
use crate::camera::camera::CameraUniform;
use crate::player::Player;

use crate::input::input::MoveKeys;

use crate::world::world::World;
use crate::world::chunk_streamer::ChunkStreamer;
use crate::world::block::Voxel;

#[derive(Default)]

pub struct App {
    // Option<> is used because it doesnt exist until the resumed() method is called
    pub state: Option<RenderState>,
}


pub struct RenderState {

    pub move_keys: MoveKeys,

    pub fps_count: i32,
    pub fps_timer: f32,
    pub last_frame: Instant,
    pub dtime: f32,

    pub world: World,
    pub chunk_streamer: ChunkStreamer,

    pub depth_view: TextureView,
    pub depth_texture: Texture,
    pub bind_group: BindGroup,
    pub uniform_buffer: Buffer,
    pub camera_uniform: CameraUniform,
    pub camera: Camera,
    pub player: Player,
    pub selected_block: Voxel,
    pub flight_mode: bool,
    pub flight_key_down: bool,
    pub crosshair_vertex_buffer: Buffer,
    pub crosshair_pipeline: RenderPipeline,
    pub render_pipeline: RenderPipeline,
    pub wireframe_pipeline: RenderPipeline,
    pub wireframe_enabled: bool,
    pub wireframe_key_down: bool,
    pub targeted_block: Option<IVec3>,
    pub target_outline_vertex_buffer: Buffer,
    pub target_outline_index_buffer: Buffer,
    pub chunk_buffers: Vec<(IVec3, Buffer, Buffer, Option<Buffer>, u32, u32)>,
    pub surface_config: SurfaceConfiguration,
    pub queue: Queue,
    pub device: Device,
    pub surface: Surface<'static>,
    // Arc<> is used so that it can be shared with the surface
    pub window: Arc<Window>,
}


