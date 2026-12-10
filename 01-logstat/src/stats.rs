use std::{collections::BTreeMap, fmt::Display};

const MAX_BAD_LINES: usize = 5;

use crate::{
    kv::parse_kv,
    parse::{LineError, LogLevel, LogLine, parse_line},
};

#[derive(Clone, Debug)]
pub(crate) struct KeyStat {
    count: u32,
    min: i32,
    max: i32,
    sum: f64,
}

/// Структура фильтрации
/// `min_level` с типом опциональным `LogLevel` - фильтрация по уровню логов
/// `module` с типом опциональным `&'f str>` - фильтрация по названию модуля
pub struct Filter<'f> {
    pub min_level: Option<LogLevel>,
    pub module: Option<&'f str>,
}

impl Filter<'_> {
    fn matches(&self, line: &LogLine) -> bool {
        self.min_level.is_none_or(|min| line.level() >= min)
            && self.module.is_none_or(|m| line.module() == m)
    }
}

/// Структура аггрегации статистики по логам
#[derive(Default)]
pub struct Stats<'a> {
    file: &'a str,
    time_start: Option<&'a str>,
    time_end: Option<&'a str>,
    levels: [u32; 5],
    modules: BTreeMap<&'a str, u32>,
    top: String,
    keys: BTreeMap<&'a str, KeyStat>,
    bad_lines: Vec<(usize, LineError)>,
    total: u32,
    parsed: u32,
    malformed: u32,
}

impl<'a> Stats<'a> {
    /// гетер на общее количество строк
    pub fn total(&self) -> u32 {
        self.total
    }

    /// гетер на количество распаршеных строк
    pub fn parsed(&self) -> u32 {
        self.parsed
    }

    /// гетер на количество "побитых" строк
    pub fn malformed(&self) -> u32 {
        self.malformed
    }

    /// основной метод сбора статистики
    pub fn collect(file: &'a str, n: u32, lines: &'a str, filter: &Filter<'_>) -> Self {
        let mut statistic = Self::default();
        let mut lines_count = 0;
        statistic.file = file;
        for line in lines.split_terminator('\n') {
            lines_count += 1;
            if line.trim().is_empty() {
                continue;
            }
            statistic.total += 1;
            match parse_line(line.trim()) {
                Ok(log_line) => {
                    if !filter.matches(&log_line) {
                        continue;
                    }
                    if statistic
                        .time_start
                        .is_none_or(|s| log_line.timestamp() < s)
                    {
                        statistic.time_start = Some(log_line.timestamp())
                    };
                    if statistic.time_end.is_none_or(|s| log_line.timestamp() > s) {
                        statistic.time_end = Some(log_line.timestamp())
                    };
                    statistic.levels[log_line.level() as usize] += 1;
                    *statistic.modules.entry(log_line.module()).or_insert(0) += 1;
                    statistic.parse_message(log_line.message());
                    statistic.parsed += 1;
                }
                Err(e) => {
                    if statistic.bad_lines.len() < MAX_BAD_LINES {
                        statistic.bad_lines.push((lines_count, e))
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
                        ks.sum += f64::from(v);
                    })
                    .or_insert(KeyStat {
                        count: 1,
                        min: v,
                        max: v,
                        sum: f64::from(v),
                    });
            }
        }
    }

    fn top_modules(&self, n: u32) -> String {
        let mut res = String::new();
        let mut kvs = self.modules.iter().collect::<Vec<(&&str, &u32)>>();
        kvs.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
        kvs.truncate(n as usize);
        for k in &kvs {
            res.push_str(format!("  {:<8}{:>8}\n", k.0, k.1).as_str());
        }
        res
    }
}

impl Display for Stats<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "File: {}", self.file)?;
        writeln!(
            f,
            "Lines: {} total {} matched {} malformed",
            self.total, self.parsed, self.malformed
        )?;
        writeln!(
            f,
            "Time range: {}..{}\n",
            self.time_start.unwrap_or("-"),
            self.time_end.unwrap_or("-")
        )?;
        writeln!(f, "Levels:")?;
        writeln!(f, "  TRACE{:>5}", self.levels[0])?;
        writeln!(f, "  DEBUG{:>5}", self.levels[1])?;
        writeln!(f, "  INFO{:>6}", self.levels[2])?;
        writeln!(f, "  WARN{:>6}", self.levels[3])?;
        writeln!(f, "  ERROR{:>5}\n", self.levels[4])?;
        writeln!(f, "Top modules:")?;
        writeln!(f, "{}", self.top)?;
        writeln!(f, "Numeric fields:")?;
        writeln!(
            f,
            "  {:<12}{:>6}{:>8}{:>8}{:>10}",
            "key", "count", "min", "max", "mean"
        )?;
        writeln!(f, "{}", {
            let mut res = String::new();
            let kvs = self.keys.iter().collect::<Vec<(&&str, &KeyStat)>>();
            for k in kvs {
                res.push_str(
                    format!(
                        "  {:<12}{:>6}{:>8}{:>8}{:>10.2}\n",
                        k.0,
                        k.1.count,
                        k.1.min,
                        k.1.max,
                        k.1.sum / f64::from(k.1.count)
                    )
                    .as_str(),
                );
            }
            res
        },)?;
        writeln!(f, "Malformed lines (first {}):", MAX_BAD_LINES)?;
        for (line_num, err) in self.bad_lines.iter() {
            writeln!(f, "  {}", err.reason(*line_num).as_str())?
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_collect_ok() {
        let data = "
            2026-11-05T14:03:12.481Z INFO  [motor] start speed=0
            2026-11-05T14:03:12.501Z DEBUG [imu] sample ax=12 ay=-3 az=1002
        ";
        let stat = Stats::collect(
            "some_file",
            3,
            data,
            &Filter {
                min_level: None,
                module: None,
            },
        );
        assert_eq!(stat.parsed, 2);
        assert_eq!(stat.modules.len(), 2);
    }

    #[test]
    fn test_collect_top_modules_num() {
        let data = "
            2026-11-05T14:03:12.481Z INFO  [motor] start speed=0
            2026-11-05T14:03:12.501Z DEBUG [imu] sample ax=12 ay=-3 az=1002
        ";
        let stat = Stats::collect(
            "some_file",
            1,
            data,
            &Filter {
                min_level: None,
                module: None,
            },
        );
        assert_eq!(stat.top.trim().lines().collect::<Vec<&str>>().len(), 1)
    }

    #[test]
    fn test_collect_filter_level() {
        let data = "
            2026-11-05T14:03:12.481Z INFO  [motor] start speed=0
            2026-11-05T14:03:12.501Z DEBUG [imu] sample ax=12 ay=-3 az=1002
            2026-11-05T14:03:12.520Z INFO  [motor] set speed=42 current=310
            2026-11-05T14:03:13.002Z WARN  [battery] low voltage_mv=6810
            2026-11-05T14:03:13.400Z ERROR [i2c] nack addr=104
            2026-11-05T14:03:13.410Z INFO  [motor] set speed=55 current=402
            2026-11-05T14:03:13.411Z FATAL [motor] boom
        ";
        let stat = Stats::collect(
            "some_file",
            1,
            data,
            &Filter {
                min_level: Some(LogLevel::ERROR),
                module: None,
            },
        );
        assert_eq!(stat.parsed, 1);
        assert_eq!(stat.malformed, 1)
    }

    #[test]
    fn test_collect_filter_module() {
        let data = "
            2026-11-05T14:03:12.481Z INFO  [motor] start speed=0
            2026-11-05T14:03:12.501Z DEBUG [imu] sample ax=12 ay=-3 az=1002
            2026-11-05T14:03:12.520Z INFO  [motor] set speed=42 current=310
            2026-11-05T14:03:13.002Z WARN  [battery] low voltage_mv=6810
            2026-11-05T14:03:13.400Z ERROR [i2c] nack addr=104
            2026-11-05T14:03:13.410Z INFO  [motor] set speed=55 current=402
            2026-11-05T14:03:13.411Z FATAL [motor] boom
        ";
        let stat = Stats::collect(
            "some_file",
            1,
            data,
            &Filter {
                min_level: None,
                module: Some("imu"),
            },
        );
        assert_eq!(stat.parsed, 1);
        let mut check = BTreeMap::new();
        check.insert("imu", 1);
        assert_eq!(stat.modules, check);
        assert_eq!(stat.malformed, 1)
    }

    #[test]
    fn test_collect_mean() {
        let data = "
            2026-11-05T14:03:12.481Z INFO  [motor] start speed=0
            2026-11-05T14:03:12.520Z INFO  [motor] set speed=42 current=310
            2026-11-05T14:03:13.410Z INFO  [motor] set speed=55 current=402
        ";
        let out = Stats::collect(
            "some_file",
            1,
            data,
            &Filter {
                min_level: None,
                module: None,
            },
        )
        .to_string();
        assert!(out.contains("speed            3       0      55     32.33"));
    }

    #[test]
    fn test_collect_double_brackets_module() {
        let data = "
            2026-11-05T14:03:12.481Z INFO  [[motor]] start speed=0
        ";
        let out = Stats::collect(
            "some_file",
            1,
            data,
            &Filter {
                min_level: None,
                module: None,
            },
        )
        .to_string();
        assert!(out.contains("[motor]"));
    }

    #[test]
    fn test_collect_nalformed_empty_lines_pass() {
        let data = "
            2026-11-05T14:03:12.481Z INFO  [motor] start speed=0

            
            2026-11-05T14:03:12.501Z DEBUG [imu] sample ax=12 ay=-3 az=1002
        ";
        let stat = Stats::collect(
            "some_file",
            1,
            data,
            &Filter {
                min_level: None,
                module: None,
            },
        );
        assert_eq!(stat.malformed, 0)
    }

    #[test]
    fn stats_format() {
        let data = "
            2026-11-05T14:03:12.481Z INFO  [motor] start speed=0
            2026-11-05T14:03:12.501Z DEBUG [imu] sample ax=12 ay=-3 az=1002
        ";
        let stats = Stats::collect(
            "some_file",
            2,
            data,
            &Filter {
                min_level: None,
                module: None,
            },
        );
        assert_eq!(
            stats.to_string(),
            "File: some_file
Lines: 2 total 2 matched 0 malformed
Time range: 2026-11-05T14:03:12.481Z..2026-11-05T14:03:12.501Z

Levels:
  TRACE    0
  DEBUG    1
  INFO     1
  WARN     0
  ERROR    0

Top modules:
  imu            1
  motor          1

Numeric fields:
  key          count     min     max      mean
  ax               1      12      12     12.00
  ay               1      -3      -3     -3.00
  az               1    1002    1002   1002.00
  speed            1       0       0      0.00

Malformed lines (first 5):
"
        )
    }
}
