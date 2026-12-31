#![no_std]

mod geometry;
pub mod matrix;
mod text;

pub use geometry::{Point, Rect};
pub use matrix::{BitmapTilesView, Matrix, Renderer};
pub use text::{Style, Text};
