use std::collections::HashSet;
use std::fs;
use std::sync::Arc;
use std::thread;

use syren_logger::{
    log_args, ConsoleColourSinkOptions, FileSinkOptions, FormatOptions, LogLevel, Logger, Result,
    SinkOptions, TimeZone,
};

#[test]
fn duplicate_sink_names_are_ignored() -> Result<()> {
    let logger = Logger::new();

    assert!(logger.create_console_sink("Application")?);
    assert!(!logger.create_console_colour_sink("Application")?);

    assert_eq!(logger.len()?, 1);
    assert!(logger.get_sink("Application")?.is_some());
    assert!(logger.get_sink("Missing")?.is_none());

    Ok(())
}

#[test]
fn file_sink_appends_by_default() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let path = temp.path().join("app.log");

    let logger = Logger::new();
    assert!(logger.create_file_sink("Application", &path)?);
    let sink = logger.get_sink("Application")?.expect("sink exists");
    sink.set_formatting_properties("[Message]", 2, true, TimeZone::UTC)?;
    assert!(sink.info("first")?);
    assert!(sink.error_args("second {0}", log_args![12])?);

    let contents = fs::read_to_string(path)?;
    assert_eq!(contents, "first\nsecond 12\n");

    Ok(())
}

#[test]
fn file_sink_can_overwrite() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let path = temp.path().join("app.log");
    fs::write(&path, "old\n")?;

    let logger = Logger::new();
    let options = FileSinkOptions {
        overwrite: true,
        sink: SinkOptions {
            format: FormatOptions::new("[Message]", 2, true, TimeZone::UTC),
            ..SinkOptions::default()
        },
        ..FileSinkOptions::default()
    };

    assert!(logger.create_file_sink_with_options("Application", &path, options)?);
    let sink = logger.get_sink("Application")?.expect("sink exists");
    assert!(sink.info("new")?);

    let contents = fs::read_to_string(path)?;
    assert_eq!(contents, "new\n");

    Ok(())
}

#[test]
fn priority_filtering_matches_log_level_order() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let path = temp.path().join("priority.log");

    let logger = Logger::new();
    assert!(logger.create_file_sink("Application", &path)?);
    let sink = logger.get_sink("Application")?.expect("sink exists");
    sink.set_formatting_properties("[Level]:[Message]", 2, true, TimeZone::UTC)?;
    sink.set_log_priority(LogLevel::LWARNING)?;

    assert!(!sink.trace("trace")?);
    assert!(!sink.debug("debug")?);
    assert!(!sink.info("info")?);
    assert!(sink.warning("warning")?);
    assert!(sink.error("error")?);
    assert!(sink.fatal("fatal")?);

    let contents = fs::read_to_string(path)?;
    assert_eq!(
        contents,
        "[WARNING]:warning\n[ERROR]:error\n[FATAL]:fatal\n"
    );

    Ok(())
}

#[test]
fn positional_formatting_accepts_mixed_args_with_macro() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let path = temp.path().join("args.log");

    let logger = Logger::new();
    assert!(logger.create_file_sink("Application", &path)?);
    let sink = logger.get_sink("Application")?.expect("sink exists");
    sink.set_formatting_properties("[Message]", 2, true, TimeZone::UTC)?;

    assert!(sink.info_args(
        "{0} {1} {2} {3} {4}",
        log_args!["str", 'c', true, -7_i32, 3.456_f64],
    )?);

    let contents = fs::read_to_string(path)?;
    assert_eq!(contents, "str c 1 -7 3.45\n");

    Ok(())
}

#[test]
fn cloned_sink_handles_write_complete_lines_from_threads() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let path = temp.path().join("threaded.log");

    let logger = Logger::new();
    assert!(logger.create_file_sink("Application", &path)?);
    let sink = logger.get_sink("Application")?.expect("sink exists");
    sink.set_formatting_properties("[Message]", 2, true, TimeZone::UTC)?;

    let sink = Arc::new(sink);
    let mut handles = Vec::new();

    for thread_id in 0..8 {
        let sink = Arc::clone(&sink);
        handles.push(thread::spawn(move || {
            for line_id in 0..25 {
                sink.info_args("thread-{0}-line-{1}", log_args![thread_id, line_id])
                    .expect("thread log succeeds");
            }
        }));
    }

    for handle in handles {
        handle.join().expect("thread completes");
    }

    let contents = fs::read_to_string(path)?;
    let lines = contents.lines().collect::<Vec<_>>();
    let unique = lines.iter().copied().collect::<HashSet<_>>();

    assert_eq!(lines.len(), 200);
    assert_eq!(unique.len(), 200);
    assert!(unique.contains("thread-0-line-0"));
    assert!(unique.contains("thread-7-line-24"));

    Ok(())
}

#[test]
fn console_colour_sink_smoke_test() -> Result<()> {
    let logger = Logger::new();
    assert!(logger.create_console_colour_sink_with_options(
        "Application",
        ConsoleColourSinkOptions::default(),
    )?);

    let sink = logger.get_sink("Application")?.expect("sink exists");
    sink.set_formatting_properties("[Message]", 2, true, TimeZone::UTC)?;

    assert!(sink.info("console colour smoke")?);

    Ok(())
}
