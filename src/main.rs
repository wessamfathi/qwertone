mod game;
mod input;
mod parsing;

use game::Fingers;
use parsing::*;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowId};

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

            // Poll for continuous updates (ideal for games)
            event_loop.set_control_flow(ControlFlow::Wait);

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
