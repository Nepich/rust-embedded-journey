use clap::ValueEnum;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, ValueEnum, Hash)]
pub enum LogLevel {
    TRACE = 0,
    DEBUG = 1,
    INFO = 2,
    WARN = 3,
    ERROR = 4,
}

pub struct LogLine<'a> {
    timestamp: &'a str,
    level: LogLevel,
    module: &'a str,
    message: &'a str
}

impl <'a> LogLine<'a> {
    pub(crate) fn timestamp(&self) -> &'a str {
        self.timestamp
    }

    pub(crate) fn level(&self) -> LogLevel {
        self.level
    }

    pub(crate) fn module(&self) -> &'a str {
        self.module
    }

    pub(crate) fn message(&self) -> &'a str {
        self.message
    }
}

pub enum LineError {
    NotEnoughValues,
    EmptyLine,
    BadLevel(String),
    NoLevel,
    BadModuleName,
    ModuleNameIsEmpty
}

impl LineError {
    pub fn reason(&self, line_num: u32) -> String {
        match self {
            LineError::BadLevel(s) => {
                format!("  line {line_num}: unknown level \"{s}\"\n")
            }
            LineError::BadModuleName => {
                format!("  line {line_num}: module must be in [brackets]\n")
            }
            LineError::NoLevel => format!("line {line_num}: missing level\n"),
            LineError::NotEnoughValues => {
                format!("  line {line_num}: not enough values in line\n")
            }
            LineError::ModuleNameIsEmpty => {
                format!("  line {line_num}: module name is empty\n")
            }
            LineError::EmptyLine => String::from("EmptyLine")
        }
    }
}

pub(crate) fn parse_line(line: &str) -> Result<LogLine<'_>, LineError> {
    if line.is_empty() {
        return Err(LineError::EmptyLine)
    }
    let (timestamp, rest) = take_start(line).ok_or(LineError::NotEnoughValues)?;
    let (level, rest) = take_start(rest).ok_or(LineError::NotEnoughValues)?;
    let (module, message) = take_start(rest).ok_or(LineError::NotEnoughValues)?;
    let log_level = match level {
        "DEBUG" => LogLevel::DEBUG,
        "TRACE" => LogLevel::TRACE,
        "INFO" => LogLevel::INFO,
        "WARN" => LogLevel::WARN,
        "ERROR" => LogLevel::ERROR,
        "" => return Err(LineError::NoLevel),
        _ => return Err(LineError::BadLevel(level.to_string()))
    };
    if !(module.starts_with('[') & module.ends_with(']')) {
        return Err(LineError::BadModuleName)
    } else if module.trim_start_matches('[').trim_end_matches(']').is_empty() {
        return Err(LineError::ModuleNameIsEmpty)
    }

    Ok(LogLine { 
        timestamp, 
        level: log_level, 
        module: module.trim_start_matches('[').trim_end_matches(']'),
        message
        }
    )
}

fn take_start(s: &str) -> Option<(&str, &str)> {
    let s = s.trim_start();
    if s.is_empty() {
        return None
    }
    if let Some(end) = s.find(char::is_whitespace).or(Some(s.len())) {
        return Some((&s[..end], &s[end..]))
    }
    None
}
