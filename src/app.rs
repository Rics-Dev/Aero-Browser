use tao::{
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::{Window, WindowBuilder},
};

use crate::ui::BrowserUI;

pub struct BrowserApp {
    event_loop: EventLoop<()>,
    window: Window,
    ui: BrowserUI,
}

impl BrowserApp {
    pub fn new() -> anyhow::Result<Self> {
        let event_loop = EventLoop::new();

        let window = WindowBuilder::new()
            .with_title("AeroWry Browser")
            .with_inner_size(tao::dpi::LogicalSize::new(1280, 800))
            .build(&event_loop)?;

        let ui = BrowserUI::new(&window)?;

        Ok(Self {
            event_loop,
            window,
            ui,
        })
    }

    pub fn run(self) -> anyhow::Result<()> {
        self.event_loop.run(move |event, _, control_flow| {
            *control_flow = ControlFlow::Wait;

            match event {
                Event::WindowEvent {
                    event: WindowEvent::CloseRequested,
                    ..
                } => *control_flow = ControlFlow::Exit,
                _ => {}
            }
        });
    }
}