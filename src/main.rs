mod audio;
mod game;
mod input;
mod parsing;

use game::Fingers;
use parsing::*;
use winit::application::ApplicationHandler;
use winit::event::{ElementState, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::PhysicalKey;
use winit::window::{Window, WindowId};

use crate::audio::init_audio;
use crate::input::key_to_finger;

struct App {
    window: Option<Window>,
    fingers: Fingers,
}

impl App {
    fn new(piece: &Piece) -> Self {
        Self {
            window: None,
            fingers: Fingers::new(piece),
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        self.window = Some(
            event_loop
                .create_window(Window::default_attributes())
                .unwrap(),
        );
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => {
                println!("The close button was pressed, shutting down");
                event_loop.exit();
            }
            WindowEvent::RedrawRequested => {
                self.window.as_ref().unwrap().request_redraw();
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(key) = event.physical_key
                    && let Some(finger) = key_to_finger(key)
                {
                    let result = match event.state {
                        ElementState::Pressed => self.fingers.press(finger),
                        ElementState::Released => self.fingers.release(finger),
                    };
                    if let Some(piano_key) = result {
                        println!("Key: {piano_key} was {:?}", event.state);
                    }
                }
            }
            WindowEvent::Focused(false) => {
                for finger in 0..=9 {
                    if let Some(piano_key) = self.fingers.release(finger) {
                        println!("Focus lost, releasing: {:?}", piano_key);
                    }
                }
            }
            _ => (),
        }
    }
}

fn main() {
    let lines = include_str!("../pieces/ode_to_joy.txt");

    let result = parse_piece(lines);

    match result {
        Ok(piece) => {
            println!("Successfully parsed {} lines", piece.notes.len());

            let event_loop = EventLoop::new().unwrap();
            event_loop.set_control_flow(ControlFlow::Wait);

            let _stream = init_audio();
            let mut app = App::new(&piece);
            event_loop.run_app(&mut app).unwrap();
        }
        Err(errors) => {
            println!("Failed due to {} line(s) with errors", errors.len());
            for (i, e) in errors.iter().enumerate() {
                println!(
                    "Failed due to error {}/{} at line: {} with error: {}",
                    i + 1,
                    errors.len(),
                    e.line,
                    e.message
                );
            }
            std::process::exit(1);
        }
    };
}
