use std::fmt;

#[allow(non_camel_case_types)]
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(u8)]
pub enum LogLevel {
    LTRACE = 0,
    LDEBUG = 1,
    LINFO = 2,
    LWARNING = 3,
    LERROR = 4,
    LFATAL = 5,
}

impl LogLevel {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::LTRACE => "TRACE",
            Self::LDEBUG => "DEBUG",
            Self::LINFO => "INFO",
            Self::LWARNING => "WARNING",
            Self::LERROR => "ERROR",
            Self::LFATAL => "FATAL",
        }
    }
}

impl fmt::Display for LogLevel {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

#[allow(clippy::upper_case_acronyms)]
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
#[repr(u8)]
pub enum TimeZone {
    UTC = 0,
    COLOMBO = 2,
}

#[allow(clippy::upper_case_acronyms)]
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum Colour {
    DEFAULT,
    WHITE,
    BLUE,
    CYAN,
    RED,
    GREEN,
    YELLOW,
}
