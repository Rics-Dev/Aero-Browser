use tao::{
    event::{ElementState, Event, KeyEvent, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    keyboard::{Key, ModifiersState},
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
        let event_loop = self.event_loop;
        let _window = self.window; // Keep window alive
        let ui = self.ui;

        let mut modifiers = ModifiersState::default();

        event_loop.run(move |event, _, control_flow| {
            *control_flow = ControlFlow::Wait;

            match event {
                Event::WindowEvent { event, .. } => match event {
                    WindowEvent::CloseRequested => *control_flow = ControlFlow::Exit,
                    WindowEvent::ModifiersChanged(state) => {
                        modifiers = state;
                    }
                    WindowEvent::KeyboardInput {
                        event:
                            KeyEvent {
                                state: ElementState::Pressed,
                                logical_key,
                                ..
                            },
                        ..
                    } => {
                        if modifiers.control_key() {
                            if let Key::Character("l") = logical_key {
                                ui.focus_url_bar();
                            }
                        }
                    }
                    _ => {}
                },
                _ => {}
            }
        });
    }
}
