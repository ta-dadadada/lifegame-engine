//! ブラウザや描画環境に依存しないライフゲームエンジン。

#![warn(missing_docs)]

mod boundary;
mod error;
mod rule;
mod universe;

pub use error::{CoordinateError, InvalidCellsError, UniverseError};
pub use universe::Universe;
