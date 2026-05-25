use std::sync::Arc;
use wgpu::Surface;
use wgpu::Instance;
use winit::window::WindowId;
use winit::window::Window;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;
use winit::window::WindowAttributes;


pub struct App {
    
    // Option<> is used because they dont exist until the resumed() emthod is called
    // Arc<> is used so that it can be shared with the surface
    pub window: Option<Arc<Window>>,
    pub surface: Option<Surface<'static>>,
    pub instance: Option<Instance>,
}


impl Default for App {

    // allows creation of empty App using App::default()
    fn default() -> Self {
        Self {
            window: None,
            surface: None, 
            instance: None,
        }
    }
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
        let window: Arc<Window> = Arc::new(event_loop.create_window(window_attributes).unwrap());
        
        // store a clone of the Arc in the App state
        self.window = Some(window.clone());
        
        // initialise a wgpu instance with default options
        let instance: Instance = Instance::default();
        // initialise a wgpu surface with the instance to allow rendering to the window
        let surface: Surface<'_> = instance.create_surface(window).unwrap();
        
        // store instance and surface in App state for later use
        self.instance = Some(instance);
        self.surface = Some(surface);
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