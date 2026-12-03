use std::time::{Duration, Instant};

use bytemuck::cast_slice;

use wgpu::{
    Buffer, BufferUsages, CommandBuffer, CommandEncoder,
    Operations, RenderPass, RenderPassColorAttachment,
    RenderPassDepthStencilAttachment, RenderPassDescriptor, 
    StoreOp,SurfaceTexture, TextureView, TextureViewDescriptor,
    util::{BufferInitDescriptor, DeviceExt},
};

use winit::{
    application::ApplicationHandler,
    event::{DeviceEvent, ElementState, MouseButton, WindowEvent},
    event_loop::ActiveEventLoop,
    keyboard::{KeyCode, PhysicalKey},
    window::{CursorGrabMode, WindowId},
};

use glam::{IVec3, Vec3};

use crate::{input::input::MoveKeys, renderer::crosshair_pass};
use crate::player::{PLAYER_EYE_HEIGHT, PLAYER_SENSITIVITY, Player};
use crate::renderer::chunk_pass;
use crate::renderer::context::{gpu_init, render_pipeline_init, window_init};
use crate::renderer::pipeline::{create_pipeline, create_wireframe_pipeline};
use crate::world::chunk::{CHUNK_LEN, terrain_height_at};
use crate::world::chunk_streamer::ChunkStreamer;
use crate::world::world::World;
use crate::world::block::{BLOCK_AIR, BLOCK_DIRT, BLOCK_GRASS, BLOCK_STONE, Voxel};
use crate::world::raycast::raycast;
use crate::renderer::vertex::Vertex;
use crate::renderer::renderer::App;
use crate::renderer::renderer::RenderState;
use crate::camera::camera::Camera;
use crate::renderer::depth::{depth_view, resize};

const BLOCK_REACH: f32 = 6.0;
const WORLD_SAVE_PATH: &str = "world.uve";
const TARGET_OUTLINE_INDICES: [u32; 24] = [
    0, 1, 1, 2, 2, 3, 3, 0,
    4, 5, 5, 6, 6, 7, 7, 4,
    0, 4, 1, 5, 2, 6, 3, 7,
];

impl ApplicationHandler for App {
    // called when window creation is needed
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        
        let (window, window_size) = window_init(&mut self.state, &event_loop);
        let (device, surface_config, surface, queue) = gpu_init(&window, &window_size);

        // world initialisation
        let world = match World::load(WORLD_SAVE_PATH) {
            Ok(Some(world)) => {
                println!("Loaded world from {WORLD_SAVE_PATH} (seed: {})", world.seed);
                world
            }
            Ok(None) => {
                let mut world = World::new();
                world.generate_seed();
                world
            }
            Err(error) => {
                eprintln!("Failed to load {WORLD_SAVE_PATH}: {error}");
                event_loop.exit();
                return;
            }
        };

        let (depth_texture, depth_view, bind_group, uniform_buffer, camera_uniform, bind_group_layout) = render_pipeline_init(&device, &window_size);
        let render_pipeline = create_pipeline(&device, &surface_config, &bind_group_layout);
        let wireframe_pipeline =
            create_wireframe_pipeline(&device, &surface_config, &bind_group_layout);
        let target_outline_vertex_buffer = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("Target block outline vertices"),
            contents: cast_slice(&block_outline_vertices(IVec3::ZERO)),
            usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
        });
        let target_outline_index_buffer = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("Target block outline indices"),
            contents: cast_slice(&TARGET_OUTLINE_INDICES),
            usage: BufferUsages::INDEX,
        });
        let (crosshair_pipeline, crosshair_vertex_buffer) = crosshair_pass::crosshair_pipeline_init(&device, &surface_config);

        // initialise a camera
        let spawn_z = 3;
        let camera: Camera = Camera {
            pos: Vec3 {
                x: 0.0,
                y: terrain_height_at(0, spawn_z, world.seed) as f32 + 0.5 + PLAYER_EYE_HEIGHT,
                z: spawn_z as f32,
            },
            pitch: 0.0,
            yaw: 0.0,
        };
        let player = Player::new(camera.pos);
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
            wireframe_pipeline,
            wireframe_enabled: false,
            wireframe_key_down: false,
            targeted_block: None,
            target_outline_vertex_buffer,
            target_outline_index_buffer,
            crosshair_pipeline,
            crosshair_vertex_buffer,
            chunk_buffers: Vec::new(),
            camera,
            player,
            selected_block: BLOCK_GRASS,
            flight_mode: false,
            flight_key_down: false,
            camera_uniform,
            uniform_buffer,
            bind_group,
            depth_texture,
            depth_view,

            world,
            chunk_streamer: ChunkStreamer::new(),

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
                save_world(state);
                // flush all pending gpu work before exiting
                state.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
                event_loop.exit();
            }
        
            WindowEvent::Resized(new_size) => {
                if new_size.width == 0 || new_size.height == 0 {
                    return;
                }

                resize(state, &new_size);
                let (depth_view, depth_texture) = depth_view(state, &new_size);
                
                state
                    .surface
                    .configure(&state.device, &state.surface_config);
                state.depth_texture = depth_texture;
                state.depth_view = depth_view;
                (state.crosshair_pipeline, state.crosshair_vertex_buffer) =
                    crosshair_pass::crosshair_pipeline_init(&state.device, &state.surface_config);
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => edit_target_block(state, false),
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Right,
                ..
            } => edit_target_block(state, true),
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
                    PhysicalKey::Code(KeyCode::Digit1) if pressed => {
                        select_block(state, BLOCK_GRASS);
                    }
                    PhysicalKey::Code(KeyCode::Digit2) if pressed => {
                        select_block(state, BLOCK_DIRT);
                    }
                    PhysicalKey::Code(KeyCode::Digit3) if pressed => {
                        select_block(state, BLOCK_STONE);
                    }
                    PhysicalKey::Code(KeyCode::KeyF) => {
                        if pressed && !state.flight_key_down {
                            state.flight_mode = !state.flight_mode;
                            let status = if state.flight_mode { "ON" } else { "OFF" };
                            println!("Flight mode: {status}");
                        }
                        state.flight_key_down = pressed;
                    }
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
                    PhysicalKey::Code(KeyCode::F3) => {
                        if pressed && !state.wireframe_key_down {
                            set_wireframe_enabled(state, !state.wireframe_enabled);
                            let status = if state.wireframe_enabled { "ON" } else { "OFF" };
                            println!("Greedy mesh wireframe: {status}");
                        }
                        state.wireframe_key_down = pressed;
                    }
                    PhysicalKey::Code(KeyCode::Escape) => {
                        save_world(state);
                        event_loop.exit();
                    }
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
                    let average_frame_time_ms = state.fps_timer * 1000.0 / state.fps_count as f32;
                    let (generated_chunks, meshed_chunks) =
                        state.chunk_streamer.take_completed_counts();
                    let wireframe_status = if state.wireframe_enabled { "ON" } else { "OFF" };
                    let flight_status = if state.flight_mode { "ON" } else { "OFF" };
                    let selected_block = block_name(state.selected_block);
                    state.window.set_title(&format!(
                        "Untitled Voxel Engine - FPS: {average_fps:.2} | Frame: {average_frame_time_ms:.2} ms | Chunks: {} | Generated: {} | Meshed: {} | Block: {selected_block} | Wireframe: {wireframe_status} | Flight: {flight_status}",
                        state.world.chunks.len(),
                        generated_chunks,
                        meshed_chunks
                    ));

                    // reset accumulators
                    state.fps_timer = Duration::ZERO.as_secs_f32();
                    state.fps_count = 0;
                }

                state.player.update(
                    &state.world,
                    &state.camera,
                    &state.move_keys,
                    state.dtime,
                    state.flight_mode,
                );
                state.camera.pos = state.player.camera_position();
                let targeted_block = raycast(
                    &state.world,
                    state.camera.pos,
                    state.camera.forward(),
                    BLOCK_REACH,
                )
                .map(|hit| hit.block);
                if targeted_block != state.targeted_block {
                    state.targeted_block = targeted_block;
                    if let Some(position) = targeted_block {
                        state.queue.write_buffer(
                            &state.target_outline_vertex_buffer,
                            0,
                            cast_slice(&block_outline_vertices(position)),
                        );
                    }
                }

                // initialise the frame that is being built
                let frame: SurfaceTexture = match state.surface.get_current_texture() {
                    Ok(frame) => frame,
                    Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                        state
                            .surface
                            .configure(&state.device, &state.surface_config);
                        state.window.request_redraw();
                        return;
                    }
                    Err(wgpu::SurfaceError::Timeout) => {
                        eprintln!("Timed out acquiring the next surface frame");
                        state.window.request_redraw();
                        return;
                    }
                    Err(wgpu::SurfaceError::OutOfMemory) => {
                        eprintln!("Out of memory while acquiring the next surface frame");
                        event_loop.exit();
                        return;
                    }
                    Err(wgpu::SurfaceError::Other) => {
                        eprintln!("Failed to acquire the next surface frame");
                        state.window.request_redraw();
                        return;
                    }
                };

                // initialise the view to the frame
                let view: TextureView =
                    frame.texture.create_view(&TextureViewDescriptor::default());

                // update the view projection matrix
                state
                    .camera_uniform
                    .update_view_proj(&state.camera, &state.surface_config);
                state.queue.write_buffer(
                    &state.uniform_buffer,
                    0,
                    cast_slice(&[state.camera_uniform]),
                );

                let player_chunk = (state.camera.pos / CHUNK_LEN as f32).floor().as_ivec3();

                let changed_chunks = state.chunk_streamer.update(&mut state.world, player_chunk);
                state.chunk_buffers.retain(|(pos, _, _, _, _, _)| {
                    !changed_chunks.contains(pos)
                        && state.world.meshes.get(pos).is_some_and(|mesh| !mesh.indices.is_empty())
                });

                for pos in changed_chunks {
                    if let Some(mesh) = state.world.meshes.get(&pos) {
                        if !mesh.indices.is_empty() {
                            let vertex_buffer = state.device.create_buffer_init(&BufferInitDescriptor {
                                label: None,
                                contents: cast_slice(&mesh.vertices),
                                usage: BufferUsages::VERTEX,
                            });
                            let index_buffer = state.device.create_buffer_init(&BufferInitDescriptor {
                                label: None,
                                contents: cast_slice(&mesh.indices),
                                usage: BufferUsages::INDEX,
                            });
                            let (wireframe_index_buffer, wireframe_index_count) =
                                if state.wireframe_enabled {
                                    let wireframe_indices = mesh.wireframe_indices();
                                    let count = wireframe_indices.len() as u32;
                                    (
                                        create_wireframe_index_buffer(
                                            &state.device,
                                            &wireframe_indices,
                                        ),
                                        count,
                                    )
                                } else {
                                    (None, 0)
                                };
                            state.chunk_buffers.push((
                                pos,
                                vertex_buffer,
                                index_buffer,
                                wireframe_index_buffer,
                                mesh.indices.len() as u32,
                                wireframe_index_count,
                            ));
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
                    chunk_pass::draw_target_outline(state, &mut render_pass);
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

fn edit_target_block(state: &mut RenderState, place_block: bool) {
    let Some(hit) = raycast(
        &state.world,
        state.camera.pos,
        state.camera.forward(),
        BLOCK_REACH,
    ) else {
        return;
    };

    let (position, block) = if place_block {
        let Some(position) = hit.previous_empty else {
            return;
        };
        if state.player.intersects_voxel(position) {
            return;
        }

        (position, state.selected_block)
    } else {
        (hit.block, BLOCK_AIR)
    };

    if state.world.set_voxel(position, block) {
        state.chunk_streamer.voxel_edited(&state.world, position);
    }
}

fn save_world(state: &RenderState) {
    match state.world.save(WORLD_SAVE_PATH) {
        Ok(()) => println!("Saved world to {WORLD_SAVE_PATH}"),
        Err(error) => eprintln!("Failed to save {WORLD_SAVE_PATH}: {error}"),
    }
}

fn select_block(state: &mut RenderState, block: Voxel) {
    if state.selected_block != block {
        state.selected_block = block;
        println!("Selected block: {}", block_name(block));
    }
}

fn block_name(block: Voxel) -> &'static str {
    match block {
        BLOCK_GRASS => "Grass",
        BLOCK_DIRT => "Dirt",
        BLOCK_STONE => "Stone",
        _ => "Unknown",
    }
}

fn set_wireframe_enabled(state: &mut RenderState, enabled: bool) {
    state.wireframe_enabled = enabled;
    let world = &state.world;
    let device = &state.device;

    for (pos, _, _, wireframe_buffer, _, wireframe_index_count) in &mut state.chunk_buffers {
        if enabled {
            let Some(mesh) = world.meshes.get(pos) else {
                *wireframe_buffer = None;
                *wireframe_index_count = 0;
                continue;
            };
            let indices = mesh.wireframe_indices();
            *wireframe_index_count = indices.len() as u32;
            *wireframe_buffer = create_wireframe_index_buffer(device, &indices);
        } else {
            *wireframe_buffer = None;
            *wireframe_index_count = 0;
        }
    }
}

fn create_wireframe_index_buffer(device: &wgpu::Device, indices: &[u32]) -> Option<Buffer> {
    if indices.is_empty() {
        return None;
    }

    Some(device.create_buffer_init(&BufferInitDescriptor {
        label: None,
        contents: cast_slice(indices),
        usage: BufferUsages::INDEX,
    }))
}

fn block_outline_vertices(position: IVec3) -> [Vertex; 8] {
    let center = position.as_vec3();
    let corners = [
        Vec3::new(-0.505, -0.505, -0.505),
        Vec3::new(0.505, -0.505, -0.505),
        Vec3::new(0.505, 0.505, -0.505),
        Vec3::new(-0.505, 0.505, -0.505),
        Vec3::new(-0.505, -0.505, 0.505),
        Vec3::new(0.505, -0.505, 0.505),
        Vec3::new(0.505, 0.505, 0.505),
        Vec3::new(-0.505, 0.505, 0.505),
    ];

    corners.map(|corner| Vertex {
        pos: (center + corner).to_array(),
        color: [1.0, 1.0, 0.0],
        normal: [0.0, 1.0, 0.0],
        ao: [1.0; 4],
        uv: [0.0; 2],
    })
}
