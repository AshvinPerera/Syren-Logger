//! Rust-native implementation of the Syren Logger API.

mod console;
mod enums;
mod error;
mod file;
mod formatter;
mod logger;
mod sink;

pub use enums::{Colour, LogLevel, TimeZone};
pub use error::{Error, Result};
pub use formatter::{FormatArg, FormatOptions};
pub use logger::Logger;
pub use sink::{ConsoleColourSinkOptions, FileSinkOptions, LevelColours, Sink, SinkOptions};

#[macro_export]
macro_rules! log_args {
    ($($arg:expr),* $(,)?) => {
        [$($crate::FormatArg::from($arg)),*]
    };
}
