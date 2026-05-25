mod engine;

use winit::event_loop::EventLoop;

use crate::engine::App;

fn main() {

    let event_loop: EventLoop<()> = EventLoop::new().unwrap();
    let mut app = App::default();

    event_loop.run_app(&mut app).unwrap();
}
