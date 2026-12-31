//! Text output of a [`Matrix`], e.g. for terminals.

use core::fmt;

use crate::matrix::Matrix;

/// Strings printed for lit and unlit pixels.
#[derive(Copy, Clone)]
pub struct Style<'a> {
    pub on: &'a str,
    pub off: &'a str,
}

impl Style<'static> {
    pub const SIMPLE: Self = Self {
        on: "● ",
        off: "◯ ",
    };

    /// Colored with ANSI escape codes.
    pub const PRETTY: Self = Self {
        on: "\u{1b}[31m● ",
        off: "\u{1b}[90m◯ ",
    };
}

/// Displays a [`Matrix`] row by row, ending each row with `\r\n`.
///
/// Pixels different from `Color::default()` are considered lit.
pub struct Text<'a, const WIDTH: usize, const HEIGHT: usize, Color> {
    matrix: &'a Matrix<WIDTH, HEIGHT, Color>,
    style: Style<'a>,
}

impl<const WIDTH: usize, const HEIGHT: usize, Color: Copy + Default + PartialEq>
    Matrix<WIDTH, HEIGHT, Color>
{
    pub fn display<'a>(&'a self, style: Style<'a>) -> Text<'a, WIDTH, HEIGHT, Color> {
        Text {
            matrix: self,
            style,
        }
    }
}

impl<const WIDTH: usize, const HEIGHT: usize, Color: Copy + Default + PartialEq> fmt::Display
    for Text<'_, WIDTH, HEIGHT, Color>
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in self.matrix.pixels() {
            for &pixel in row {
                let lit = pixel != Color::default();
                f.write_str(if lit { self.style.on } else { self.style.off })?;
            }
            f.write_str("\r\n")?;
        }
        Ok(())
    }
}
