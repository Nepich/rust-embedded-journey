#[cfg(test)]
mod tests {
    use std::{os::linux::raw::stat, process::Command};
    use logstat::stats::{Filter, Stats};

    const SAMPLE: &str = include_str!("data/sample.log");
    
    #[test]
    fn missing_file_exits_with_1_and_reports_to_stderr() {
        let out = Command::new(env!("CARGO_BIN_EXE_logstat"))
            .arg("no/such/file.log")
            .output()
            .expect("binary should run"); // в тестах expect/unwrap допустимы

        assert_eq!(out.status.code(), Some(1));
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(stderr.contains("no/such/file.log"));
    }

    #[test]
    fn bad_level_flag_is_usage_error() {
        let out = Command::new(env!("CARGO_BIN_EXE_logstat"))
            .args(["tests/data/sample.log", "--level", "fatal"])
            .output()
            .expect("binary should run");

        assert_eq!(out.status.code(), Some(2)); // clap
    }

    #[test]
    fn check_nums() {
        let lines = "2026-11-05T14:03:12.481Z INFO  [motor] start speed=0
        2026-11-05T14:03:12.501Z DEBUG [imu] sample ax=12 ay=-3 az=1002
        2026-11-05T14:03:12.520Z INFO  [motor] set speed=42 current=310
        2026-11-05T14:03:13.002Z WARN  [battery] low voltage_mv=6810
        2026-11-05T14:03:13.400Z ERROR [i2c] nack addr=104
        2026-11-05T14:03:13.410Z INFO  [motor] set speed=55 current=402
        2026-11-05T14:03:13.411Z FATAL [motor] boom
        garbage line without structure
        2026-11-05T14:03:14.000Z INFO motor no brackets
        2026-11-05T14:03:14.100Z INFO  [] empty module";
        let stats = Stats::collect(SAMPLE, 5, lines, &Filter{min_level: None, module: None});
        assert_eq!(stats.total(), 10);
        assert_eq!(stats.parsed(), 6);
        assert_eq!(stats.malformed(), 4)
    }
}
