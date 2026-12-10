use std::io::{self, Read};

use clap::Parser;
use logstat::parse::LogLevel;
use logstat::stats::{Filter, Stats};

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Input file path or - for stdin
    file: String,

    /// Number of top modules
    #[arg(short, long, default_value_t = 5)]
    top: u32,

    /// Include only this level and above
    #[arg(short, long, value_enum, ignore_case = true)]
    level: Option<LogLevel>,

    /// Include only this interested module
    #[arg(short, long)]
    module: Option<String>,
}

fn main() -> std::process::ExitCode {
    let args = Args::parse();
    let input = if args.file == "-" {
        let mut buf = String::new();
        io::stdin().read_to_string(&mut buf).map(|_| buf)
    } else {
        std::fs::read_to_string(&args.file)
    };
    let buf = match input {
        Ok(s) => s,
        Err(e) => {
            eprintln!("logstat: {}: {e}", args.file);
            return std::process::ExitCode::FAILURE;
        }
    };
    let stats = Stats::collect(
        &args.file,
        args.top,
        &buf,
        &Filter {
            min_level: args.level,
            module: args.module.as_deref(),
        },
    );
    println!("{stats}");
    std::process::ExitCode::SUCCESS
}
