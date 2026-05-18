use std::fs::{File, OpenOptions};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use crate::Result;

pub(crate) fn open_log_file(
    file_name: impl AsRef<Path>,
    file_path: Option<PathBuf>,
    overwrite: bool,
) -> Result<BufWriter<File>> {
    let full_path = match file_path {
        Some(path) => path.join(file_name.as_ref()),
        None => file_name.as_ref().to_path_buf(),
    };

    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .append(!overwrite)
        .truncate(overwrite)
        .open(full_path)?;

    Ok(BufWriter::new(file))
}

pub(crate) fn write_file(writer: &mut BufWriter<File>, message: &str) -> Result<()> {
    writeln!(writer, "{message}")?;
    writer.flush()?;
    Ok(())
}
