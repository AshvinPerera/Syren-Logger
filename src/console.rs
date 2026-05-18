use std::io::Write;

use termcolor::{Color, ColorChoice, ColorSpec, StandardStream, WriteColor};

use crate::{Colour, LogLevel, Result};

use crate::sink::LevelColours;

pub(crate) fn write_console(message: &str) -> Result<()> {
    let mut stream = StandardStream::stdout(ColorChoice::Never);
    writeln!(&mut stream, "{message}")?;
    Ok(())
}

pub(crate) fn write_console_colour(
    message: &str,
    level: LogLevel,
    colours: &LevelColours,
) -> Result<()> {
    let mut stream = StandardStream::stdout(ColorChoice::Auto);
    let mut spec = ColorSpec::new();

    spec.set_fg(term_colour(colours.for_level(level)));
    stream.set_color(&spec)?;
    writeln!(&mut stream, "{message}")?;
    stream.reset()?;

    Ok(())
}

pub(crate) fn term_colour(colour: Colour) -> Option<Color> {
    match colour {
        Colour::DEFAULT => None,
        Colour::WHITE => Some(Color::White),
        Colour::BLUE => Some(Color::Blue),
        Colour::CYAN => Some(Color::Cyan),
        Colour::RED => Some(Color::Red),
        Colour::GREEN => Some(Color::Green),
        Colour::YELLOW => Some(Color::Yellow),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_syren_colours_to_term_colours() {
        assert_eq!(term_colour(Colour::DEFAULT), None);
        assert_eq!(term_colour(Colour::WHITE), Some(Color::White));
        assert_eq!(term_colour(Colour::BLUE), Some(Color::Blue));
        assert_eq!(term_colour(Colour::CYAN), Some(Color::Cyan));
        assert_eq!(term_colour(Colour::RED), Some(Color::Red));
        assert_eq!(term_colour(Colour::GREEN), Some(Color::Green));
        assert_eq!(term_colour(Colour::YELLOW), Some(Color::Yellow));
    }
}
