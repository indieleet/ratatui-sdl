/// A ratatui-sdl example that demonstrates a basic hello world application.
///
/// Orginal example from https://github.com/ratatui/ratatui/tree/main/examples/apps/hello-world
use color_eyre::Result;
use ratatui::widgets::Paragraph;
use ratatui::{Frame, Terminal};

use ratatui_sdl::SdlBackend;
use sdl2::event::Event;

/// This is a bare minimum example. There are many approaches to running an application loop, so
/// this is not meant to be prescriptive. It is only meant to demonstrate the basic setup and
/// teardown of a terminal application.
///
/// This example does not handle events or update the application state. It just draws a greeting
/// and exits when the user presses 'q'.
fn main() -> Result<()> {
    color_eyre::install()?; // augment errors / panics with easy to read messages
    let mut terminal = Terminal::new(SdlBackend::default())?;
    terminal.clear()?;
    run(&mut terminal)
}

/// Run the application loop. This is where you would handle events and update the application
/// state. This example exits when the user presses 'q'. Other styles of application loops are
/// possible, for example, you could have multiple application states and switch between them based
/// on events, or you could have a single application state and update it based on events.
fn run(terminal: &mut Terminal<SdlBackend>) -> Result<()> {
    loop {
        terminal.draw(render)?;
        if should_quit(terminal) { break; }
    }
    Ok(())
}

/// Render the application. This is where you would draw the application UI. This example draws a
/// greeting.
fn render(frame: &mut Frame) {
    let greeting = Paragraph::new("Hello World! (press 'q' to quit)");
    frame.render_widget(greeting, frame.area());
}

/// Check if the user has pressed 'q'. This is where you would handle events. This example just
/// checks if the user has pressed 'q' and returns true if they have. It does not handle any other
/// events. It is necessary to use std::thread::sleep function to enable the output of the sdl 
/// image.
fn should_quit(terminal: &mut Terminal<SdlBackend>) -> bool {
    let sdl_context = &mut terminal.backend_mut().ctx;
    for event in sdl_context.event_pump().unwrap().poll_iter() {
        match event {
            Event::Quit { .. }
            | Event::KeyDown {
                keycode: Some(sdl2::keyboard::Keycode::Q),
                ..
            } => {
                return true;
            }
            _ => {}
        }
    }
    ::std::thread::sleep(core::time::Duration::new(0, 1_000_000_000u32 / 30));
    false
}
