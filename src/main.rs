//! Command line front end for the text histogram builder.

use std::env;
use std::fs;
use std::process::ExitCode;

use histogram_core::{parse_values, render, Histogram, DEFAULT_BINS};

const USAGE: &str = "\
hist - build a text histogram from numeric input

Usage:
  hist <FILE> [--bins N] [--width W] [--bar-width N]

Options:
  --bins N        bucket count, 1..=200 (default 10)
  --width W       fixed bucket width instead of an even split
  --bar-width N   character width of the longest bar (default 40)
  -h, --help      print this message
";

struct Options {
    path: String,
    bins: usize,
    width: Option<f64>,
    bar_width: usize,
}

fn parse_args(args: &[String]) -> Result<Option<Options>, String> {
    let mut path: Option<String> = None;
    let mut bins = DEFAULT_BINS;
    let mut width = None;
    let mut bar_width = 40;
    let mut index = 0;

    while index < args.len() {
        let arg = args[index].as_str();
        match arg {
            "-h" | "--help" => return Ok(None),
            "--bins" => {
                index += 1;
                let raw = args.get(index).ok_or("--bins needs a value")?;
                bins = raw
                    .parse::<usize>()
                    .map_err(|_| format!("bad --bins value: {raw}"))?;
            }
            "--width" => {
                index += 1;
                let raw = args.get(index).ok_or("--width needs a value")?;
                width = Some(
                    raw.parse::<f64>()
                        .map_err(|_| format!("bad --width value: {raw}"))?,
                );
            }
            "--bar-width" => {
                index += 1;
                let raw = args.get(index).ok_or("--bar-width needs a value")?;
                bar_width = raw
                    .parse::<usize>()
                    .map_err(|_| format!("bad --bar-width value: {raw}"))?;
            }
            other if other.starts_with('-') => return Err(format!("unknown flag: {other}")),
            other => {
                if path.is_some() {
                    return Err(format!("unexpected extra argument: {other}"));
                }
                path = Some(other.to_string());
            }
        }
        index += 1;
    }

    let path = path.ok_or("missing input file")?;
    if bar_width == 0 || bar_width > 200 {
        return Err("bar width must be 1..=200".to_string());
    }

    Ok(Some(Options {
        path,
        bins,
        width,
        bar_width,
    }))
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let options = match parse_args(&args) {
        Ok(Some(options)) => options,
        Ok(None) => {
            print!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        Err(message) => {
            eprintln!("error: {message}");
            eprint!("{USAGE}");
            return ExitCode::from(2);
        }
    };

    let text = match fs::read_to_string(&options.path) {
        Ok(text) => text,
        Err(err) => {
            eprintln!("error: cannot read {}: {err}", options.path);
            return ExitCode::from(1);
        }
    };

    let values = match parse_values(&text) {
        Ok(values) => values,
        Err(err) => {
            eprintln!("error: {err}");
            return ExitCode::from(1);
        }
    };

    let hist = match Histogram::build(&values, options.bins, options.width) {
        Ok(hist) => hist,
        Err(err) => {
            eprintln!("error: {err}");
            return ExitCode::from(2);
        }
    };

    print!("{}", render(&hist, options.bar_width));
    println!("samples: {}  min: {}  max: {}", hist.total, hist.min, hist.max);
    ExitCode::SUCCESS
}
