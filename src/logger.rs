use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};

use crate::{Error, Result};

use crate::sink::{ConsoleColourSinkOptions, FileSinkOptions, Sink, SinkOptions};

#[derive(Clone, Default)]
pub struct Logger {
    sinks: Arc<Mutex<HashMap<String, Sink>>>,
}

impl Logger {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn create_console_sink(&self, sink_name: impl Into<String>) -> Result<bool> {
        self.create_console_sink_with_options(sink_name, SinkOptions::default())
    }

    pub fn create_console_sink_with_options(
        &self,
        sink_name: impl Into<String>,
        options: SinkOptions,
    ) -> Result<bool> {
        let name = sink_name.into();
        let mut sinks = self.lock()?;

        if sinks.contains_key(&name) {
            return Ok(false);
        }

        sinks.insert(name.clone(), Sink::console(name, options));
        Ok(true)
    }

    pub fn create_console_colour_sink(&self, sink_name: impl Into<String>) -> Result<bool> {
        self.create_console_colour_sink_with_options(sink_name, ConsoleColourSinkOptions::default())
    }

    pub fn create_console_colour_sink_with_options(
        &self,
        sink_name: impl Into<String>,
        options: ConsoleColourSinkOptions,
    ) -> Result<bool> {
        let name = sink_name.into();
        let mut sinks = self.lock()?;

        if sinks.contains_key(&name) {
            return Ok(false);
        }

        sinks.insert(name.clone(), Sink::console_colour(name, options));
        Ok(true)
    }

    pub fn create_file_sink(
        &self,
        sink_name: impl Into<String>,
        file_name: impl AsRef<Path>,
    ) -> Result<bool> {
        self.create_file_sink_with_options(sink_name, file_name, FileSinkOptions::default())
    }

    pub fn create_file_sink_with_options(
        &self,
        sink_name: impl Into<String>,
        file_name: impl AsRef<Path>,
        options: FileSinkOptions,
    ) -> Result<bool> {
        let name = sink_name.into();
        let mut sinks = self.lock()?;

        if sinks.contains_key(&name) {
            return Ok(false);
        }

        let sink = Sink::file(name.clone(), file_name, options)?;
        sinks.insert(name, sink);
        Ok(true)
    }

    pub fn get_sink(&self, sink_name: impl AsRef<str>) -> Result<Option<Sink>> {
        Ok(self.lock()?.get(sink_name.as_ref()).cloned())
    }

    pub fn contains_sink(&self, sink_name: impl AsRef<str>) -> Result<bool> {
        Ok(self.lock()?.contains_key(sink_name.as_ref()))
    }

    pub fn len(&self) -> Result<usize> {
        Ok(self.lock()?.len())
    }

    pub fn is_empty(&self) -> Result<bool> {
        Ok(self.len()? == 0)
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, HashMap<String, Sink>>> {
        self.sinks
            .lock()
            .map_err(|_| Error::LockPoisoned("logger registry"))
    }
}
