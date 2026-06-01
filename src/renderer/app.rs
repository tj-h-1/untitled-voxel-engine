use std::time::{Duration, Instant};

use bytemuck::cast_slice;

use wgpu::{
    
    Buffer,BufferUsages, CommandBuffer, CommandEncoder, 
    Operations, RenderPass, RenderPassColorAttachment,
    RenderPassDepthStencilAttachment, RenderPassDescriptor, 
    StoreOp,SurfaceTexture, TextureView, TextureViewDescriptor,
    util::{BufferInitDescriptor, DeviceExt},
};

use winit::{
    application::ApplicationHandler,
    event::{DeviceEvent, ElementState, WindowEvent},
    event_loop::ActiveEventLoop,
    keyboard::{KeyCode, PhysicalKey},
    window::{CursorGrabMode, WindowId},
};

use glam::{IVec3, Vec3};

use crate::{input::input::MoveKeys, renderer::crosshair_pass};
use crate::player::{PLAYER_SENSITIVITY, apply_movement};
use crate::renderer::chunk_pass;
use crate::renderer::context::{gpu_init, render_pipeline_init, window_init};
use crate::renderer::pipeline::create_pipeline;
use crate::world::chunk::{CHUNK_LEN};
use crate::world::world::World;
use crate::renderer::renderer::App;
use crate::renderer::renderer::RenderState;
use crate::camera::camera::Camera;
use crate::renderer::depth::{depth_view, resize};
use crate::player::PLAYER_SPEED;

impl ApplicationHandler for App {
    // called when window creation is needed
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        
        let (window, window_size) = window_init(&mut self.state, &event_loop);
        let (device, surface_config, surface, queue) = gpu_init(&window, &window_size);

        // world initialisation
        let mut world: World = World::new();
        world.generate_seed();

        let (depth_texture, depth_view, bind_group, uniform_buffer, camera_uniform, bind_group_layout) = render_pipeline_init(&device, &window_size);
        let render_pipeline = create_pipeline(&device, &surface_config, &bind_group_layout);
        let (crosshair_pipeline, crosshair_vertex_buffer) = crosshair_pass::crosshair_pipeline_init(&device, &surface_config);

        let chunk_buffers: Vec<(glam::IVec3, Buffer, Buffer, u32)> = 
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
        // --- general timing and input initialisation ---
        window.set_cursor_grab(CursorGrabMode::Locked).ok();
        window.set_cursor_visible(false);

        
        let last_frame: Instant = Instant::now();
        let fps_timer: f32 = Duration::ZERO.as_secs_f32();
        let fps_count: i32 = 0;
        let dtime: f32 = Duration::ZERO.as_secs_f32();
        let move_keys: MoveKeys = MoveKeys::new();

        // store stuff for later use
        self.state = Some(RenderState {
            window,
            surface,
            device,
            queue,
            surface_config,
            render_pipeline,
            crosshair_pipeline,
            crosshair_vertex_buffer,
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

                
                    resize(state, &new_size);
                    let (depth_view, depth_texture) = depth_view(state, &new_size);
                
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
                    // re-initialise the crosshair pipeline to update the aspect ratio correction
                    (state.crosshair_pipeline, state.crosshair_vertex_buffer) = crosshair_pass::crosshair_pipeline_init(&state.device, &state.surface_config);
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
                let up: Vec3 = Vec3::Y;
                let forward: Vec3 = state.camera.forward();

                // apply movement to camera
                if state.move_keys.w_press {
                    
                    apply_movement(&mut state.camera, forward, PLAYER_SPEED, state.dtime);
                }
                if state.move_keys.a_press {
                    
                    apply_movement(&mut state.camera, -right, PLAYER_SPEED, state.dtime);
                }
                if state.move_keys.s_press {
                    
                    apply_movement(&mut state.camera, -forward, PLAYER_SPEED, state.dtime);
                }
                if state.move_keys.d_press {
                    
                    apply_movement(&mut state.camera, right, PLAYER_SPEED, state.dtime);
                }
                if state.move_keys.space_press {
                    
                    apply_movement(&mut state.camera, up, PLAYER_SPEED, state.dtime);
                }
                if state.move_keys.lshift_press {
                    
                    apply_movement(&mut state.camera, -up, PLAYER_SPEED, state.dtime);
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
                //let mut encoder: CommandEncoder = state
                //    .device
                //    .create_command_encoder(&CommandEncoderDescriptor::default());

                state.queue.write_buffer(
                    &state.uniform_buffer,
                    0,
                    cast_slice(&[state.camera_uniform]),
                );

                // update the view projection matrix
                state
                    .camera_uniform
                    .update_view_proj(&state.camera, &state.surface_config);

                let player_chunk = (state.camera.pos / CHUNK_LEN as f32).floor().as_ivec3();

                if player_chunk != state.last_player_chunk {
                    state.last_player_chunk = player_chunk;

                    // figure out which chunks were added or removed
                    let remeshed: Vec<IVec3> = state.world.update(player_chunk);

                    // remove stale buffers for unloaded chunks and remeshed chunks
                    state.chunk_buffers.retain(|(pos, _, _, _)| {
                        !remeshed.contains(pos) &&
                        state.world.meshes.get(pos)
                            .map(|m| !m.indices.is_empty())
                            .unwrap_or(false)
                    });

                    // add buffers for newly loaded chunks
                    for pos in &remeshed {
                        if let Some(mesh) = state.world.meshes.get(pos) {
                            if !mesh.indices.is_empty() {
                                let vb = state.device.create_buffer_init(&BufferInitDescriptor {
                                    label: None,
                                    contents: cast_slice(&mesh.vertices),
                                    usage: BufferUsages::VERTEX,
                                });
                                let ib = state.device.create_buffer_init(&BufferInitDescriptor {
                                    label: None,
                                    contents: cast_slice(&mesh.indices),
                                    usage: BufferUsages::INDEX,
                                });
                                state.chunk_buffers.push((*pos, vb, ib, mesh.indices.len() as u32));
                            }
                        }
                    }
                }

                
                let mut encoder: CommandEncoder = state.device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
                {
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
                                        r: 0.25,
                                        g: 0.5,
                                        b: 1.0,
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
                
                    // all operations borrowing render_pass happen here
                    render_pass.set_pipeline(&state.render_pipeline);
                    render_pass.set_bind_group(0, &state.bind_group, &[]);
                    chunk_pass::frustum_cull(state, &mut render_pass);
                    crosshair_pass::render_crosshair(state, &mut render_pass);
                }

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
                
                state.camera.yaw += dx as f32 * PLAYER_SENSITIVITY;
                state.camera.pitch += -dy as f32 * PLAYER_SENSITIVITY;

                state.camera.pitch = state.camera.pitch.clamp(-1.5, 1.5);
            }

            _ => {}
        }
    }
}
