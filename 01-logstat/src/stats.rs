use std::{collections::HashMap, fmt::Display};

use crate::{
    kv::parse_kv,
    parse::{LineError, LogLevel, parse_line},
};

#[derive(Clone)]
pub struct KeyStat {
    count: u32,
    min: i32,
    max: i32,
    mean: f64,
}

#[derive(Default)]
pub struct Stats<'a> {
    file: &'a str,
    time_start: &'a str,
    time_end: &'a str,
    levels: HashMap<LogLevel, u32>,
    modules: HashMap<&'a str, u32>,
    top: String,
    keys: HashMap<&'a str, KeyStat>,
    lines: HashMap<&'a str, u32>,
    bad_lines: Vec<String>,
}

impl<'a> Stats<'a> {
    pub fn collect(file: &'a str, n: u32, lines: &'a str) -> Self {
        let mut statistic = Self::default();
        let mut lines_count = 0;
        statistic.file = file;
        for line in lines.split_terminator('\n') {
            lines_count += 1;
            *statistic.lines.entry("total").or_insert(0) += 1;
            match parse_line(line.trim()) {
                Ok(log_line) => {
                    if statistic.time_start <= log_line.timestamp() {
                        statistic.time_start = log_line.timestamp();
                    } else if statistic.time_end >= log_line.timestamp() {
                        statistic.time_end = log_line.timestamp();
                    }
                    *statistic.levels.entry(log_line.level()).or_insert(0) += 1;
                    *statistic.modules.entry(log_line.module()).or_insert(0) += 1;
                    statistic.parse_message(log_line.message());
                    *statistic.lines.entry("parsed").or_insert(0) += 1;
                }
                Err(e) => {
                    if statistic.bad_lines.len() < 6 {
                        statistic.bad_lines.push(match e {
                            LineError::BadLevel(s) => {
                                format!("line {lines_count}: unknown level \"{s}\"\n")
                            }
                            LineError::BadModuleName => {
                                format!("line {lines_count}: module must be in [brackets]\n")
                            }
                            LineError::NoLevel => format!("line {lines_count}: missing level\n"),
                            LineError::NotEnoughValues => {
                                format!("line {lines_count}: not enough values in line\n")
                            }
                            LineError::ModuleNameIsEmpty => {
                                format!("line {lines_count}: module name is empty\n")
                            }
                        });
                        *statistic.lines.entry("malformed").or_insert(0) += 1;
                    }
                }
            }
        }
        statistic.top = Self::top_modules(&statistic, n);
        statistic
    }

    fn parse_message(&mut self, message: &'a str) {
        for part in message.split_whitespace() {
            if let Ok((k, v)) = parse_kv(part) {
                self.keys
                    .entry(k)
                    .and_modify(|ks| {
                        ks.count += 1;
                        if v <= ks.min {
                            ks.min = v;
                        } else if v > ks.max {
                            ks.max = v;
                        }
                        ks.mean = f64::from(ks.max + ks.min) / 2.0;
                    })
                    .or_insert(KeyStat {
                        count: 1,
                        min: v,
                        max: v,
                        mean: f64::from(v),
                    });
            }
        }
    }

    fn top_modules(&self, n: u32) -> String {
        let mut res = String::new();
        let mut kvs = self
            .modules
            .clone()
            .into_iter()
            .collect::<Vec<(&str, u32)>>();
        kvs.sort_by_key(|a| a.1);
        let length = if kvs.len() > n as usize {
            n as usize
        } else {
            kvs.len()
        };
        for k in &kvs[..length] {
            res.push_str(format!("  {} {}\n", k.0, k.1).as_str());
        }
        res
    }
}

impl Display for Stats<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "
            File: {}
            Lines: {} total {} parsed {} malformed
            Time range: {}..{}

            Levels:
              TRACE {}
              DEBUG {}
              INFO  {}
              WARN  {}
              ERROR {}

            Top modules:
              {}

            Numeric fields:
              key    count    min    max    mean
              {}
            
            Malformed lines (first 5):
              {}
            ",
            self.file,
            match self.lines.get("total") {
                Some(v) => *v,
                None => 0,
            },
            match self.lines.get("parsed") {
                Some(v) => *v,
                None => 0,
            },
            match self.lines.get("malformed") {
                Some(v) => *v,
                None => 0,
            },
            self.time_start,
            self.time_end,
            match self.levels.get(&LogLevel::TRACE) {
                Some(v) => *v,
                None => 0,
            },
            match self.levels.get(&LogLevel::DEBUG) {
                Some(v) => *v,
                None => 0,
            },
            match self.levels.get(&LogLevel::INFO) {
                Some(v) => *v,
                None => 0,
            },
            match self.levels.get(&LogLevel::WARN) {
                Some(v) => *v,
                None => 0,
            },
            match self.levels.get(&LogLevel::ERROR) {
                Some(v) => *v,
                None => 0,
            },
            self.top,
            {
                let mut res = String::new();
                let kvs = self
                    .keys
                    .clone()
                    .into_iter()
                    .collect::<Vec<(&str, KeyStat)>>();
                for k in kvs {
                    res.push_str(
                        format!(
                            "  {}    {}    {}    {}    {}\n",
                            k.0, k.1.count, k.1.min, k.1.max, k.1.mean
                        )
                        .as_str(),
                    );
                }
                res
            },
            { self.bad_lines.concat() }
        )
    }
}
