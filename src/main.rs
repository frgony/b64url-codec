use std::env;
use std::io::{self, Read, Write};
use std::process::ExitCode;

use b64url::{decode, decode_any, encode};

fn main() -> ExitCode {
    match run(env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}

fn run(args: Vec<String>) -> Result<(), String> {
    if args.is_empty() {
        return Err(usage());
    }
    let command = args[0].as_str();
    let mut url_safe = false;
    let mut to_url_safe = false;
    let mut parts = Vec::new();
    for arg in &args[1..] {
        match arg.as_str() {
            "--url-safe" => url_safe = true,
            "--to-url-safe" => to_url_safe = true,
            "-h" | "--help" => return Err(usage()),
            other if other.starts_with("--") => {
                return Err(format!("unknown flag: {other}"));
            }
            other => parts.push(other.to_string()),
        }
    }
    let input = if parts.is_empty() {
        let mut buffer = String::new();
        io::stdin()
            .read_to_string(&mut buffer)
            .map_err(|err| err.to_string())?;
        buffer.trim_end_matches(&['\n', '\r'][..]).to_string()
    } else {
        parts.join(" ")
    };
    match command {
        "encode" => {
            println!("{}", encode(input.as_bytes(), url_safe));
            Ok(())
        }
        "decode" => {
            let bytes = decode(&input, url_safe).map_err(|err| err.to_string())?;
            io::stdout()
                .write_all(&bytes)
                .map_err(|err| err.to_string())?;
            Ok(())
        }
        "convert" => {
            let bytes = decode_any(&input).map_err(|err| err.to_string())?;
            println!("{}", encode(&bytes, to_url_safe));
            Ok(())
        }
        _ => Err(usage()),
    }
}

fn usage() -> String {
    "usage: b64url encode [--url-safe] [text]\n       b64url decode [--url-safe] [base64]\n       b64url convert [--to-url-safe] [base64]".to_string()
}
