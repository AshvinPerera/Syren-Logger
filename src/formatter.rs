use chrono::{DateTime, Datelike, Timelike, Utc};
use chrono_tz::Asia::Colombo;

use crate::{LogLevel, TimeZone};

const DEFAULT_FORMAT: &str = "[YYYY/MM/DD hh:mm:ss] [Name] [Level] : [Message]";
const MESSAGE_SENTINEL: &str = "\x1F_SYREN_MESSAGE_\x1F";

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FormatOptions {
    pub output_format: String,
    pub decimal_places: u8,
    pub precision: bool,
    pub time_zone: TimeZone,
}

impl Default for FormatOptions {
    fn default() -> Self {
        Self {
            output_format: DEFAULT_FORMAT.to_string(),
            decimal_places: 2,
            precision: true,
            time_zone: TimeZone::UTC,
        }
    }
}

impl FormatOptions {
    pub fn new(
        output_format: impl Into<String>,
        decimal_places: u8,
        precision: bool,
        time_zone: TimeZone,
    ) -> Self {
        Self {
            output_format: output_format.into(),
            decimal_places: decimal_places.min(6),
            precision,
            time_zone,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum FormatArg {
    Signed(i128),
    Unsigned(u128),
    Float(f64),
    Char(char),
    Bool(bool),
    Str(String),
}

impl FormatArg {
    pub fn render(&self, options: &FormatOptions) -> String {
        match self {
            Self::Signed(value) => value.to_string(),
            Self::Unsigned(value) => value.to_string(),
            Self::Float(value) => render_float(*value, options),
            Self::Char(value) => value.to_string(),
            Self::Bool(value) => {
                if *value {
                    "1".to_string()
                } else {
                    "0".to_string()
                }
            }
            Self::Str(value) => value.clone(),
        }
    }
}

macro_rules! from_signed {
    ($($type_name:ty),* $(,)?) => {
        $(
            impl From<$type_name> for FormatArg {
                fn from(value: $type_name) -> Self {
                    Self::Signed(value as i128)
                }
            }
        )*
    };
}

macro_rules! from_unsigned {
    ($($type_name:ty),* $(,)?) => {
        $(
            impl From<$type_name> for FormatArg {
                fn from(value: $type_name) -> Self {
                    Self::Unsigned(value as u128)
                }
            }
        )*
    };
}

from_signed!(i8, i16, i32, i64, i128, isize);
from_unsigned!(u8, u16, u32, u64, u128, usize);

impl From<f32> for FormatArg {
    fn from(value: f32) -> Self {
        Self::Float(value as f64)
    }
}

impl From<f64> for FormatArg {
    fn from(value: f64) -> Self {
        Self::Float(value)
    }
}

impl From<char> for FormatArg {
    fn from(value: char) -> Self {
        Self::Char(value)
    }
}

impl From<bool> for FormatArg {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

impl From<&str> for FormatArg {
    fn from(value: &str) -> Self {
        Self::Str(value.to_string())
    }
}

impl From<String> for FormatArg {
    fn from(value: String) -> Self {
        Self::Str(value)
    }
}

impl From<&String> for FormatArg {
    fn from(value: &String) -> Self {
        Self::Str(value.clone())
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct StringFormatter {
    options: FormatOptions,
}

impl StringFormatter {
    pub(crate) fn new(options: FormatOptions) -> Self {
        Self { options }
    }

    pub(crate) fn options_mut(&mut self) -> &mut FormatOptions {
        &mut self.options
    }

    pub(crate) fn format(
        &self,
        logger_name: &str,
        level: LogLevel,
        message: &str,
        args: &[FormatArg],
    ) -> String {
        self.format_at(logger_name, level, message, args, Utc::now())
    }

    pub(crate) fn format_at(
        &self,
        logger_name: &str,
        level: LogLevel,
        message: &str,
        args: &[FormatArg],
        now: DateTime<Utc>,
    ) -> String {
        let formatted_message = apply_positional_args(message, args, &self.options);
        self.adjust_string(logger_name, level, &formatted_message, now)
    }

    fn adjust_string(
        &self,
        logger_name: &str,
        level: LogLevel,
        input_message: &str,
        now: DateTime<Utc>,
    ) -> String {
        let date_time = DateTimeParts::from_time_zone(now, self.options.time_zone);
        let mut output = self
            .options
            .output_format
            .replace("[Message]", MESSAGE_SENTINEL);

        replace_first(&mut output, "YYYY", &date_time.year);
        replace_first(&mut output, "MM", &date_time.month);
        replace_first(&mut output, "DD", &date_time.day);
        replace_first(&mut output, "hh", &date_time.hour);
        replace_first(&mut output, "mm", &date_time.minute);
        replace_first(&mut output, "ss", &date_time.second);
        replace_first(&mut output, "Name", logger_name);
        replace_first(&mut output, "Level", level.as_str());
        replace_first(&mut output, MESSAGE_SENTINEL, input_message);
        output = output.replace(MESSAGE_SENTINEL, "[Message]");

        output
    }
}

impl Default for StringFormatter {
    fn default() -> Self {
        Self::new(FormatOptions::default())
    }
}

fn apply_positional_args(message: &str, args: &[FormatArg], options: &FormatOptions) -> String {
    let mut output = message.to_string();

    for (index, arg) in args.iter().enumerate() {
        let placeholder = format!("{{{index}}}");
        let value = arg.render(options);
        output = output.replace(&placeholder, &value);
    }

    output
}

fn render_float(value: f64, options: &FormatOptions) -> String {
    let output = format!("{value:.6}");

    if !options.precision {
        return output;
    }

    let Some(dot_index) = output.find('.') else {
        return output;
    };

    if options.decimal_places == 0 {
        output[..dot_index].to_string()
    } else {
        let end = dot_index + usize::from(options.decimal_places) + 1;
        output[..end.min(output.len())].to_string()
    }
}

fn replace_first(output: &mut String, token: &str, value: &str) {
    if let Some(index) = output.find(token) {
        output.replace_range(index..index + token.len(), value);
    }
}

struct DateTimeParts {
    year: String,
    month: String,
    day: String,
    hour: String,
    minute: String,
    second: String,
}

impl DateTimeParts {
    fn from_time_zone(now: DateTime<Utc>, time_zone: TimeZone) -> Self {
        match time_zone {
            TimeZone::UTC => Self::from_date_time(now),
            TimeZone::COLOMBO => Self::from_date_time(now.with_timezone(&Colombo)),
        }
    }

    fn from_date_time<Tz: chrono::TimeZone>(date_time: DateTime<Tz>) -> Self
    where
        Tz::Offset: std::fmt::Display,
    {
        Self {
            year: format!("{:04}", date_time.year()),
            month: format!("{:02}", date_time.month()),
            day: format!("{:02}", date_time.day()),
            hour: format!("{:02}", date_time.hour()),
            minute: format!("{:02}", date_time.minute()),
            second: format!("{:02}", date_time.second()),
        }
    }
}

#[cfg(test)]
mod tests {
    use chrono::{TimeZone as _, Utc};

    use super::*;

    #[test]
    fn default_layout_matches_cpp_format() {
        let formatter = StringFormatter::default();
        let now = Utc.with_ymd_and_hms(2026, 5, 18, 7, 8, 9).unwrap();
        let actual = formatter.format_at("Application", LogLevel::LERROR, "failed", &[], now);

        assert_eq!(
            actual,
            "[2026/05/18 07:08:09] [Application] [ERROR] : failed"
        );
    }

    #[test]
    fn custom_layout_replaces_first_layout_token_only() {
        let formatter = StringFormatter::new(FormatOptions::new(
            "Name Name Level [Message] [Message]",
            2,
            true,
            TimeZone::UTC,
        ));
        let now = Utc.with_ymd_and_hms(2026, 5, 18, 7, 8, 9).unwrap();
        let actual = formatter.format_at("App", LogLevel::LINFO, "hello", &[], now);

        assert_eq!(actual, "App Name INFO hello [Message]");
    }

    #[test]
    fn positional_args_replace_all_matching_placeholders() {
        let formatter =
            StringFormatter::new(FormatOptions::new("[Message]", 2, true, TimeZone::UTC));
        let now = Utc.with_ymd_and_hms(2026, 5, 18, 7, 8, 9).unwrap();
        let args = vec![FormatArg::from("a"), FormatArg::from(3_i32)];
        let actual = formatter.format_at("App", LogLevel::LINFO, "{0} {1} {0} {2}", &args, now);

        assert_eq!(actual, "a 3 a {2}");
    }

    #[test]
    fn renders_supported_argument_types() {
        let options = FormatOptions::default();

        assert_eq!(FormatArg::from("value").render(&options), "value");
        assert_eq!(FormatArg::from('x').render(&options), "x");
        assert_eq!(FormatArg::from(true).render(&options), "1");
        assert_eq!(FormatArg::from(false).render(&options), "0");
        assert_eq!(FormatArg::from(-12_i16).render(&options), "-12");
        assert_eq!(FormatArg::from(12_u64).render(&options), "12");
        assert_eq!(FormatArg::from(12.349_f32).render(&options), "12.34");
        assert_eq!(FormatArg::from(12.349_f64).render(&options), "12.34");
    }

    #[test]
    fn float_precision_matches_cpp_truncation() {
        let two = FormatOptions::new("[Message]", 2, true, TimeZone::UTC);
        let zero = FormatOptions::new("[Message]", 0, true, TimeZone::UTC);
        let disabled = FormatOptions::new("[Message]", 2, false, TimeZone::UTC);
        let clamped = FormatOptions::new("[Message]", 99, true, TimeZone::UTC);

        assert_eq!(FormatArg::from(1.239_f64).render(&two), "1.23");
        assert_eq!(FormatArg::from(1.239_f64).render(&zero), "1");
        assert_eq!(FormatArg::from(1.239_f64).render(&disabled), "1.239000");
        assert_eq!(FormatArg::from(1.239_f64).render(&clamped), "1.239000");
    }

    #[test]
    fn colombo_time_zone_is_supported() {
        let formatter = StringFormatter::new(FormatOptions::new(
            "YYYY/MM/DD hh:mm:ss [Message]",
            2,
            true,
            TimeZone::COLOMBO,
        ));
        let now = Utc.with_ymd_and_hms(2026, 5, 18, 18, 30, 0).unwrap();
        let actual = formatter.format_at("App", LogLevel::LINFO, "local", &[], now);

        assert_eq!(actual, "2026/05/19 00:00:00 local");
    }
}
