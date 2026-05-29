use std::mem::size_of;
use std::sync::Arc;
use std::time::Instant;
use std::time::Duration;

use bytemuck::cast_slice;

use wgpu::Adapter;
use wgpu::BlendState;
use wgpu::Buffer;
use wgpu::BufferAddress;
use wgpu::BufferBindingType;
use wgpu::BufferUsages;
use wgpu::ColorTargetState;
use wgpu::ColorWrites;
use wgpu::CommandBuffer;
use wgpu::CommandEncoder;
use wgpu::CommandEncoderDescriptor;
use wgpu::CompositeAlphaMode::Auto;
use wgpu::Device;
use wgpu::DeviceDescriptor;
use wgpu::Face;
use wgpu::FragmentState;
use wgpu::FrontFace;
use wgpu::IndexFormat;
use wgpu::Instance;
use wgpu::MultisampleState;
use wgpu::PipelineCompilationOptions;
use wgpu::PipelineLayout;
use wgpu::PipelineLayoutDescriptor;
use wgpu::PolygonMode;
use wgpu::PresentMode::Fifo;
use wgpu::PrimitiveState;
use wgpu::PrimitiveTopology;
use wgpu::Queue;
use wgpu::RenderPass;
use wgpu::RenderPassColorAttachment;
use wgpu::RenderPassDescriptor;
use wgpu::RenderPipeline;
use wgpu::RenderPipelineDescriptor;
use wgpu::RequestAdapterOptions;
use wgpu::RequestAdapterOptionsBase;
use wgpu::ShaderModule;
use wgpu::ShaderModuleDescriptor;
use wgpu::ShaderSource;
use wgpu::StoreOp;
use wgpu::Surface;
use wgpu::SurfaceCapabilities;
use wgpu::SurfaceConfiguration;
use wgpu::SurfaceTexture;
use wgpu::TextureFormat;
use wgpu::TextureUsages;
use wgpu::TextureView;
use wgpu::TextureViewDescriptor;
use wgpu::VertexAttribute;
use wgpu::VertexBufferLayout;
use wgpu::VertexFormat;
use wgpu::VertexState;
use wgpu::VertexStepMode;
use wgpu::util::BufferInitDescriptor;
use wgpu::util::DeviceExt;
use wgpu::BindGroupLayout;
use wgpu::ShaderStages;
use wgpu::BindGroup;
use wgpu::BindGroupDescriptor;
use wgpu::BindGroupEntry;
use wgpu::BindGroupLayoutDescriptor;
use wgpu::BindGroupLayoutEntry;

use winit::application::ApplicationHandler;
use winit::event::DeviceEvent;
use winit::event::ElementState;
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;
use winit::keyboard::KeyCode;
use winit::window::Window;
use winit::window::WindowAttributes;
use winit::window::WindowId;
use winit::keyboard::PhysicalKey;
use winit::window::CursorGrabMode;

use pollster::FutureExt;

use glam::Vec3;

use crate::camera::Camera;
use crate::camera::CameraUniform;

use crate::vertex::INDICES;
use crate::vertex::VERTICES;
use crate::vertex::Vertex;

use crate::input::MoveKeys;

#[derive(Default)]

pub struct App {
    // Option<> is used because it doesnt exist until the resumed() method is called
    state: Option<RenderState>,
}

pub struct RenderState {

    sensitivity: f32,
    speed: f32,
    move_keys: MoveKeys,

    fps_count: i32,
    fps_timer: f32,
    last_frame: Instant,
    dtime: f32,

    bind_group: BindGroup,
    uniform_buffer: Buffer,
    camera_uniform: CameraUniform,
    camera: Camera,
    render_pipeline: RenderPipeline,
    index_buffer: Buffer,
    vertex_buffer: Buffer,
    surface_config: SurfaceConfiguration,
    queue: Queue,
    device: Device,
    surface: Surface<'static>,
    // Arc<> is used so that it can be shared with the surface
    window: Arc<Window>,
}

impl ApplicationHandler for App {
    // called when window creation is needed
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        // --- Window and GPU initialisation ---

        // check if state is initialised, return early if its not
        if self.state.is_some() {
            return;
        }

        // set default window attributes
        let window_attributes: WindowAttributes =
            WindowAttributes::default().with_title("Untitled Voxel Engine - FPS: ---");

        // actually make the window using the set attributes
        // and wrap it in an Arc to allow shared ownership
        let window: Arc<Window> = Arc::new(
            event_loop
                .create_window(window_attributes)
                .expect("Failed to create window"),
        );

        // used later in surface_config
        let window_size: winit::dpi::PhysicalSize<u32> = window.inner_size();

        // initialise a wgpu instance with default options
        let instance: Instance = Instance::default();
        // initialise a wgpu surface with the instance to allow rendering to the window
        let surface: Surface<'static> = instance.create_surface(window.clone()).unwrap();

        // initialise adapter options for the adapter
        let adapter_options: RequestAdapterOptionsBase<&Surface<'_>> =
            RequestAdapterOptions::default();
        // initialise adapter
        let adapter: Adapter = instance
            .request_adapter(&adapter_options)
            .block_on()
            .expect("Failed to find a suitable GPU adapter");

        // grab surface capabilities for later use in surface_config
        let surface_caps: SurfaceCapabilities = surface.get_capabilities(&adapter);

        // initialise device descriptor for device
        let device_descriptor: DeviceDescriptor = DeviceDescriptor::default();
        // initialise wgpu device to connect wgpu to users GPU
        let (device, queue) = adapter
            .request_device(&device_descriptor)
            .block_on()
            .expect("Failed to find a suitable GPU device");

        // initialise surface configuration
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

        // --- Rendering Pipeline initialisation ---

        // define a shader module and attach shader file
        let shader: ShaderModule = device.create_shader_module(ShaderModuleDescriptor {
            label: Some("Shader"),
            source: ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
        });

        // initialise a vertex buffer layout
        let vertex_buffer_layout: VertexBufferLayout<'_> = VertexBufferLayout {
            array_stride: size_of::<Vertex>() as BufferAddress,
            step_mode: VertexStepMode::Vertex,
            attributes: &[
                VertexAttribute {
                    format: VertexFormat::Float32x3,
                    offset: 0,
                    shader_location: 0,
                },
                VertexAttribute {
                    format: VertexFormat::Float32x3,
                    offset: size_of::<[f32; 3]>() as BufferAddress,
                    shader_location: 1,
                },
            ],
        };

        // initialise index buffer
        let index_buffer: Buffer = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("Index Buffer"),
            contents: cast_slice(&INDICES),
            usage: BufferUsages::INDEX,
        });

        // initialise vertex buffer
        let vertex_buffer: wgpu::Buffer = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("Vertex Buffer"),
            contents: cast_slice(&VERTICES),
            usage: BufferUsages::VERTEX,
        });

        // initialise a camera
        let camera: Camera = Camera {
            pos: Vec3 {
                x: 0.0,
                y: 0.0,
                z: 3.0,
            },
            pitch: 0.0,
            yaw: 0.0,
        };

        // initialise camera uniform
        let camera_uniform: CameraUniform = CameraUniform::new();

        // initialise uniform buffer
        let uniform_buffer: wgpu::Buffer = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("Uniform Buffer"),
            contents: &cast_slice(&[camera_uniform]),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        // initialise bind group layout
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
                visibility: ShaderStages::VERTEX,
            }],
        });

        // initisalise bind group
        let bind_group: wgpu::BindGroup = device.create_bind_group(&BindGroupDescriptor {
            label: Some("Bind group"),
            entries: &[BindGroupEntry {
                binding: 0,
                resource: uniform_buffer.as_entire_binding(),
            }],
            layout: &bind_group_layout,
        });

        // initialise render pipeline layout
        let render_pipeline_layout: PipelineLayout =
            device.create_pipeline_layout(&PipelineLayoutDescriptor {
                label: Some("Render Pipeline Layout"),
                bind_group_layouts: &[&bind_group_layout],
                immediate_size: 0,
        });

        // define the render pipeline
        let render_pipeline: RenderPipeline =
            device.create_render_pipeline(&RenderPipelineDescriptor {
                label: Some("Render Pipeline"),
                layout: Some(&render_pipeline_layout),
                vertex: VertexState {
                    module: &shader,
                    entry_point: Some("vs_main"),
                    compilation_options: PipelineCompilationOptions::default(),
                    buffers: &[vertex_buffer_layout],
                },
                fragment: Some(FragmentState {
                    module: &shader,
                    entry_point: Some("fs_main"),
                    compilation_options: PipelineCompilationOptions::default(),
                    targets: &[Some(ColorTargetState {
                        format: surface_config.format,
                        blend: Some(BlendState::REPLACE),
                        write_mask: ColorWrites::ALL,
                    })],
                }),
                primitive: PrimitiveState {
                    topology: PrimitiveTopology::TriangleList,
                    strip_index_format: None,
                    front_face: FrontFace::Ccw,
                    cull_mode: Some(Face::Back),
                    unclipped_depth: false,
                    polygon_mode: PolygonMode::Fill,
                    conservative: false,
                },
                depth_stencil: None,
                multisample: MultisampleState {
                    count: 1,
                    mask: !0,
                    alpha_to_coverage_enabled: false,
                },
                multiview_mask: None,
                cache: None,
            });

        // grab cursor for looking around in 3d space
        window.set_cursor_grab(CursorGrabMode::Locked);
        window.set_cursor_visible(true);

        // initialise last frame for fps calculations
        let last_frame: Instant = Instant::now();
        let fps_timer: f32 = Duration::ZERO.as_secs_f32();
        let fps_count: i32 = 0;
        let dtime: f32 = Duration::ZERO.as_secs_f32();

        // initialise move_keys
        let move_keys: MoveKeys = MoveKeys::new();
        let speed: f32 = 5.0;
        let sensitivity: f32 = 0.003;

        // store stuff for later use
        self.state = Some(RenderState {
            window,
            surface,
            device,
            queue,
            surface_config,
            render_pipeline,
            vertex_buffer,
            index_buffer,
            camera,
            camera_uniform,
            uniform_buffer,
            bind_group,

            last_frame,
            fps_timer,
            fps_count,
            dtime,

            move_keys,
            speed,
            sensitivity,
        })
    }

    // called upon any window specific event
    // e.g. CloseRequested happens when the close or 'X' button is pressed in the window
    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        if self.state.is_none() {
            return;
        }

        // initialise render state
        let state: &mut RenderState = self.state.as_mut().expect("Not initialised");

        // event handling
        match event {
            WindowEvent::CloseRequested => {

                println!("Event: CloseRequested; Closing Engine.");
                event_loop.exit();
            }
            WindowEvent::Resized(new_size) => {

                if new_size.width > 0 && new_size.height > 0 {
                    // redefine a new surface_config with only the new height and width
                    let surface_config: &mut wgpu::wgt::SurfaceConfiguration<Vec<TextureFormat>> =
                        &mut state.surface_config;

                    surface_config.height = new_size.height;
                    surface_config.width = new_size.width;

                    // apply surface config
                    state
                        .surface
                        .configure(&state.device, &state.surface_config);
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let pressed: bool = match event.state {
                    ElementState::Pressed => true,
                    ElementState::Released => false,
                };
            
                match event.physical_key {
                    PhysicalKey::Code(KeyCode::KeyW) => state.move_keys.w_press = pressed,
                    PhysicalKey::Code(KeyCode::KeyA) => state.move_keys.a_press = pressed,
                    PhysicalKey::Code(KeyCode::KeyS) => state.move_keys.s_press = pressed,
                    PhysicalKey::Code(KeyCode::KeyD) => state.move_keys.d_press = pressed,
                    _ => {}
                }
            }

            WindowEvent::RedrawRequested => {

                //update last_frame 
                let current_frame: Instant = Instant::now();
                state.dtime = current_frame.duration_since(state.last_frame).as_secs_f32();
                state.last_frame = current_frame;

                state.fps_timer += state.dtime;
                state.fps_count += 1;

                if state.fps_timer >= Duration::from_secs(1).as_secs_f32() {
                    // display fps in window title
                    let average_fps: f32 = state.fps_count as f32 / state.fps_timer;
                    state.window.set_title(&format!("Untitled Voxel Engine - FPS: {average_fps:.2}"));

                    // reset accumulators
                    state.fps_timer = Duration::ZERO.as_secs_f32();
                    state.fps_count = 0;
                }

                let right: Vec3 = state.camera.forward().cross(Vec3::Y).normalize();
                // apply movement to camera
                if state.move_keys.w_press {
                    
                    state.camera.pos += state.camera.forward() * state.speed * state.dtime;
                }
                if state.move_keys.a_press {
                    
                    state.camera.pos += -right * state.speed * state.dtime;
                }
                if state.move_keys.s_press {
                    
                    state.camera.pos += -state.camera.forward() * state.speed * state.dtime;
                }
                if state.move_keys.d_press {
                    
                    state.camera.pos += right * state.speed * state.dtime;
                }
                

                // initialise the frame that is being built
                let frame: SurfaceTexture = state
                    .surface
                    .get_current_texture()
                    .expect("surface should be initialised");

                // initialise the view to the frame
                let view: TextureView =
                    frame.texture.create_view(&TextureViewDescriptor::default());
                // initialise a command encoder to encode gpu commands
                let mut encoder: CommandEncoder = state
                    .device
                    .create_command_encoder(&CommandEncoderDescriptor::default());

                // initialise the render pass so a color can be rendered to the screen every frame
                let mut render_pass: RenderPass<'_> =
                    encoder.begin_render_pass(&RenderPassDescriptor {

                        label: Some("Render Pass"),
                        color_attachments: &[Some(RenderPassColorAttachment {

                            view: &view,
                            depth_slice: None,
                            resolve_target: None,
                            ops: wgpu::Operations {
                                load: wgpu::LoadOp::Clear(wgpu::Color {

                                    // background color
                                    r: 0.1,
                                    g: 0.2,
                                    b: 0.3,
                                    a: 1.0,
                                }),
                                store: StoreOp::Store,
                            },
                        })],
                        depth_stencil_attachment: None,
                        timestamp_writes: None,
                        occlusion_query_set: None,
                        multiview_mask: None,
                    });

                // update the view projection matrix
                state
                    .camera_uniform
                    .update_view_proj(&state.camera, &state.surface_config);
                state.queue.write_buffer(
                    &state.uniform_buffer,
                    0,
                    cast_slice(&[state.camera_uniform]),
                );

                render_pass.set_pipeline(&state.render_pipeline);
                render_pass.set_vertex_buffer(0, state.vertex_buffer.slice(..));
                render_pass.set_index_buffer(state.index_buffer.slice(..), IndexFormat::Uint16);
                render_pass.set_bind_group(0, &state.bind_group, &[]); 
                
                render_pass.draw_indexed(0..6, 0, 0..1);

                // drop the borrow of render_pass
                drop(render_pass);

                let command_buffer: CommandBuffer = encoder.finish();
                // submit the buffer and present the built frame
                state.queue.submit(std::iter::once(command_buffer));

                frame.present();
                state.window.request_redraw();
            }
            // ignore anything else
            _ => {}
        }
    }

    fn device_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        device_id: winit::event::DeviceId,
        event: DeviceEvent,
    )
    {
        if self.state.is_none() {
            return;
        }

        // initialise render state
        let state: &mut RenderState = self.state.as_mut().expect("Not initialised");

        match event{
            DeviceEvent::MouseMotion { delta: (dx, dy)} => {
                
                state.camera.yaw += dx as f32 * state.sensitivity;
                state.camera.pitch += -dy as f32 * state.sensitivity;

                state.camera.pitch.clamp(5.0, 85.0);
            }

            _ => {}
        }
    }
}
