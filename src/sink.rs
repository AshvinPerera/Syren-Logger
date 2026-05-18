use std::fs::File;
use std::io::BufWriter;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use crate::console::{write_console, write_console_colour};
use crate::file::{open_log_file, write_file};
use crate::formatter::{FormatArg, FormatOptions, StringFormatter};
use crate::{Colour, Error, LogLevel, Result, TimeZone};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SinkOptions {
    pub priority: LogLevel,
    pub format: FormatOptions,
}

impl Default for SinkOptions {
    fn default() -> Self {
        Self {
            priority: LogLevel::LTRACE,
            format: FormatOptions::default(),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LevelColours {
    pub trace: Colour,
    pub debug: Colour,
    pub info: Colour,
    pub warning: Colour,
    pub error: Colour,
    pub fatal: Colour,
}

impl LevelColours {
    pub fn for_level(&self, level: LogLevel) -> Colour {
        match level {
            LogLevel::LTRACE => self.trace,
            LogLevel::LDEBUG => self.debug,
            LogLevel::LINFO => self.info,
            LogLevel::LWARNING => self.warning,
            LogLevel::LERROR => self.error,
            LogLevel::LFATAL => self.fatal,
        }
    }
}

impl Default for LevelColours {
    fn default() -> Self {
        Self {
            trace: Colour::GREEN,
            debug: Colour::CYAN,
            info: Colour::WHITE,
            warning: Colour::BLUE,
            error: Colour::YELLOW,
            fatal: Colour::RED,
        }
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ConsoleColourSinkOptions {
    pub sink: SinkOptions,
    pub colours: LevelColours,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct FileSinkOptions {
    pub sink: SinkOptions,
    pub file_path: Option<PathBuf>,
    pub overwrite: bool,
}

#[derive(Clone)]
pub struct Sink {
    inner: Arc<Mutex<SinkState>>,
}

impl Sink {
    pub(crate) fn console(name: impl Into<String>, options: SinkOptions) -> Self {
        Self::new(name, options, SinkTarget::Console)
    }

    pub(crate) fn console_colour(
        name: impl Into<String>,
        options: ConsoleColourSinkOptions,
    ) -> Self {
        Self::new(
            name,
            options.sink,
            SinkTarget::ConsoleColour(options.colours),
        )
    }

    pub(crate) fn file(
        name: impl Into<String>,
        file_name: impl AsRef<Path>,
        options: FileSinkOptions,
    ) -> Result<Self> {
        let writer = open_log_file(file_name, options.file_path.clone(), options.overwrite)?;
        Ok(Self::new(name, options.sink, SinkTarget::File(writer)))
    }

    fn new(name: impl Into<String>, options: SinkOptions, target: SinkTarget) -> Self {
        Self {
            inner: Arc::new(Mutex::new(SinkState {
                name: name.into(),
                priority: options.priority,
                formatter: StringFormatter::new(options.format),
                target,
            })),
        }
    }

    pub fn trace(&self, message: impl AsRef<str>) -> Result<bool> {
        self.log(LogLevel::LTRACE, message.as_ref(), Vec::<FormatArg>::new())
    }

    pub fn trace_args<I, A>(&self, message: impl AsRef<str>, args: I) -> Result<bool>
    where
        I: IntoIterator<Item = A>,
        A: Into<FormatArg>,
    {
        self.log(LogLevel::LTRACE, message.as_ref(), args)
    }

    pub fn debug(&self, message: impl AsRef<str>) -> Result<bool> {
        self.log(LogLevel::LDEBUG, message.as_ref(), Vec::<FormatArg>::new())
    }

    pub fn debug_args<I, A>(&self, message: impl AsRef<str>, args: I) -> Result<bool>
    where
        I: IntoIterator<Item = A>,
        A: Into<FormatArg>,
    {
        self.log(LogLevel::LDEBUG, message.as_ref(), args)
    }

    pub fn info(&self, message: impl AsRef<str>) -> Result<bool> {
        self.log(LogLevel::LINFO, message.as_ref(), Vec::<FormatArg>::new())
    }

    pub fn info_args<I, A>(&self, message: impl AsRef<str>, args: I) -> Result<bool>
    where
        I: IntoIterator<Item = A>,
        A: Into<FormatArg>,
    {
        self.log(LogLevel::LINFO, message.as_ref(), args)
    }

    pub fn warning(&self, message: impl AsRef<str>) -> Result<bool> {
        self.log(
            LogLevel::LWARNING,
            message.as_ref(),
            Vec::<FormatArg>::new(),
        )
    }

    pub fn warning_args<I, A>(&self, message: impl AsRef<str>, args: I) -> Result<bool>
    where
        I: IntoIterator<Item = A>,
        A: Into<FormatArg>,
    {
        self.log(LogLevel::LWARNING, message.as_ref(), args)
    }

    pub fn error(&self, message: impl AsRef<str>) -> Result<bool> {
        self.log(LogLevel::LERROR, message.as_ref(), Vec::<FormatArg>::new())
    }

    pub fn error_args<I, A>(&self, message: impl AsRef<str>, args: I) -> Result<bool>
    where
        I: IntoIterator<Item = A>,
        A: Into<FormatArg>,
    {
        self.log(LogLevel::LERROR, message.as_ref(), args)
    }

    pub fn fatal(&self, message: impl AsRef<str>) -> Result<bool> {
        self.log(LogLevel::LFATAL, message.as_ref(), Vec::<FormatArg>::new())
    }

    pub fn fatal_args<I, A>(&self, message: impl AsRef<str>, args: I) -> Result<bool>
    where
        I: IntoIterator<Item = A>,
        A: Into<FormatArg>,
    {
        self.log(LogLevel::LFATAL, message.as_ref(), args)
    }

    pub fn set_formatting_properties(
        &self,
        output_format: impl Into<String>,
        decimal_places: u8,
        precision: bool,
        time_zone: TimeZone,
    ) -> Result<()> {
        let mut state = self.lock()?;
        *state.formatter.options_mut() =
            FormatOptions::new(output_format, decimal_places, precision, time_zone);
        Ok(())
    }

    pub fn set_log_priority(&self, new_level: LogLevel) -> Result<()> {
        let mut state = self.lock()?;
        state.priority = new_level;
        Ok(())
    }

    pub fn name(&self) -> Result<String> {
        Ok(self.lock()?.name.clone())
    }

    fn log<I, A>(&self, level: LogLevel, message: &str, args: I) -> Result<bool>
    where
        I: IntoIterator<Item = A>,
        A: Into<FormatArg>,
    {
        let args = args.into_iter().map(Into::into).collect::<Vec<_>>();
        let mut state = self.lock()?;

        if level < state.priority {
            return Ok(false);
        }

        let formatted = state
            .formatter
            .format(&state.name, level, message, args.as_slice());
        state.target.write(&formatted, level)?;

        Ok(true)
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, SinkState>> {
        self.inner.lock().map_err(|_| Error::LockPoisoned("sink"))
    }
}

struct SinkState {
    name: String,
    priority: LogLevel,
    formatter: StringFormatter,
    target: SinkTarget,
}

enum SinkTarget {
    Console,
    ConsoleColour(LevelColours),
    File(BufWriter<File>),
}

impl SinkTarget {
    fn write(&mut self, message: &str, level: LogLevel) -> Result<()> {
        match self {
            Self::Console => write_console(message),
            Self::ConsoleColour(colours) => write_console_colour(message, level, colours),
            Self::File(writer) => write_file(writer, message),
        }
    }
}
