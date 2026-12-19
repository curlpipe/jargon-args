use crate::{Error, Key};
use std::str::FromStr;

/// # Jargon
///
/// This is the main struct in this crate. This is what is used to handle arguments,
/// and get arguments' values.
///
/// # Example
///
/// ```
/// use jargon_args_ng::Jargon;
/// let mut jargon: Jargon = Jargon::from_env()?;
///
/// if jargon.contains(["-h", "--help"]) {
///     println!("help text");
///     std::process::exit(0);
/// }
///
/// // ...
/// # Ok::<(), jargon_args_ng::Error>(())
/// ```
#[derive(Debug, Clone, Ord, PartialOrd, Eq, PartialEq)]
pub struct Jargon(pub(crate) Vec<Option<String>>);

impl Jargon {
    /// Extracts a program's arguments from the environment.
    /// Returns an error if an argument contains invalid Unicode.
    pub fn from_env() -> Result<Self, Error> {
        std::env::args_os()
            .enumerate()
            .map(|(i, arg)| {
                arg.into_string()
                    .map(Some)
                    .map_err(|_| Error::Other(format!("Argument {i} is not valid Unicode")))
            })
            .collect::<Result<_, _>>()
            .map(Self)
    }

    /// Places provided vector into Jargon. Please have the program's name or subcommand's name at
    /// index `0`. 0 is always ignored.
    pub fn from_vec<T: ToString>(v: Vec<T>) -> Self {
        Self(v.iter().map(|arg| Some(arg.to_string())).collect())
    }

    // Consumed arguments leave empty slots so values must be adjacent in argv.
    fn matches<'a>(&'a self, key: &'a Key) -> impl Iterator<Item = usize> + 'a {
        self.0
            .iter()
            .enumerate()
            .skip(1)
            .take_while(|(_, arg)| arg.as_deref() != Some("--"))
            .filter_map(move |(i, arg)| key.matches(arg.as_deref()?).then_some(i))
    }

    /// Checks if provided key is given in arguments. Removes all occurrences
    /// before the first `--`, so repeated flags have the same effect as one.
    pub fn contains<K: Into<Key>>(&mut self, key: K) -> bool {
        let key = key.into();
        let mut found = false;
        for slot in self.0.iter_mut().skip(1) {
            if slot.as_deref() == Some("--") {
                break;
            }
            if slot.as_deref().is_some_and(|arg| key.matches(arg)) {
                *slot = None;
                found = true;
            }
        }
        found
    }

    #[cfg(feature = "no_mut")]
    /// Checks if provided key is given in arguments. Does not remove it.
    pub fn contains_nomut<K: Into<Key>>(&self, key: K) -> bool {
        self.matches(&key.into()).next().is_some()
    }

    fn command_args(&self, key: &Key) -> Option<Vec<String>> {
        if !key.is_sub() {
            return None;
        }
        let i = self.matches(key).next()?;
        Some(self.0[i..].iter().flatten().cloned().collect())
    }

    /// Runs function that does not return a value if specified key exists.
    /// Passes the subcommand name and all following arguments to the function.
    pub fn on_subcommand<K: Into<Key>, F: FnMut(Vec<String>)>(&mut self, key: K, mut f: F) {
        if let Some(args) = self.subcommand(key) {
            f(args)
        }
    }

    /// Runs function that returns `Option<T>` if specified key exists.
    /// Passes the subcommand name and all following arguments to the function.
    pub fn opt_on_subcommand<K: Into<Key>, F: FnMut(Vec<String>) -> Option<T>, T>(
        &mut self,
        key: K,
        f: F,
    ) -> Option<T> {
        self.subcommand(key).and_then(f)
    }

    /// Runs function that returns `Result<T, jargon_args_ng::Error>` if specified key exists.
    /// Passes the subcommand name and all following arguments to the function.
    pub fn res_on_subcommand<K: Into<Key>, F: FnMut(Vec<String>) -> Result<T, Error>, T>(
        &mut self,
        key: K,
        f: F,
    ) -> Result<T, Error> {
        let key = key.into();
        self.command_args(&key)
            .ok_or(Error::MissingArg(key))
            .and_then(f)
    }

    /// Checks if the key exists and returns it and all following arguments in
    /// `Some(Vec<String>)` without modifying your Jargon variable.
    /// Returns `None` if the key isn't in the arguments.
    pub fn subcommand<K: Into<Key>>(&mut self, key: K) -> Option<Vec<String>> {
        self.command_args(&key.into())
    }

    #[cfg(feature = "no_mut")]
    /// Checks if the key exists and returns it and all following arguments in
    /// `Some(Vec<String>)` without modifying your Jargon variable.
    /// Returns `None` if the key isn't in the arguments.
    pub fn subcommand_nomut<K: Into<Key>>(&self, key: K) -> Option<Vec<String>> {
        self.command_args(&key.into())
    }

    /// Checks for the provided key in the arguments, removes it and its value,
    /// and returns the parsed value in `Ok(Some(T))`.
    /// An absent key returns `Ok(None)`. Duplicate keys (including aliases) and
    /// missing or invalid values return an error without consuming arguments.
    /// The value must immediately follow the key in the original command line.
    pub fn option_arg<T: FromStr, K: Into<Key>>(&mut self, key: K) -> Result<Option<T>, Error> {
        let key = key.into();
        self.unique_index(&key)?
            .map(|i| {
                self.take_value(i, &key).map_err(|reason| {
                    Error::Other(format!(
                        "{reason} for '{}'",
                        self.0[i].as_deref().unwrap_or_default()
                    ))
                })
            })
            .transpose()
    }

    fn unique_index(&self, key: &Key) -> Result<Option<usize>, Error> {
        let mut indices = self.matches(key);
        let first = indices.next();
        if indices.next().is_some() {
            return Err(Error::Other(format!("Duplicate option '{key}'")));
        }
        Ok(first)
    }

    fn take_value<T: FromStr>(&mut self, i: usize, key: &Key) -> Result<T, &'static str> {
        let value = self
            .0
            .get(i + 1)
            .and_then(Option::as_ref)
            .filter(|s| !s.is_empty() && *s != "--" && !s.starts_with(key.char()))
            .ok_or("Missing value")?;
        let parsed = value.parse().map_err(|_| "Invalid value")?;
        self.0[i] = None;
        self.0[i + 1] = None;
        Ok(parsed)
    }

    /// Checks for the provided key in the arguments, removes it and its value,
    /// and returns the parsed value in `Ok(T)`.
    /// Returns `Err(Error::MissingArg)` if the key or a valid value is missing.
    /// Duplicate keys are rejected, as in [Self::option_arg].
    pub fn result_arg<T: FromStr, K: Into<Key>>(&mut self, key: K) -> Result<T, Error> {
        let key = key.into();
        self.unique_index(&key)?
            .and_then(|i| self.take_value(i, &key).ok())
            .ok_or(Error::MissingArg(key))
    }

    /// Returns the next argument as `Some(T)`, or `None` if there are no more
    /// arguments. Empty or unparseable arguments return `None` and remain in place.
    pub fn opt_next<T: FromStr>(&mut self) -> Option<T> {
        // Keep the marker in place so later lookups still respect it.
        let mut slots = self.0.iter_mut().skip(1).filter(|slot| slot.is_some());
        let mut slot = slots.next()?;
        if slot.as_deref() == Some("--") {
            slot = slots.next()?;
        }
        let value = slot.as_ref().filter(|s| !s.is_empty())?.parse().ok()?;
        *slot = None;
        Some(value)
    }

    /// Drops your jargon instance and returns all remaining arguments.
    /// The first `--` ends option parsing and is removed. Later arguments are literal.
    /// Empty arguments are always errors. Before the marker, unrecognized switches
    /// are errors too, except for a lone `-`.
    pub fn finish(self) -> Result<Vec<String>, Error> {
        let mut literal = false;
        let mut args = Vec::with_capacity(self.0.len().saturating_sub(1));
        for arg in self.0.into_iter().skip(1).flatten() {
            if !literal && arg == "--" {
                literal = true;
                continue;
            }
            if !literal && arg.starts_with('-') && arg != "-" {
                return Err(Error::Other(format!(
                    "Unrecognized option '{arg}'. Use '--' before a literal path."
                )));
            }
            if arg.is_empty() {
                return Err(Error::Other(format!(
                    "Missing value for positional argument {}",
                    args.len() + 1
                )));
            }
            args.push(arg);
        }
        Ok(args)
    }
}
