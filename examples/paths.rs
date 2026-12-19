use jargon_args_ng::{Error, Jargon};
use std::process::ExitCode;

fn run() -> Result<(), Error> {
    let mut args = Jargon::from_env()?;
    let key = ["-f", "--format"];
    if let Some(format) = args.option_arg::<String, _>(key) {
        println!("Format: {format}");
    } else if args.contains(key) {
        return Err(Error::MissingArg(key.into()));
    }
    for path in args.finish()? {
        println!("{path}");
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("{err}");
            ExitCode::from(2)
        }
    }
}
