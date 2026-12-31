use pixel_toggler_matrix::{Matrix, Style};

use std::io::{self, Write};
use std::time::{Duration, Instant};

use crossterm::{
    cursor::MoveTo,
    event::{self, Event, KeyCode, KeyEventKind},
    queue,
    terminal::{self, Clear, ClearType},
};

/// Keeps the terminal in raw mode until dropped, even if the program panics.
struct RawMode;

impl RawMode {
    fn enable() -> io::Result<Self> {
        terminal::enable_raw_mode()?;
        Ok(Self)
    }
}

impl Drop for RawMode {
    fn drop(&mut self) {
        // Nothing left to do if restoring the terminal fails.
        let _ = terminal::disable_raw_mode();
    }
}

fn main() -> io::Result<()> {
    let _raw_mode = RawMode::enable()?;
    run()
}

fn run() -> io::Result<()> {
    let mut stdout = io::stdout();
    let interval = Duration::from_millis(100);
    let mut next_frame = Instant::now();
    let mut x = 0;

    loop {
        let timeout = next_frame.saturating_duration_since(Instant::now());

        if event::poll(timeout)?
            && let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
            && key.code == KeyCode::Char('q')
        {
            break;
        }

        if Instant::now() >= next_frame {
            let mut canvas = Matrix::<24, 8, bool>::default();

            canvas.render(false, |renderer| {
                renderer.hline((x, 2), 1, true);
                renderer.line((1, 6), (22, 6), true);
                x = (x + 1) % 24;
            });

            queue!(stdout, MoveTo(0, 0), Clear(ClearType::FromCursorDown))?;
            write!(stdout, "{}", canvas.display(Style::PRETTY))?;
            stdout.flush()?;

            next_frame = Instant::now() + interval;
        }
    }

    Ok(())
}
