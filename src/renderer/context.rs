use std::sync::Arc;

use bytemuck::cast_slice;

use wgpu::{
    Adapter, BindGroupDescriptor, BindGroupEntry, BindGroupLayout, 
    BindGroupLayoutDescriptor, BindGroupLayoutEntry,
    BufferBindingType, CompositeAlphaMode::Auto, BindGroup,
    DeviceDescriptor, Extent3d, Instance, PresentMode::Fifo, 
    RequestAdapterOptions, RequestAdapterOptionsBase, 
    ShaderStages, Surface, SurfaceCapabilities, SurfaceConfiguration, 
    Texture, TextureDescriptor, TextureFormat, TextureUsages, 
    TextureView, TextureViewDescriptor, Device,
    util::{BufferInitDescriptor, DeviceExt},
};

use winit::{
    window::{Window, WindowAttributes},
    event_loop::ActiveEventLoop,
};

use pollster::FutureExt;

use crate::camera::camera::{CameraUniform};

use crate::renderer::renderer::RenderState;


pub fn window_init(state: &mut Option<RenderState>, event_loop: &ActiveEventLoop) -> (Arc<Window>, winit::dpi::PhysicalSize<u32>) {

        // --- Window initialisation ---

        // check if state is initialised, return early if its not
        if state.is_some() {
            panic!("State is already initialised");
        };

        // set default window attributes
        let window_attributes: WindowAttributes =
            WindowAttributes::default().with_title("Untitled Voxel Engine - FPS: ---").with_maximized(false);

        // actually make the window using the set attributes
        // and wrap it in an Arc to allow shared ownership
        let window: Arc<Window> = Arc::new(
            event_loop
                .create_window(window_attributes)
                .expect("Failed to create window"),
        );

        let window_size: winit::dpi::PhysicalSize<u32> = window.inner_size();
        (window, window_size)
}

pub fn gpu_init(window: &Arc<Window>, window_size: &winit::dpi::PhysicalSize<u32>) -> (Device, SurfaceConfiguration, Surface<'static>, wgpu::Queue) {

    let instance: Instance = Instance::default();
    let surface: Surface<'static> = instance.create_surface(window.clone()).unwrap();

    let adapter_options: RequestAdapterOptionsBase<&Surface<'_>> =
            RequestAdapterOptions::default();

    let adapter: Adapter = instance
        .request_adapter(&adapter_options)
        .block_on()
        .expect("Failed to find a suitable GPU adapter");

    let surface_caps: SurfaceCapabilities = surface.get_capabilities(&adapter);

    let device_descriptor: DeviceDescriptor = DeviceDescriptor::default();
    let (device, queue) = adapter
        .request_device(&device_descriptor)
        .block_on()
        .expect("Failed to find a suitable GPU device");

    let surface_config: wgpu::wgt::SurfaceConfiguration<Vec<wgpu::TextureFormat>> =
        SurfaceConfiguration {
            usage: TextureUsages::RENDER_ATTACHMENT,
            format: surface_caps.formats[0],
            width: window_size.width,
            height: window_size.height,
            present_mode: Fifo,
            desired_maximum_frame_latency: 2,
            alpha_mode: Auto,
            view_formats: vec![],
        };

        // apply the set surface configuration
        surface.configure(&device, &surface_config);
        (device, surface_config, surface, queue)
}

pub fn render_pipeline_init(device: &Device, window_size: &winit::dpi::PhysicalSize<u32>) -> (Texture, TextureView, BindGroup, wgpu::Buffer, CameraUniform, BindGroupLayout) {

    // --- Rendering Pipeline initialisation ---

        let camera_uniform: CameraUniform = CameraUniform::new();
        let uniform_buffer: wgpu::Buffer = device.create_buffer_init(&BufferInitDescriptor { 
            label: Some("Uniform Buffer"),
            contents: &cast_slice(&[camera_uniform]),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let bind_group_layout: BindGroupLayout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {

            label: Some("Bind group layout"),
            entries: &[BindGroupLayoutEntry {

                binding: 0,
                count: None,
                ty: wgpu::BindingType::Buffer {
                    ty: BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                visibility: ShaderStages::VERTEX | ShaderStages::FRAGMENT,
            }],
        });

        let bind_group: wgpu::BindGroup = device.create_bind_group(&BindGroupDescriptor {
            label: Some("Bind group"),
            entries: &[BindGroupEntry {
                binding: 0,
                resource: uniform_buffer.as_entire_binding(),
            }],
            layout: &bind_group_layout,
        });

        // initialise depth texture for use in depth buffer
        let depth_texture: Texture = device.create_texture(&TextureDescriptor {

            label: Some("Depth Texture"),
            size: Extent3d {width: window_size.width, height: window_size.height, depth_or_array_layers: 1},
            dimension: wgpu::TextureDimension::D2,
            format: TextureFormat::Depth32Float,
            mip_level_count: 1,
            sample_count: 1,
            usage: TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });

        let depth_view: TextureView = depth_texture.create_view(&TextureViewDescriptor::default());

        (depth_texture, depth_view, bind_group, uniform_buffer, camera_uniform, bind_group_layout)
}