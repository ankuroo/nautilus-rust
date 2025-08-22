use std::time::Instant;
use winit::{
    application::ApplicationHandler,
    dpi::{self, PhysicalSize},
    event::WindowEvent,
    event_loop::{EventLoop, ActiveEventLoop},
    window::{Window,WindowAttributes}
};


pub struct Engine {
    pub title: String,
    pub resolution: (u32, u32),
    pub window: Option<Window>,
    pub dt: f32,
    last_update: Instant,
}

impl ApplicationHandler for Engine {
    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        self.window = Some(event_loop.create_window(Window::default_attributes().with_title(&self.title).with_inner_size(dpi::Size::Physical(PhysicalSize { width: (self.resolution.0), height: (self.resolution.1) }))).unwrap())
    }

    fn window_event(
            &mut self,
            event_loop: &winit::event_loop::ActiveEventLoop,
            window_id: winit::window::WindowId,
            event: winit::event::WindowEvent,
        ) {
            match event {
                WindowEvent::CloseRequested => event_loop.exit(),
                WindowEvent::RedrawRequested => {
                    self.update();
                    self.render();
                }
                _ => {}
            }
        
    }
}

impl Engine {

    pub fn new(title: &str, resolution: (u32, u32)) -> Self {
        Self {
            title: title.to_string(),
            resolution,
            window: None,
            dt: 0.0,
            last_update: Instant::now(),
        }
    }

    pub fn run(mut self) {
        let event_loop = EventLoop::new().unwrap();
        event_loop.run_app(&mut self);
    }

    fn update(&mut self) {
        let now = Instant::now();
        self.dt = (now - self.last_update).as_secs_f32();
        self.last_update = now;
        let dt = self.dt;
    }

    fn render(&self) {
        // TODO: render game objects here
    }
}
