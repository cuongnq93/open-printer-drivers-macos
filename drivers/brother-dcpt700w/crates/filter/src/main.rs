#![forbid(unsafe_code)]
use rastertobrt700w::{run, Outcome};
use std::fs::File;
use std::io::{self, BufWriter, Read};
use std::process::ExitCode;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

fn main() -> ExitCode {
    let args: Vec<std::ffi::OsString> = std::env::args_os().collect();
    if !(6..=7).contains(&args.len()) {
        eprintln!("Usage: rastertobrt700w job-id user title copies options [file]");
        return ExitCode::FAILURE;
    }
    let cancel = Arc::new(AtomicBool::new(false));
    if let Err(e) = signal_hook::flag::register(signal_hook::consts::SIGTERM, Arc::clone(&cancel)) {
        eprintln!("WARNING: could not register SIGTERM handler: {e}");
    }
    let input: Box<dyn Read> = match args.get(6) {
        Some(path) => match File::open(path) {
            Ok(f) => Box::new(f),
            Err(e) => {
                eprintln!("ERROR: cannot open {}: {e}", path.to_string_lossy());
                return ExitCode::FAILURE;
            }
        },
        None => Box::new(io::stdin().lock()),
    };
    let output = BufWriter::new(io::stdout().lock());
    match run(input, output, &cancel, &mut io::stderr()) {
        Ok(Outcome::Completed { pages }) => {
            eprintln!("INFO: Processed {pages} pages");
            ExitCode::SUCCESS
        }
        Ok(Outcome::Cancelled { pages }) => {
            eprintln!("INFO: Job cancelled after {pages} pages");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("ERROR: {e}");
            ExitCode::FAILURE
        }
    }
}
