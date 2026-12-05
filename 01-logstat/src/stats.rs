use std::{collections::BTreeMap, fmt::Display};

use crate::{
    kv::parse_kv,
    parse::{LineError, LogLevel, parse_line},
};

#[derive(Clone, Debug)]
pub struct KeyStat {
    count: u32,
    min: i32,
    max: i32,
    total_sum: f64,
}

#[derive(Default)]
pub struct Stats<'a> {
    file: &'a str,
    time_start: Option<&'a str>,
    time_end: Option<&'a str>,
    levels: BTreeMap<LogLevel, u32>,
    modules: BTreeMap<&'a str, u32>,
    top: String,
    keys: BTreeMap<&'a str, KeyStat>,
    bad_lines: Vec<(usize, LineError)>,
    total: u32,
    parsed: u32,
    malformed: u32
}

impl<'a> Stats<'a> {
    pub fn collect(file: &'a str, n: u32, lines: &'a str) -> Self {
        let mut statistic = Self::default();
        let mut lines_count = 0;
        statistic.file = file;
        for line in lines.split_terminator('\n') {
            lines_count += 1;
            statistic.total += 1;
            match parse_line(line.trim()) {
                Ok(log_line) => {
                    if statistic.time_start.is_none_or(|s| log_line.timestamp() < s) {statistic.time_start = Some(log_line.timestamp())};
                    if statistic.time_end.is_none_or(|s| log_line.timestamp() > s) {statistic.time_end = Some(log_line.timestamp())};
                    *statistic.levels.entry(log_line.level()).or_insert(0) += 1;
                    *statistic.modules.entry(log_line.module()).or_insert(0) += 1;
                    statistic.parse_message(log_line.message());
                    statistic.parsed += 1;
                }
                Err(e) => {
                    if statistic.bad_lines.len() < n as usize {
                        match e {
                            LineError::EmptyLine => continue,
                            _ => statistic.bad_lines.push((lines_count, e))
                        }
                    }
                    statistic.malformed += 1;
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
                        ks.total_sum += f64::from(v);
                    })
                    .or_insert(KeyStat {
                        count: 1,
                        min: v,
                        max: v,
                        total_sum: f64::from(v),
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
        writeln!(f,"File: {}", self.file)?;
        writeln!(f,"Lines: {} total {} parsed {} malformed",             
            self.total,
            self.parsed,
            self.malformed
        )?;
        writeln!(f,"Time range: {}..{}\n",
            self.time_start.unwrap_or("default"),
            self.time_end.unwrap_or("default")
        )?;
        writeln!(f,"Levels:")?;
        writeln!(f,"  TRACE {}", 
            match self.levels.get(&LogLevel::TRACE) {
                Some(v) => *v,
                None => 0,
            }
        )?;
        writeln!(f,"  DEBUG {}", 
            match self.levels.get(&LogLevel::DEBUG) {
                Some(v) => *v,
                None => 0,
            }
        )?;
        writeln!(f,"  INFO {}", 
            match self.levels.get(&LogLevel::INFO) {
                Some(v) => *v,
                None => 0,
            }
        )?;
        writeln!(f,"  WARN {}", 
            match self.levels.get(&LogLevel::WARN) {
                Some(v) => *v,
                None => 0,
            }
        )?;
        writeln!(f,"  ERROR {}\n", 
            match self.levels.get(&LogLevel::ERROR) {
                Some(v) => *v,
                None => 0,
            }
        )?;
        writeln!(f,"Top modules:")?;
        writeln!(f,"{}", self.top)?;
        writeln!(f,"Numeric fields:")?;
        writeln!(f,"  {:<12}{:>6}{:>8}{:>8}{:>10}", "key", "count", "min", "max", "total_sum")?;
        writeln!(f,"{}", 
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
                            "  {:<12}{:>6}{:>8}{:>8}{:>10.2}\n",
                            k.0, k.1.count, k.1.min, k.1.max, k.1.total_sum / f64::from(k.1.count)
                        )
                        .as_str(),
                    );
                }
                res
            },
        )?;
        writeln!(f,"Malformed lines (first {}):", self.bad_lines.len())?;
        writeln!(f,"{}", {
            let mut res = String::with_capacity(self.bad_lines.len());
            for (line_num, err) in &self.bad_lines {
                res.push_str(err.reason(*line_num as u32).as_str())
            };
            res
        })?;
        Ok(())
    }
}
