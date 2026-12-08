//! Command line front end for the streaming SHA-256 hasher.

use std::env;
use std::fs::File;
use std::io::{self, BufReader};
use std::process::ExitCode;

use sha256stream::sha256::to_hex;
use sha256stream::{hash_reader, DEFAULT_CHUNK, MAX_CHUNK};

const USAGE: &str = "\
usage: sha256-stream [--chunk BYTES] [FILE ...]

Hash each FILE with SHA-256, or standard input when no FILE is given.
Pass - as a FILE to read standard input explicitly.

Options:
  --chunk BYTES  read size between 1 and 16777216 (default 65536)
  -h, --help     print this message
";

struct Options {
    chunk: usize,
    files: Vec<String>,
}

enum Parsed {
    Run(Options),
    Help,
}

fn parse_args(args: impl Iterator<Item = String>) -> Result<Parsed, String> {
    let mut chunk = DEFAULT_CHUNK;
    let mut files = Vec::new();
    let mut args = args;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => return Ok(Parsed::Help),
            "--chunk" => {
                let raw = args.next().ok_or("--chunk needs a value")?;
                let value: usize = raw
                    .parse()
                    .map_err(|_| format!("not a chunk size: {}", raw))?;
                if value == 0 || value > MAX_CHUNK {
                    return Err(format!("chunk must be between 1 and {}", MAX_CHUNK));
                }
                chunk = value;
            }
            other if other.starts_with("--") => {
                return Err(format!("unknown option: {}", other));
            }
            other => files.push(other.to_string()),
        }
    }

    Ok(Parsed::Run(Options { chunk, files }))
}

fn hash_target(target: &str, chunk: usize) -> io::Result<String> {
    if target == "-" {
        let stdin = io::stdin();
        let digest = hash_reader(stdin.lock(), chunk)?;
        return Ok(to_hex(&digest));
    }
    let file = File::open(target)?;
    let digest = hash_reader(BufReader::new(file), chunk)?;
    Ok(to_hex(&digest))
}

fn main() -> ExitCode {
    let parsed = match parse_args(env::args().skip(1)) {
        Ok(parsed) => parsed,
        Err(message) => {
            eprintln!("error: {}", message);
            return ExitCode::from(2);
        }
    };

    let options = match parsed {
        Parsed::Help => {
            print!("{}", USAGE);
            return ExitCode::SUCCESS;
        }
        Parsed::Run(options) => options,
    };

    if options.files.is_empty() {
        match hash_target("-", options.chunk) {
            Ok(hex) => println!("{}  -", hex),
            Err(error) => {
                eprintln!("error: -: {}", error);
                return ExitCode::FAILURE;
            }
        }
        return ExitCode::SUCCESS;
    }

    let mut status = ExitCode::SUCCESS;
    for target in &options.files {
        match hash_target(target, options.chunk) {
            Ok(hex) => println!("{}  {}", hex, target),
            Err(error) => {
                eprintln!("error: {}: {}", target, error);
                status = ExitCode::FAILURE;
            }
        }
    }
    status
}
