mod engine;

use winit::event_loop::EventLoop;

use crate::engine::App;

fn main() -> Result<(), Box<dyn std::error::Error>> {

    let event_loop: EventLoop<()> = EventLoop::new()?;

    // create state 
    let mut app: App = App::default();

    event_loop.run_app(&mut app)?;

    Ok(())
}
