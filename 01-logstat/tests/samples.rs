#[cfg(test)]
mod tests {
    use logstat::stats::{Filter, Stats};
    use std::process::Command;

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
        let stats = Stats::collect(
            "data/sample.log",
            5,
            SAMPLE,
            &Filter {
                min_level: None,
                module: None,
            },
        );
        assert_eq!(stats.total(), 30);
        assert_eq!(stats.parsed(), 26);
        assert_eq!(stats.malformed(), 4)
    }
}
