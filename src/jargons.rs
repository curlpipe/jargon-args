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
pub struct Jargon(pub(crate) Vec<String>);

impl Jargon {
    /// Extracts a program's arguments from the environment.
    /// Returns an error if an argument contains invalid Unicode.
    pub fn from_env() -> Result<Self, Error> {
        std::env::args_os()
            .enumerate()
            .map(|(i, arg)| {
                arg.into_string()
                    .map_err(|_| Error::Other(format!("Argument {i} is not valid Unicode")))
            })
            .collect::<Result<_, _>>()
            .map(Self)
    }

    /// Places provided vector into Jargon. Please have the program's name or subcommand's name at
    /// index `0`. 0 is always ignored.
    pub fn from_vec<T: ToString>(v: Vec<T>) -> Self {
        Self(v.iter().map(ToString::to_string).collect())
    }

    fn find(&self, key: &Key) -> Option<usize> {
        self.0
            .iter()
            .enumerate()
            .skip(1)
            .take_while(|(_, arg)| *arg != "--")
            .find(|(_, arg)| key.matches(arg))
            .map(|(i, _)| i)
    }

    /// Checks if provided key is given in arguments. Removes it.
    pub fn contains<K: Into<Key>>(&mut self, key: K) -> bool {
        let Some(i) = self.find(&key.into()) else {
            return false;
        };
        self.0.remove(i);
        true
    }

    #[cfg(feature = "no_mut")]
    /// Checks if provided key is given in arguments. Does not remove it.
    pub fn contains_nomut<K: Into<Key>>(&self, key: K) -> bool {
        self.find(&key.into()).is_some()
    }

    fn command_args(&self, key: &Key) -> Option<Vec<String>> {
        if !key.is_sub() {
            return None;
        }
        let i = self.find(key)?;
        Some(self.0[i..].to_vec())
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
    /// An absent key returns `Ok(None)`. A missing or invalid value returns an
    /// error and leaves the arguments intact.
    pub fn option_arg<T: FromStr, K: Into<Key>>(&mut self, key: K) -> Result<Option<T>, Error> {
        let key = key.into();
        self.find(&key)
            .map(|i| {
                self.take_value(i, &key)
                    .map_err(|reason| Error::Other(format!("{reason} for '{}'", self.0[i])))
            })
            .transpose()
    }

    fn take_value<T: FromStr>(&mut self, i: usize, key: &Key) -> Result<T, &'static str> {
        let value = self
            .0
            .get(i + 1)
            .filter(|s| !s.is_empty() && *s != "--" && !s.starts_with(key.char()))
            .ok_or("Missing value")?;
        let parsed = value.parse().map_err(|_| "Invalid value")?;
        self.0.drain(i..=i + 1);
        Ok(parsed)
    }

    /// Checks for the provided key in the arguments, removes it and its value,
    /// and returns the parsed value in `Ok(T)`.
    /// Returns `Err(Error::MissingArg)` if the key or a valid value is missing.
    pub fn result_arg<T: FromStr, K: Into<Key>>(&mut self, key: K) -> Result<T, Error> {
        let key = key.into();
        self.find(&key)
            .and_then(|i| self.take_value(i, &key).ok())
            .ok_or(Error::MissingArg(key))
    }

    /// Returns the next argument as `Some(T)`, or `None` if there are no more
    /// arguments. Empty or unparseable arguments return `None` and remain in place.
    pub fn opt_next<T: FromStr>(&mut self) -> Option<T> {
        // Keep the marker in place so later lookups still respect it.
        let i = if self.0.get(1)? == "--" { 2 } else { 1 };
        let value = self.0.get(i).filter(|s| !s.is_empty())?.parse().ok()?;
        self.0.remove(i);
        Some(value)
    }

    /// Drops your jargon instance and returns all remaining arguments.
    /// The first `--` ends option parsing and is removed. Later arguments are literal.
    /// Empty arguments are always errors. Before the marker, unrecognized switches
    /// are errors too, except for a lone `-`.
    pub fn finish(mut self) -> Result<Vec<String>, Error> {
        let mut separator = None;
        for (i, arg) in self.0.iter().enumerate().skip(1) {
            if separator.is_none() && arg == "--" {
                separator = Some(i);
                continue;
            }
            if separator.is_none() && arg.starts_with('-') && arg != "-" {
                return Err(Error::Other(format!(
                    "Unrecognized option '{arg}'. Use '--' before a literal path."
                )));
            }
            if arg.is_empty() {
                let position = i - usize::from(separator.is_some());
                return Err(Error::Other(format!(
                    "Missing value for positional argument {position}"
                )));
            }
        }
        if let Some(i) = separator {
            self.0.remove(i);
        }
        if !self.0.is_empty() {
            self.0.remove(0);
        }
        Ok(self.0)
    }
}
