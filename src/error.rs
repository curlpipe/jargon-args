use crate::Key;
use std::fmt::{Display, Formatter};

/// # Error
///
/// This enum currently contains two variants, MissingArg and Other.
///
/// ## MissingArg(Key)
///
/// This variant is used internally by Jargon to warn when a required argument
/// or its value is missing or cannot be parsed.
///
/// ## Other(String)
///
/// This variant carries an error message, for example when an argument contains invalid Unicode or a positional argument is empty.
#[derive(Debug, Eq, PartialEq)]
pub enum Error {
    /// # MissingArg(Key)
    ///
    /// This variant is used internally by Jargon to warn when a required argument
    /// or its value is missing or cannot be parsed.
    MissingArg(Key),

    /// # Other(String)
    ///
    /// This variant carries an error message, for example when an argument contains invalid Unicode or a positional argument is empty.
    Other(String),
}

impl std::error::Error for Error {}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::MissingArg(k) => write!(f, "Missing argument: '{k}'"),
            Error::Other(e) => f.write_str(e),
        }
    }
}
