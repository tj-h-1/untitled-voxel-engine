use std::sync::Arc;

use wgpu::Surface;
use wgpu::Instance;
use wgpu::Adapter;
use wgpu::Device;
use wgpu::Queue;
use wgpu::DeviceDescriptor;
use wgpu::RequestAdapterOptionsBase;
use wgpu::SurfaceConfiguration;
use wgpu::TextureFormat::Bgra8UnormSrgb;
use wgpu::TextureUsages;
use wgpu::PresentMode::Fifo;
use wgpu::CompositeAlphaMode::Auto;

use winit::dpi::LogicalSize;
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
        let window_size = window.inner_size();

        // store a clone of the Arc in the App state
        self.window = Some(window.clone());
        
        // initialise a wgpu instance with default options
        let instance: Instance = Instance::default();
        // initialise a wgpu surface with the instance to allow rendering to the window
        let surface: Surface<'_> = instance.create_surface(window).unwrap();
        
        // initialise adapter options for the adapter
        let adapter_options: RequestAdapterOptionsBase<&Surface<'_>> = wgpu::RequestAdapterOptions::default();
        // initialise adapter
        let adapter: wgpu::Adapter = instance.request_adapter(&adapter_options).block_on().expect("Failed to find a suitable GPU adapter");

        // initialise device descriptor for device
        let device_descriptor: DeviceDescriptor = DeviceDescriptor::default();
        // initialise wgpu device to connect wgpu to users GPU
        let (device , queue) = adapter.request_device(&device_descriptor).block_on().expect("Failed to find a suitable GPU device");


        let surface_config: wgpu::wgt::SurfaceConfiguration<Vec<wgpu::TextureFormat>> = SurfaceConfiguration {
            usage: TextureUsages::RENDER_ATTACHMENT,
            format: Bgra8UnormSrgb,
            width: window_size.width,
            height: window_size.height,
            present_mode: Fifo,
            desired_maximum_frame_latency: 2,
            alpha_mode: Auto,
            view_formats: (&[Bgra8UnormSrgb]).to_vec(),
        }; 

        surface.configure(&device, &surface_config);

        // store stuff for later use
        self.instance = Some(instance);
        self.surface = Some(surface);
        self.adapter = Some(adapter);
        self.device = Some(device);
        self.queue = Some(queue);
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
            // ignore anything else
            _ => {}
        }
    }
}