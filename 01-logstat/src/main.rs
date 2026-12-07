use std::fs::File;
use std::io::{self, BufReader, Read};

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

    #[arg(short, long, value_enum)]
    level: Option<LogLevel>,

    /// Include only this interested module
    #[arg(short, long)]
    module: Option<String>,
}

fn main() -> std::process::ExitCode {
    let args = Args::parse();
    let mut buf = String::new();
    let input = if args.file.is_empty() || (args.file == "-") {
        io::stdin().read_to_string(&mut buf)
    } else {
        match File::open(&args.file) {
            Ok(file) => {
                let mut br = BufReader::new(file);
                br.read_to_string(&mut buf)
            }
            Err(e) => {
                eprintln!("logstat: {}: {e}", args.file);
                return std::process::ExitCode::FAILURE;
            }
        }
    };
    if input.is_err() {
        return std::process::ExitCode::FAILURE;
    }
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
