//! Command line front end for the wei formatter.

use std::env;
use std::fs;
use std::io::{self, Read};
use std::process::ExitCode;

use wei_core::format::{format_csv, format_wei_with, parse_wei, FormatOptions};

const USAGE: &str = "\
weifmt - render wei amounts as decimal ether

usage:
  weifmt [options] <wei>
  weifmt [options] --csv <path|->

options:
  --decimals N     fractional digits to keep (0..=18, default 18)
  --keep-zeros     do not trim trailing zeros
  --suffix         append a trailing ETH unit
  --csv <path>     batch mode; reads label,wei rows from a file or stdin
  -h, --help       print this help
";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(code) => code,
        Err(failure) => {
            eprintln!("weifmt: {}", failure.message());
            ExitCode::from(failure.code())
        }
    }
}

enum Failure {
    Usage(String),
    Io(String),
    Format(String),
}

impl Failure {
    fn code(&self) -> u8 {
        match self {
            Failure::Usage(_) => 2,
            Failure::Io(_) => 1,
            Failure::Format(_) => 3,
        }
    }

    fn message(&self) -> &str {
        match self {
            Failure::Usage(message) | Failure::Io(message) | Failure::Format(message) => message,
        }
    }
}

fn run(args: &[String]) -> Result<ExitCode, Failure> {
    let mut options = FormatOptions::default();
    let mut csv_path: Option<String> = None;
    let mut positional: Option<String> = None;
    let mut index = 0;

    while index < args.len() {
        let arg = args[index].as_str();
        match arg {
            "-h" | "--help" => {
                print!("{USAGE}");
                return Ok(ExitCode::SUCCESS);
            }
            "--keep-zeros" => options = options.keep_zeros(),
            "--suffix" => options = options.with_suffix(),
            "--decimals" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| Failure::Usage("--decimals needs a value".to_string()))?;
                let parsed: u32 = value
                    .parse()
                    .map_err(|_| Failure::Usage(format!("bad precision: {value}")))?;
                options = options.with_decimals(parsed);
            }
            "--csv" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| Failure::Usage("--csv needs a path".to_string()))?;
                csv_path = Some(value.clone());
            }
            other if other.starts_with('-') && other.len() > 1 => {
                return Err(Failure::Usage(format!("unknown flag: {other}")));
            }
            other => {
                if positional.replace(other.to_string()).is_some() {
                    return Err(Failure::Usage("expected a single wei amount".to_string()));
                }
            }
        }
        index += 1;
    }

    if let Some(path) = csv_path {
        let text = if path == "-" {
            let mut buffer = String::new();
            io::stdin()
                .read_to_string(&mut buffer)
                .map_err(|err| Failure::Io(err.to_string()))?;
            buffer
        } else {
            fs::read_to_string(&path).map_err(|err| Failure::Io(format!("{path}: {err}")))?
        };
        let rendered = format_csv(&text, options).map_err(|err| Failure::Format(err.to_string()))?;
        print!("{rendered}");
        return Ok(ExitCode::SUCCESS);
    }

    let raw = positional.ok_or_else(|| Failure::Usage("missing wei amount".to_string()))?;
    let amount = parse_wei(&raw).map_err(|err| Failure::Format(err.to_string()))?;
    let rendered =
        format_wei_with(amount, options).map_err(|err| Failure::Format(err.to_string()))?;
    println!("{rendered}");
    Ok(ExitCode::SUCCESS)
}
