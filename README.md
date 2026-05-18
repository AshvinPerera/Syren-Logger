# Syren Logger

`syren_logger` is a Rust-native implementation of the original
[`Syren-Logger-CPP`](https://github.com/AshvinPerera/Syren-Logger-CPP)
logging library. It keeps the same core behavior: named logger sinks,
console and file output, C#-style positional message formatting, priority
filtering, timestamp formatting, and thread-safe writes.

## Features

- Named sink registry through `Logger`.
- Plain console, coloured console, and file sinks.
- Thread-safe cloned sink handles using shared ownership.
- Log priority filtering from `LTRACE` through `LFATAL`.
- C#-style positional formatting with `{0}`, `{1}`, etc.
- Configurable output layout using `YYYY`, `MM`, `DD`, `hh`, `mm`, `ss`,
  `Name`, `Level`, and `[Message]`.
- UTC and Asia/Colombo timestamp support.
- File append by default, with overwrite support.
- Rust-native dependencies only.

## Quick Start

```rust
use syren_logger::{log_args, Logger, Result, TimeZone};

fn main() -> Result<()> {
    let logger = Logger::new();

    logger.create_console_colour_sink("Application")?;
    let sink = logger
        .get_sink("Application")?
        .expect("Application sink should exist");

    sink.debug("This is a debug message")?;
    sink.error_args("This error message logs the value {0}", log_args![1])?;

    sink.set_formatting_properties("[hh:mm:ss] [Level] [Message]", 2, true, TimeZone::COLOMBO)?;
    sink.info_args("Colombo-local value: {0}", log_args![3.14159])?;

    Ok(())
}
```

## File Logging

```rust
use syren_logger::{FileSinkOptions, FormatOptions, Logger, Result, SinkOptions, TimeZone};

fn main() -> Result<()> {
    let logger = Logger::new();

    let options = FileSinkOptions {
        overwrite: true,
        sink: SinkOptions {
            format: FormatOptions::new("[YYYY/MM/DD hh:mm:ss] [Level] : [Message]", 2, true, TimeZone::UTC),
            ..SinkOptions::default()
        },
        ..FileSinkOptions::default()
    };

    logger.create_file_sink_with_options("File", "application.log", options)?;

    let sink = logger.get_sink("File")?.expect("File sink should exist");
    sink.info("Application started")?;

    Ok(())
}
```

## Log Levels

`LogLevel` preserves the C++-familiar names:

```rust
use syren_logger::LogLevel;

sink.set_log_priority(LogLevel::LWARNING)?;
```

With `LWARNING` as the sink priority, `trace`, `debug`, and `info` calls are
filtered out, while `warning`, `error`, and `fatal` are written.

## Formatting

Message arguments are positional:

```rust
sink.info_args(
    "{0} {1} {2} {3}",
    log_args!["count", 12, 'x', 3.456],
)?;
```

Floating-point formatting follows the C++ implementation's behavior:

- Values are first rendered with six decimal places.
- Precision is enabled by default.
- The configured decimal count truncates rather than rounds.
- Decimal places are clamped to a maximum of `6`.

For example, with the default precision of `2`, `3.456` logs as `3.45`.

## Duplicate Sinks

Creating a sink with an existing name is ignored, matching the C++ registry
behavior:

```rust
assert!(logger.create_console_sink("Application")?);
assert!(!logger.create_file_sink("Application", "app.log")?);
```

The boolean return value reports whether a new sink was registered.

## Verification

Run the full local checks with:

```powershell
cargo fmt --check
cargo test
cargo clippy --all-targets -- -D warnings
```

## Parity Notes

This crate targets behavior parity with the C++ project rather than
bug-for-bug compatibility. One intentional fix is that `[Message]` in custom
formats is protected from timestamp token replacement, so the `ss` token does
not corrupt the word `Message`.
