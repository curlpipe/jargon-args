# Jargon Args NG

Jargon is a simple command line handler for Rust. Using a similar architecture to
[pico-args](https://github.com/RazrFalcon/pico-args), but *working* to be cleaner
and have more options — while being usable, unlike [clap](https://github.com/clap-rs/clap).

Jargon is aimed to create the least amount of handler code in a program but giving options
to handle any type of argument, including ones that don't start with `-` & subcommands.

> Jargon Args NG continues the work of Avery Murray (caverym), the original author of Jargon.

## Examples

See [examples](examples/)

Add `jargon-args-ng` as a dependency and import it as `jargon_args_ng`.

```rust
use jargon_args_ng::{Error, Jargon};

fn main() -> Result<(), Error> {
    let mut args = Jargon::from_env()?;
    let verbose = args.contains(["-v", "--verbose"]);
    for path in args.finish()? {
        if verbose {
            println!("Opening {path}");
        }
    }
    Ok(())
}
```

## Migration

- Rename the dependency to `jargon-args-ng` and imports to `jargon_args_ng`.
- In 0.3.0, `from_env()` and `finish()` now return `Result`. Use `Jargon::from_env()?` and `args.finish()?`.
- In 0.4.0, `option_arg()` returns `Result<Option<T>, Error>`. Use `args.option_arg("-f")?` to report missing or invalid values.
