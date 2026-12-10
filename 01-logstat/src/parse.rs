use clap::ValueEnum;

/// Enum уровня логов, порядлок важен тк автоматически устанавливает уровень и сравнивает уровни между собо не по тексту а по u8
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, ValueEnum, Hash)]
pub enum LogLevel {
    TRACE = 0,
    DEBUG = 1,
    INFO = 2,
    WARN = 3,
    ERROR = 4,
}

/// Одна строка логов распаршеная для простоты работы с примитивом
#[derive(Debug, PartialEq)]
pub struct LogLine<'a> {
    timestamp: &'a str,
    level: LogLevel,
    module: &'a str,
    message: &'a str,
}

impl<'a> LogLine<'a> {
    /// гетер на временную метку
    pub(crate) fn timestamp(&self) -> &'a str {
        self.timestamp
    }

    /// гетер на уровень логов
    pub(crate) fn level(&self) -> LogLevel {
        self.level
    }

    /// гетер на модуль
    pub(crate) fn module(&self) -> &'a str {
        self.module
    }

    /// гетер на сщщбщение в строке
    pub(crate) fn message(&self) -> &'a str {
        self.message
    }
}

/// Причина ошибки парсинга
#[derive(Debug, PartialEq)]
pub enum LineError {
    NotEnoughValues,
    BadLevel(String),
    BadModuleName,
    ModuleNameIsEmpty,
}

impl LineError {
    /// представление ошибки в человекочитаемом виде
    pub fn reason(&self, line_num: usize) -> String {
        match self {
            LineError::BadLevel(s) => {
                format!("line {line_num}: unknown level \"{s}\"")
            }
            LineError::BadModuleName => {
                format!("line {line_num}: module must be in [brackets]")
            }
            LineError::NotEnoughValues => {
                format!("line {line_num}: not enough values in line")
            }
            LineError::ModuleNameIsEmpty => {
                format!("line {line_num}: module name is empty")
            }
        }
    }
}

/// Разбирает линию логов и возвращает `LogLine`
/// Формат строки должен соответствовать паттерну `timestamp loglevel module operation [..kvs]`
/// Формат `module` должен соответствовать паттерну [название моделя] при этом [[название модуля]] считается валидным
///
/// # Errors
///  - [`LineError::NotEnoughValues`] - ошибка нехватки части лога
///  - [`LineError::BadLevel`] - ошибка несоответствия уровня логов доступным
///  - [`LineError::BadModuleName`] - ошибка неверного написаниия уровня модуля логов
///  - [`LineError::ModuleNameIsEmpty`] - ошибка пустого названия модуля
pub(crate) fn parse_line(line: &str) -> Result<LogLine<'_>, LineError> {
    let (timestamp, rest) = take_start(line).ok_or(LineError::NotEnoughValues)?;
    let (level, rest) = take_start(rest).ok_or(LineError::NotEnoughValues)?;
    let log_level = match level {
        "DEBUG" => LogLevel::DEBUG,
        "TRACE" => LogLevel::TRACE,
        "INFO" => LogLevel::INFO,
        "WARN" => LogLevel::WARN,
        "ERROR" => LogLevel::ERROR,
        _ => return Err(LineError::BadLevel(level.to_string())),
    };
    let (module, message) = take_start(rest).ok_or(LineError::NotEnoughValues)?;
    let Some(name) = module.strip_prefix('[').and_then(|m| m.strip_suffix(']')) else {
        return Err(LineError::BadModuleName);
    };
    if name.is_empty() {
        return Err(LineError::ModuleNameIsEmpty);
    }

    Ok(LogLine {
        timestamp,
        level: log_level,
        module: name,
        message,
    })
}

fn take_start(s: &str) -> Option<(&str, &str)> {
    let s = s.trim_start();
    if s.is_empty() {
        return None;
    }
    let end = s.find(char::is_whitespace).unwrap_or(s.len());
    Some(s.split_at(end))
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn take_start_some() {
        assert_eq!(take_start("  some words"), Some(("some", " words")))
    }

    #[test]
    fn take_start_none() {
        assert_eq!(take_start("  "), None)
    }

    #[test]
    fn parse_line_ok() {
        assert_eq!(
            parse_line("2026-11-05T14:03:12.481Z INFO  [motor] start speed=0"),
            Ok(LogLine {
                timestamp: "2026-11-05T14:03:12.481Z",
                level: LogLevel::INFO,
                module: "motor",
                message: " start speed=0"
            })
        )
    }

    #[test]
    fn parse_line_empty() {
        assert_eq!(parse_line(""), Err(LineError::NotEnoughValues))
    }

    #[test]
    fn parse_line_empty_message() {
        assert_eq!(
            parse_line("2026-11-05T14:03:12.481Z INFO [motor]"),
            Ok(LogLine {
                timestamp: "2026-11-05T14:03:12.481Z",
                level: LogLevel::INFO,
                module: "motor",
                message: ""
            })
        )
    }

    #[test]
    fn parse_line_bad_level() {
        assert_eq!(
            parse_line("2026-11-05T14:03:12.481Z  [motor] start speed=0"),
            Err(LineError::BadLevel("[motor]".to_string()))
        )
    }

    #[test]
    fn parse_line_unknown_level() {
        assert_eq!(
            parse_line("2026-11-05T14:03:12.481Z FATAL [motor] start speed=0"),
            Err(LineError::BadLevel("FATAL".to_string()))
        )
    }

    #[test]
    fn parse_line_many_whitespaces() {
        assert_eq!(
            parse_line(
                "2026-11-05T14:03:12.481Z                                INFO [motor] start speed=0"
            ),
            Ok(LogLine {
                timestamp: "2026-11-05T14:03:12.481Z",
                level: LogLevel::INFO,
                module: "motor",
                message: " start speed=0"
            })
        )
    }

    #[test]
    fn parse_line_bad_module() {
        assert_eq!(
            parse_line("2026-11-05T14:03:12.481Z INFO motor] start speed=0"),
            Err(LineError::BadModuleName)
        )
    }

    #[test]
    fn parse_line_empty_module() {
        assert_eq!(
            parse_line("2026-11-05T14:03:12.481Z INFO [] start speed=0"),
            Err(LineError::ModuleNameIsEmpty)
        )
    }

    #[test]
    fn parse_line_not_enough_values() {
        assert_eq!(
            parse_line("2026-11-05T14:03:12.481Z INFO"),
            Err(LineError::NotEnoughValues)
        )
    }

    #[test]
    fn parse_line_empty_timestamp() {
        assert_eq!(
            parse_line("  INFO [motor] start speed=0"),
            Err(LineError::BadLevel("[motor]".to_string()))
        )
    }
}
