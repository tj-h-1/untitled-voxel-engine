use std::sync::Arc;

use wgpu::Surface;
use wgpu::Instance;
use wgpu::Adapter;
use wgpu::Device;
use wgpu::Queue;
use wgpu::DeviceDescriptor;
use wgpu::RequestAdapterOptionsBase;
use wgpu::SurfaceConfiguration;
use wgpu::SurfaceCapabilities;
use wgpu::SurfaceTexture;
use wgpu::TextureFormat;
use wgpu::TextureUsages;
use wgpu::TextureView;
use wgpu::TextureViewDescriptor;
use wgpu::PresentMode::Fifo;
use wgpu::CompositeAlphaMode::Auto;
use wgpu::RequestAdapterOptions;
use wgpu::CommandEncoder;
use wgpu::CommandEncoderDescriptor;
use wgpu::RenderPass;
use wgpu::RenderPassDescriptor;
use wgpu::RenderPassColorAttachment;
use wgpu::CommandBuffer;
use wgpu::StoreOp;
use wgpu::RenderPipeline;
use wgpu::ShaderModuleDescriptor;
use wgpu::ShaderSource;
use wgpu::ShaderModule;
use wgpu::PipelineLayout;
use wgpu::PipelineLayoutDescriptor;
use wgpu::VertexState;
use wgpu::PipelineCompilationOptions;
use wgpu::RenderPipelineDescriptor;
use wgpu::FragmentState;
use wgpu::ColorTargetState;
use wgpu::BlendState;
use wgpu::ColorWrites;
use wgpu::PrimitiveState;
use wgpu::PrimitiveTopology;
use wgpu::Face;
use wgpu::FrontFace;
use wgpu::PolygonMode;
use wgpu::MultisampleState;

use winit::window::WindowId;
use winit::window::Window;
use winit::event::WindowEvent;
use winit::application::ApplicationHandler;
use winit::event_loop::ActiveEventLoop;
use winit::window::WindowAttributes;

use pollster::FutureExt;

#[derive(Default)]

pub struct App {
    
    // Option<> is used because they dont exist until the resumed() emthod is called
    // Arc<> is used so that it can be shared with the surface
    pub window: Option<Arc<Window>>,
    pub surface: Option<Surface<'static>>,
    pub instance: Option<Instance>,
    pub adapter: Option<Adapter>,
    pub device: Option<Device>,
    pub queue: Option<Queue>,
    pub surface_config: Option<SurfaceConfiguration>,
    pub surface_caps: Option<SurfaceCapabilities>,
    pub render_pipeline: Option<RenderPipeline>,
}


impl ApplicationHandler for App {

    // called when window creation is needed
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        
        // check if window already exists and return early if it does
        if self.window.is_some() {
            return;
        }

        // set default window attributes
        let window_attributes: WindowAttributes = WindowAttributes::default();

        // actually make the window using the set attributes 
        // and wrap it in an Arc to allow shared ownership
        let window: Arc<Window> = Arc::new(event_loop.create_window(window_attributes).expect("Failed to create window"));
        
        // used later in surface_config
        let window_size: winit::dpi::PhysicalSize<u32> = window.inner_size();

        // store a clone of the Arc in the App state
        self.window = Some(window.clone());
        
        // initialise a wgpu instance with default options
        let instance: Instance = Instance::default();
        // initialise a wgpu surface with the instance to allow rendering to the window
        let surface: Surface<'_> = instance.create_surface(window).unwrap();

        
        // initialise adapter options for the adapter
        let adapter_options: RequestAdapterOptionsBase<&Surface<'_>> = RequestAdapterOptions::default();
        // initialise adapter
        let adapter: Adapter = instance.request_adapter(&adapter_options).block_on().expect("Failed to find a suitable GPU adapter");

        // grab surface capabilities for later use in surface_config
        let surface_caps: SurfaceCapabilities = surface.get_capabilities(&adapter);

        // initialise device descriptor for device
        let device_descriptor: DeviceDescriptor = DeviceDescriptor::default();
        // initialise wgpu device to connect wgpu to users GPU
        let (device , queue) = adapter.request_device(&device_descriptor).block_on().expect("Failed to find a suitable GPU device");

        // initialise surface configuration
        let surface_config: wgpu::wgt::SurfaceConfiguration<Vec<wgpu::TextureFormat>> = SurfaceConfiguration {
            usage: TextureUsages::RENDER_ATTACHMENT,
            format: surface_caps.formats[0],
            width: window_size.width,
            height: window_size.height,
            present_mode: Fifo,
            desired_maximum_frame_latency: 2,
            alpha_mode: Auto,
            view_formats: (&[TextureFormat::Bgra8UnormSrgb]).to_vec(),
        }; 

        // apply the set surface configuration
        surface.configure(&device, &surface_config);

        // define a shader module adn attach shader file
        let shader: ShaderModule = device.create_shader_module(ShaderModuleDescriptor { 
            label: Some("Shader"), 
            source: ShaderSource::Wgsl(include_str!("shader.wgsl").into()), 
        });

        // initialise shader pipeline layout
        let render_pipeline_layout: PipelineLayout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("Render Pipeline Layout"),
            bind_group_layouts: &[],
            immediate_size: 0,
        });

        // define the render pipeline
        let render_pipeline: RenderPipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("Render Pipeline"),
            layout: Some(&render_pipeline_layout),
            vertex: VertexState { 
                module: &shader, 
                entry_point: Some("vs_main"), 
                compilation_options: PipelineCompilationOptions::default(), 
                buffers: &[],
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

        // store stuff for later use
        self.instance = Some(instance);
        self.surface = Some(surface);
        self.adapter = Some(adapter);
        self.device = Some(device);
        self.queue = Some(queue);
        self.surface_caps = Some(surface_caps);
        self.surface_config = Some(surface_config);
        self.render_pipeline = Some(render_pipeline);
    }

    
    // called upon any window specific event
    // e.g. CloseRequested happens when the close or 'X' button is pressed in the window
    fn window_event(&mut self, event_loop: &ActiveEventLoop, _window_id: WindowId, event: WindowEvent) {

        match event {
            WindowEvent::CloseRequested => {
                // event is handled
                println!("Event: CloseRequested; Closing Engine.");
                event_loop.exit();
            }
            WindowEvent::Resized(new_size) => {
                //event is handled
                if new_size.width > 0 && new_size.height > 0 {

                    self.surface_config = Some(SurfaceConfiguration {
                        usage: TextureUsages::RENDER_ATTACHMENT,
                        format: self.surface_caps.as_ref().expect("Cannot find Surface Capabilities").formats[0],
                        width: new_size.width,
                        height: new_size.height,
                        present_mode: Fifo,
                        desired_maximum_frame_latency: 2,
                        alpha_mode: Auto,
                        view_formats: (&[TextureFormat::Bgra8UnormSrgb]).to_vec(),
                    }); 

                    self.surface.as_ref().expect("Cannot find surface").configure(
                        &self.device.as_ref().expect("Cannot find device"), 
                        &self.surface_config.as_ref().expect("Cannot find surface_config")
                    );
                }
            }
            WindowEvent::RedrawRequested => {
                // event is handled
                // initialise the frame that is being built
                let frame: SurfaceTexture = match self.surface.as_ref().expect("Could not find surface")
                    .get_current_texture() {
                        Ok(frame) => frame,
                        Err(_) => {
                            return
                        }
                };

                // initialise the view to the frame
                let view: TextureView = frame.texture.create_view(&TextureViewDescriptor::default());
                // initialise a command encoder to encode gpu commands
                let mut encoder: CommandEncoder = self.device.as_ref().expect("Cannot find device")
                    .create_command_encoder(&CommandEncoderDescriptor::default());
                
                // initialise the render pass so a color can be rendered to the screen every frame
                let mut render_pass: RenderPass<'_> = encoder.begin_render_pass(&RenderPassDescriptor{

                    label: Some("Render Pass"),
                    color_attachments: &[Some(RenderPassColorAttachment {
                        view: &view,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color { 
                                    r: 0.3, 
                                    g: 0.1, 
                                    b: 0.3, 
                                    a: 1.0 
                                }),
                                store: StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                });

                // set the pipeline to the one thats defined
                render_pass.set_pipeline(&self.render_pipeline.as_ref().expect("Cannot find render_pipeline"));
                // call a draw to draw the vertices in the vertex buffer
                render_pass.draw(0..3, 0..1);

                // drop the borrow of render_pass
                drop(render_pass);
                // create the command buffer to send to the gpu
                let command_buffer: CommandBuffer = encoder.finish();
                // submit the buffer && present the built frame
                self.queue.as_ref().expect("Cannot find queue").submit(std::iter::once(command_buffer));
                frame.present();
                self.window.as_ref().expect("Cannot find window").request_redraw();
            }
            // ignore anything else
            _ => {}
        }
    }
}