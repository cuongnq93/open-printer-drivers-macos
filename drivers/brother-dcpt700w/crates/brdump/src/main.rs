#![forbid(unsafe_code)]
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

fn usage() -> ExitCode {
    eprintln!(
        "usage: brdump <file.prn> [--pgm <dir>]\n       brdump --reencode <in.prn> <out.prn>"
    );
    ExitCode::from(2)
}

fn load(path: &str) -> Result<dcpt700w_protocol::DecodedJob, String> {
    let data = fs::read(path).map_err(|e| format!("{path}: {e}"))?;
    dcpt700w_protocol::decode(&data).map_err(|e| format!("{path}: {e}"))
}

fn run(args: &[String]) -> Result<(), String> {
    if args.first().map(String::as_str) == Some("--reencode") {
        let [_, input, output] = args else {
            return Err("missing argument".into());
        };
        let bytes = brdump::reencode(&load(input)?).map_err(|e| e.to_string())?;
        fs::write(output, bytes).map_err(|e| format!("{output}: {e}"))?;
        return Ok(());
    }
    let job = load(&args[0])?;
    print!("{}", brdump::summarize(&job));
    if args.get(1).map(String::as_str) == Some("--pgm") {
        let dir = PathBuf::from(args.get(2).ok_or("missing directory for --pgm")?);
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        for (i, page) in job.pages.iter().enumerate() {
            for (q, name) in brdump::PLANE_NAMES.iter().enumerate() {
                if page.planes[q].iter().all(Option::is_none) {
                    continue;
                }
                let path = dir.join(format!("page{}-{name}.pgm", i + 1));
                let mut file =
                    std::io::BufWriter::new(fs::File::create(&path).map_err(|e| e.to_string())?);
                brdump::write_pgm(&mut file, page, q).map_err(|e| e.to_string())?;
                println!("wrote {}", path.display());
            }
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        return usage();
    }
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("brdump: {e}");
            ExitCode::FAILURE
        }
    }
}
