#![doc = include_str!("../Readme.md")]
#![no_std]
#![warn(missing_docs)]

mod bitmap;
mod geometry;
mod matrix;
mod renderer;
mod text;

pub use bitmap::BitmapTilesView;
pub use geometry::{Point, Rect};
pub use matrix::Matrix;
pub use renderer::Renderer;
pub use text::{Style, Text};
