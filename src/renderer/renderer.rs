use std::sync::Arc;
use std::time::Instant;
use std::time::Duration;
use std::collections::HashSet;

use bytemuck::cast_slice;

use wgpu::Adapter;
use wgpu::Buffer;
use wgpu::BufferBindingType;
use wgpu::BufferUsages;
use wgpu::CommandEncoder;
use wgpu::CommandEncoderDescriptor;
use wgpu::CompositeAlphaMode::Auto;
use wgpu::Device;
use wgpu::DeviceDescriptor;
use wgpu::IndexFormat;
use wgpu::Instance;
use wgpu::Operations;
use wgpu::PresentMode::Immediate;
use wgpu::Queue;
use wgpu::RenderPass;
use wgpu::RenderPassColorAttachment;
use wgpu::RenderPassDepthStencilAttachment;
use wgpu::RenderPassDescriptor;
use wgpu::RenderPipeline;
use wgpu::RequestAdapterOptions;
use wgpu::RequestAdapterOptionsBase;
use wgpu::StoreOp;
use wgpu::Surface;
use wgpu::SurfaceCapabilities;
use wgpu::SurfaceConfiguration;
use wgpu::SurfaceTexture;
use wgpu::TextureFormat;
use wgpu::TextureUsages;
use wgpu::TextureView;
use wgpu::TextureViewDescriptor;
use wgpu::BindGroupDescriptor;
use wgpu::BindGroupEntry;
use wgpu::BindGroupLayoutDescriptor;
use wgpu::BindGroupLayoutEntry;
use wgpu::BindGroup;
use wgpu::ShaderStages;
use wgpu::CommandBuffer;
use wgpu::BindGroupLayout;
use wgpu::util::DeviceExt;
use wgpu::Extent3d;
use wgpu::Texture;
use wgpu::util::BufferInitDescriptor;
use wgpu::TextureDescriptor;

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
use glam::IVec3;
use glam::Mat4;

use crate::camera::camera::Camera;
use crate::camera::camera::CameraUniform;

use crate::renderer::pipeline;

use crate::input::input::MoveKeys;

use crate::camera::frustum::Frustum;

use crate::world::chunk::CHUNK_LEN;
use crate::world::world::World;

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

    last_player_chunk: IVec3,
    world: World,

    depth_view: TextureView,
    depth_texture: Texture,
    bind_group: BindGroup,
    uniform_buffer: Buffer,
    camera_uniform: CameraUniform,
    camera: Camera,
    render_pipeline: RenderPipeline,
    chunk_buffers: Vec<(IVec3, Buffer, Buffer, u32)>,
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
        };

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

        let window_size: winit::dpi::PhysicalSize<u32> = window.inner_size();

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
                present_mode: Immediate,
                desired_maximum_frame_latency: 2,
                alpha_mode: Auto,
                view_formats: vec![],
            };

        // apply the set surface configuration
        surface.configure(&device, &surface_config);

        
        // world initialisation and chunk generation
        let mut world: World = World::new();
        world.generate_seed();

        // --- Rendering Pipeline initialisation ---

        let chunk_buffers = 
            world.meshes.iter()
            .filter(|(_, mesh)| !mesh
            .indices.is_empty())
            .map(|(pos, mesh)| {

            let vertex_buffer: Buffer = device.create_buffer_init(&BufferInitDescriptor {

                label: Some(&format!("Vertex Buffer for chunk at position {pos}")),
                contents: cast_slice(&mesh.vertices), 
                usage: BufferUsages::VERTEX,
            });
            let index_buffer: Buffer = device.create_buffer_init(&BufferInitDescriptor {

                label: Some(&format!("Index Buffer for chunk at position {pos}")),
                contents: cast_slice(&mesh.indices), 
                usage: BufferUsages::INDEX,
            });

            (*pos, vertex_buffer, index_buffer, mesh.indices.len() as u32)
        }).collect();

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
                visibility: ShaderStages::VERTEX,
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


        let render_pipeline: RenderPipeline = pipeline::create_pipeline(&device, &surface_config, &bind_group_layout);

        // --- general timing and input initialisation ---
        window.set_cursor_grab(CursorGrabMode::Locked).ok();
        window.set_cursor_visible(false);

        
        let last_frame: Instant = Instant::now();
        let fps_timer: f32 = Duration::ZERO.as_secs_f32();
        let fps_count: i32 = 0;
        let dtime: f32 = Duration::ZERO.as_secs_f32();
        let move_keys: MoveKeys = MoveKeys::new();
        let speed: f32 = 100.0;
        let sensitivity: f32 = 0.003;

        // store stuff for later use
        self.state = Some(RenderState {
            window,
            surface,
            device,
            queue,
            surface_config,
            render_pipeline,
            chunk_buffers,
            camera,
            camera_uniform,
            uniform_buffer,
            bind_group,
            depth_texture,
            depth_view,

            world,
            last_player_chunk: IVec3::MAX,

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
                // flush all pending gpu work before exiting
                if let Some(state) = &self.state {
                    state.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
                }
                event_loop.exit();
            }
        
            WindowEvent::Resized(new_size) => {

                if new_size.width > 0 && new_size.height > 0 {
                    // redefine a new surface_config with only the new height and width
                    let surface_config: &mut wgpu::wgt::SurfaceConfiguration<Vec<TextureFormat>> =
                        &mut state.surface_config;

                    surface_config.height = new_size.height;
                    surface_config.width = new_size.width;

                    let depth_texture: Texture = state.device.create_texture(&TextureDescriptor {

                        label: Some("Depth Texture"),
                        size: Extent3d {width: new_size.width, height: new_size.height, depth_or_array_layers: 1},
                        dimension: wgpu::TextureDimension::D2,
                        format: TextureFormat::Depth32Float,
                        mip_level_count: 1,
                        sample_count: 1,
                        usage: TextureUsages::RENDER_ATTACHMENT,
                        view_formats: &[],
                    });
                    let depth_view = depth_texture.create_view(&TextureViewDescriptor::default());
                
                    // apply surface config
                    state
                        .surface
                        .configure(&state.device, &state.surface_config);
                    state
                        .depth_texture
                        .create_view(&TextureViewDescriptor::default());
                    state.
                        depth_texture = depth_texture;
                    state.
                        depth_view = depth_view;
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
                    PhysicalKey::Code(KeyCode::Space) => state.move_keys.space_press = pressed,
                    PhysicalKey::Code(KeyCode::ShiftLeft) => state.move_keys.lshift_press = pressed,
                    // clear all vertices and indices and reload chunk mesh with new terrain generation for testing purposes when F1 is pressed
                    //PhysicalKey::Code(KeyCode::F1) => {
                    //    state.world.meshes.get_mut(&IVec3::ZERO).unwrap().0.clear();
                    //    state.world.meshes.get_mut(&IVec3::ZERO).unwrap().1.clear();
                    //    state.world.chunks.get_mut(&IVec3::ZERO).unwrap().generate_terrain(state.world.seed);
                    //    state.world.meshes.get_mut(&IVec3::ZERO).unwrap().0.clear();
                    //    state.world.meshes.get_mut(&IVec3::ZERO).unwrap().1.clear();
                    //    state.vertex_buffer = state.device.create_buffer_init(&BufferInitDescriptor { 
                    //        label: Some("Vertex Buffer"),
                    //        contents: cast_slice(&state.world.meshes.get(&IVec3::ZERO).unwrap().0),
                    //        usage: BufferUsages::VERTEX,
                    //    });
                    //    state.index_buffer = state.device.create_buffer_init(&BufferInitDescriptor { 
                    //        label: Some("Index Buffer"),
                    //        contents: cast_slice(&state.world.meshes.get(&IVec3::ZERO).unwrap().1),
                    //        usage: BufferUsages::INDEX,
                    //    });
                    //}
                    PhysicalKey::Code(KeyCode::Escape) => event_loop.exit(),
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
                let up = Vec3::Y;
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
                if state.move_keys.space_press {
                    
                    state.camera.pos += up * state.speed * state.dtime;
                }
                if state.move_keys.lshift_press {
                    
                    state.camera.pos += -up * state.speed * state.dtime;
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

                state.queue.write_buffer(
                    &state.uniform_buffer,
                    0,
                    cast_slice(&[state.camera_uniform]),
                );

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
                        depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                            view: &state.depth_view,
                            depth_ops: Some(Operations {
                                load: wgpu::LoadOp::Clear(1.0),
                                store: StoreOp::Store,
                            }),
                            stencil_ops: None,
                        }),
                        timestamp_writes: None,
                        occlusion_query_set: None,
                        multiview_mask: None,
                    });

                // update the view projection matrix
                state
                    .camera_uniform
                    .update_view_proj(&state.camera, &state.surface_config);

                let player_chunk = (state.camera.pos / CHUNK_LEN as f32).floor().as_ivec3();

                if player_chunk != state.last_player_chunk {
                    state.last_player_chunk = player_chunk;

                    // figure out which chunks were added or removed
                    let before: HashSet<IVec3> = state.world.meshes.keys().copied().collect();
                    state.world.update(player_chunk);
                    let after: HashSet<IVec3> = state.world.meshes.keys().copied().collect();

                    // remove buffers for unloaded chunks
                    state.chunk_buffers.retain(|(pos, _, _, _)| {
                        state.world.meshes.get(pos)
                            .map(|m| !m.indices.is_empty())
                            .unwrap_or(false)
                    });

                    // add buffers for newly loaded chunks
                    for pos in after.difference(&before) {
                        // create buffers for just this chunk and push to chunk_buffers
                        let mesh = state.world.meshes.get(pos).unwrap();
                        if mesh.indices.is_empty() {
                            continue; // skip empty meshes
                        }
                        let vertex_buffer: Buffer = state.device.create_buffer_init(&BufferInitDescriptor {

                            label: Some(&format!("Vertex Buffer for chunk at position {pos}")),
                            contents: cast_slice(&mesh.vertices), 
                            usage: BufferUsages::VERTEX,
                        });
                        let index_buffer: Buffer = state.device.create_buffer_init(&BufferInitDescriptor {

                            label: Some(&format!("Index Buffer for chunk at position {pos}")),
                            contents: cast_slice(&mesh.indices), 
                            usage: BufferUsages::INDEX,
                        });
                        state.chunk_buffers.push((*pos, vertex_buffer, index_buffer, mesh.indices.len() as u32));
                    }
                }

                let frustum: Frustum = Frustum::from_matrix(Mat4::from_cols_array_2d(&state.camera_uniform.view_proj));

                render_pass.set_pipeline(&state.render_pipeline);
                render_pass.set_bind_group(0, &state.bind_group, &[]);

                for (chunk_pos, vb, ib, index_count) in &state.chunk_buffers {
                    if frustum.is_chunk_visible(*chunk_pos) {
                        render_pass.set_vertex_buffer(0, vb.slice(..));
                        render_pass.set_index_buffer(ib.slice(..), IndexFormat::Uint32);
                        render_pass.draw_indexed(0..*index_count, 0, 0..1);
                    }
                }
                 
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

    // called upon any event specifically from a device, such as a mouse
    fn device_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        _device_id: winit::event::DeviceId,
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

                state.camera.pitch = state.camera.pitch.clamp(-1.5, 1.5);
            }

            _ => {}
        }
    }
}
