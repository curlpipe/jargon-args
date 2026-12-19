use jargon_args_ng::*;

fn main() -> Result<(), Error> {
    let mut j: Jargon = Jargon::from_env()?;
    let name_key: Key = "--name".into();

    match j.option_arg::<String, Key>(name_key.clone())? {
        Some(n) => println!("Your name: {}", n),
        None => eprintln!("Missing argument: {}", name_key),
    }
    Ok(())
}
