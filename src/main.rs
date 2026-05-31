mod camera;
mod input;
mod pipeline;
mod renderer;
mod chunk;
mod world;
mod frustum;

use winit::event_loop::EventLoop;

use crate::renderer::App;

fn main() {
    // initialise the main event loop
    let event_loop: EventLoop<()> = EventLoop::new().unwrap();
    // create empty App state
    let mut app: App = App::default();

    // start the event loop and runs until CloseRequested
    event_loop.run_app(&mut app).unwrap();
}
