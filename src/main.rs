use std::env;
use std::process::ExitCode;

use bfreq::{format_byte, ByteFrequency};

fn main() -> ExitCode {
    match run(env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(2)
        }
    }
}

fn run(args: Vec<String>) -> Result<(), String> {
    let mut path: Option<String> = None;
    let mut top = 16usize;
    let mut index = 0usize;

    while index < args.len() {
        match args[index].as_str() {
            "-h" | "--help" => {
                print_help();
                return Ok(());
            }
            "--top" => {
                index += 1;
                let raw = args.get(index).ok_or("--top needs a value")?;
                top = raw
                    .parse::<usize>()
                    .map_err(|_| "--top must be a positive integer")?;
                if top == 0 {
                    return Err("--top must be greater than zero".to_string());
                }
            }
            value if value.starts_with('-') => {
                return Err(format!("unknown option: {value}"));
            }
            value => {
                if path.is_some() {
                    return Err("only one input file is accepted".to_string());
                }
                path = Some(value.to_string());
            }
        }
        index += 1;
    }

    let path = path.ok_or("missing input file")?;
    let frequency = ByteFrequency::from_file(&path)
        .map_err(|error| format!("cannot read {path}: {error}"))?;

    println!("file: {path}");
    println!("bytes: {}", frequency.total());
    println!("entropy: {:.6} bits/byte", frequency.entropy());
    println!("distinct: {}", frequency.distinct_count());
    println!("top {}:", top.min(frequency.distinct_count()));

    for row in frequency.top(top) {
        println!(
            "{:>8} {:>12} {:>9.4}%",
            format_byte(row.byte),
            row.count,
            row.probability * 100.0
        );
    }

    Ok(())
}

fn print_help() {
    println!("bfreq - byte frequency table and entropy");
    println!();
    println!("usage: bfreq <file.bin> [--top N]");
    println!();
    println!("options:");
    println!("  --top N   show the N most frequent byte values (default: 16)");
    println!("  -h, --help  show this help text");
}
