//! Prints every event of the left mouse button, and sleeps on the timing hint in between.

use std::io;
use std::time::{Duration, Instant};

use butt_head::{ButtHead, Config, ServiceTiming};
use crossterm::event::{
    DisableMouseCapture, EnableMouseCapture, Event, KeyCode, MouseButton, MouseEventKind, poll,
    read,
};
use crossterm::execute;
use crossterm::terminal::{disable_raw_mode, enable_raw_mode};

static CONFIG: Config = Config::new();

fn main() -> io::Result<()> {
    println!("Press the left mouse button here, or Q to quit");

    enable_raw_mode()?;
    execute!(io::stdout(), EnableMouseCapture)?;
    let result = run();
    execute!(io::stdout(), DisableMouseCapture)?;
    disable_raw_mode()?;
    result
}

fn run() -> io::Result<()> {
    let start = Instant::now();
    let mut button = ButtHead::new(&CONFIG);
    let mut pressed = false;

    loop {
        let result = button.update(pressed, start.elapsed().as_millis() as u64);
        if let Some(event) = result.event {
            print!("{event:?}\r\n");
        }

        // Sleep until the terminal has an event, or until the hint says that something else is due.
        let woken = match result.next_service {
            ServiceTiming::Immediate => false,
            ServiceTiming::Delay(ms) => poll(Duration::from_millis(ms.get().into()))?,
            ServiceTiming::Forever => true,
        };
        if woken {
            match read()? {
                Event::Key(key) if key.code == KeyCode::Char('q') => return Ok(()),
                Event::Mouse(mouse) => match mouse.kind {
                    MouseEventKind::Down(MouseButton::Left) => pressed = true,
                    MouseEventKind::Up(MouseButton::Left) => pressed = false,
                    _ => {}
                },
                _ => {}
            }
        }
    }
}
