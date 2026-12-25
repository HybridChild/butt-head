use std::io::{self, Write};
use std::time::{Duration, Instant};

use butt_head::{ButtHead, Config, ServiceTiming};
use crossterm::event::{
    self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind, MouseButton,
    MouseEventKind,
};
use crossterm::execute;
use crossterm::terminal;

// --- Config ---

static CONFIG: Config = Config {
    active_low: false,
    click_timeout_ms: 120,
    hold_delay_ms: 500,
    hold_interval_ms: 300,
    max_click_count: None,
};

// --- Main ---

fn run() -> io::Result<()> {
    let mut stdout = io::stdout();

    execute!(stdout, EnableMouseCapture)?;

    println!("butt-head native example\r");
    println!("─────────────────────────────────────────\r");
    println!("  Left mouse button  →  button input\r");
    println!("  Q or ESC           →  quit\r");
    println!("─────────────────────────────────────────\r\n\r");

    let start = Instant::now();
    let now = || start.elapsed().as_millis() as u64;

    let mut button = ButtHead::new(&CONFIG);
    let mut is_pressed = false;
    let mut result = button.update(false, now());

    loop {
        if let Some(ev) = result.event {
            println!("{ev:?}\r");
            stdout.flush()?;
        }

        let timeout = match result.next_service {
            ServiceTiming::Immediate => Some(Duration::ZERO),
            ServiceTiming::Delay(ms) => Some(Duration::from_millis(ms.into())),
            ServiceTiming::Idle => None,
        };

        let input = if let Some(d) = timeout {
            if event::poll(d)? {
                Some(event::read()?)
            } else {
                None
            }
        } else {
            Some(event::read()?)
        };

        match input {
            Some(Event::Key(key)) if key.kind == KeyEventKind::Press => match key.code {
                KeyCode::Esc | KeyCode::Char('q') => break,
                _ => {}
            },
            Some(Event::Mouse(mouse)) => match mouse.kind {
                MouseEventKind::Down(MouseButton::Left) => is_pressed = true,
                MouseEventKind::Up(MouseButton::Left) => is_pressed = false,
                _ => {}
            },
            _ => {}
        }

        result = button.update(is_pressed, now());
    }

    execute!(stdout, DisableMouseCapture)?;
    println!("\r\nBye!\r");

    Ok(())
}

fn main() -> io::Result<()> {
    terminal::enable_raw_mode()?;
    let result = run();
    terminal::disable_raw_mode().ok();
    result
}
