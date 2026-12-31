#![doc = include_str!("../Readme.md")]
#![no_std]
#![warn(missing_docs)]

mod geometry;
mod matrix;
mod text;

pub use geometry::{Point, Rect};
pub use matrix::{BitmapTilesView, Matrix, Renderer};
pub use text::{Style, Text};
