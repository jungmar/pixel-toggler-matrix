use pixel_toggler_matrix::string_matrix::prelude::*;

use std::io::{self, Write};
use std::time::{Duration, Instant};

use crossterm::{
    cursor::MoveTo,
    event::{self, Event, KeyCode, KeyEventKind},
    queue,
    terminal::{self, Clear, ClearType},
};

fn main() -> io::Result<()> {
    terminal::enable_raw_mode()?;

    let result = run();
    terminal::disable_raw_mode()?;
    result
}

fn run() -> io::Result<()> {
    let mut stdout = io::stdout();
    let interval = Duration::from_millis(100);
    let mut next_frame = Instant::now();
    let mut x = 0;

    loop {
        let timeout = next_frame.saturating_duration_since(Instant::now());

        if event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press && key.code == KeyCode::Char('q') {
                    break;
                }
            }
        }

        if Instant::now() >= next_frame {
            let mut canvas = StringMatrix::<24, 8, 4, bool>::new();

            canvas.render(false, |renderer| {
                renderer.hline(x, x, 2, true);
                renderer.line(1, 6, 22, 6, true);
                x = (x + 1) % 24;
            });

            queue!(stdout, MoveTo(0, 0), Clear(ClearType::FromCursorDown))?;
            write!(stdout, "{}", canvas.build_string(&PRETTY_CONFIG))?;
            stdout.flush()?;

            next_frame = Instant::now() + interval;
        }
    }

    Ok(())
}
