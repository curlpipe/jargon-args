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

## Parsing behaviour

- Index zero is the program name. Searches and `opt_next` skip it.
- A pair such as `["+v", "++verbose"]` requires a short and a long key
  with the same prefix. Invalid pairs panic when constructed.
- `option_arg` and `result_arg` consume a key and value only on success.
  An empty value, a value starting with the key prefix, or a failed conversion
  returns `None` or `Error::MissingArg`. Check for a remaining key to
  distinguish a malformed optional argument from an absent one.
- `subcommand` copies the matched name and following arguments for a nested parser.
  The parent keeps its arguments.
- `finish()?` rejects empty strings but accepts zero remaining arguments.

## Migration from jargon-args 0.2.x

Switch the Cargo dependency from `jargon-args` to `jargon-args-ng` and
change Rust imports from `jargon_args` to `jargon_args_ng`.

| Previous call | New call | Error condition |
| --- | --- | --- |
| `Jargon::from_env()` or `Jargon::try_from_env()?` | `Jargon::from_env()?` | An argument contains invalid Unicode |
| `args.finish()` or `args.try_finish()?` | `args.finish()?` | A remaining argument is an empty string |

Both methods now return `Result`. Return `Result<(), jargon_args_ng::Error>`
from your handler to use `?` as shown above. For a custom diagnostic and exit
code, see the [paths example](examples/paths.rs). The separate `try_` methods
have been removed. If empty strings are meaningful to your application,
handle them before passing arguments to Jargon.

`from_vec` still takes the program name at index zero and returns `Jargon`
directly. Remove any extra `opt_next` call used to skip the program name.
Failed conversions leave the input intact, so handle the failure before
retrying. Subcommand callbacks now receive only the matched name and its
following arguments.
