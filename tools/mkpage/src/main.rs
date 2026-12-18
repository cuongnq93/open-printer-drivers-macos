#![forbid(unsafe_code)]
use mkpage::{write_ppm, Pattern};
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("--list") {
        for p in Pattern::ALL {
            println!("{}", p.name());
        }
        return ExitCode::SUCCESS;
    }
    if args.len() != 4 {
        eprintln!("usage: mkpage --list | mkpage <pattern> <width> <height> <out.ppm|->");
        return ExitCode::from(2);
    }
    let Some(p) = Pattern::from_name(&args[0]) else {
        eprintln!("mkpage: invalid pattern: {}", args[0]);
        return ExitCode::from(2);
    };
    let (Ok(w), Ok(h)) = (args[1].parse::<u32>(), args[2].parse::<u32>()) else {
        eprintln!("mkpage: width/height must be positive integers");
        return ExitCode::from(2);
    };
    let result = if args[3] == "-" {
        let mut out = BufWriter::new(io::stdout().lock());
        write_ppm(&mut out, p, w, h).and_then(|_| out.flush())
    } else {
        File::create(&args[3]).and_then(|f| {
            let mut out = BufWriter::new(f);
            write_ppm(&mut out, p, w, h).and_then(|_| out.flush())
        })
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("mkpage: {e}");
            ExitCode::FAILURE
        }
    }
}
