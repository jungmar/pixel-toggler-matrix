mod config;
mod matrix;
mod renderer;

pub use config::{PRETTY_CONFIG, SIMPLE_CONFIG, StringBuilderConfig};
pub use matrix::StringMatrix;

pub mod prelude {
    pub use super::SIMPLE_CONFIG;
    pub use super::{PRETTY_CONFIG, StringMatrix};
    pub use crate::matrix::{BitmapTilesView, Matrix};
}

#[cfg(test)]
mod tests;
