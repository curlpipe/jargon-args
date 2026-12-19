use std::fmt::Formatter;

/// # Key
///
/// This is the Key enum that represents processable arguments. This has four variants.
///
/// ## Dual
///
/// Key::Dual represents ONLY Key::Long and Key::Short in one, they both must start with the same character.
///
/// ```
/// let key: jargon_args_ng::Key = ["-a", "--all"].into();
/// assert!(key.is_dual())
/// ```
///
/// ## Long
///
/// Key::Long represents a full name argument like `--all`.
///
/// ```
/// let key: jargon_args_ng::Key = "--all".into();
/// assert!(key.is_long())
/// ```
///
/// ## Short
///
/// Key::Short represents a single letter argument like `-a`.
///
/// ```
/// let key: jargon_args_ng::Key = "-a".into();
/// assert!(key.is_short())
/// ```
///
/// ## sub
///
/// Key::Sub represents a subcommand argument, or a positional token without a key prefix.
///
/// ```
/// let key: jargon_args_ng::Key = "list".into();
/// assert!(key.is_sub())
/// ```
#[derive(Debug, Ord, PartialOrd, Eq, PartialEq, Clone)]
pub enum Key {
    /// # Dual
    ///
    /// Key::Dual represents ONLY Key::Long and Key::Short in one, they both must start with the same character.
    ///
    /// ```
    /// let key: jargon_args_ng::Key = ["-a", "--all"].into();
    /// assert!(key.is_dual())
    /// ```
    Dual {
        /// The character at the beginning of each argument.
        char: char,
        /// The single character for the short argument.
        s_txt: char,
        /// The word for the long argument.
        l_txt: String,
    },

    /// # Long
    ///
    /// Key::Long represents a full name argument like `--all`.
    ///
    /// ```
    /// let key: jargon_args_ng::Key = "--all".into();
    /// assert!(key.is_long())
    /// ```
    Long {
        /// The character at the beginning of the argument.
        char: char,
        /// The word for the argument.
        txt: String,
    },

    /// # Short
    ///
    /// Key::Short represents a single letter argument like `-a`.
    ///
    /// ```
    /// let key: jargon_args_ng::Key = "-a".into();
    /// assert!(key.is_short())
    /// ```
    Short {
        /// The character at the beginning of the argument.
        char: char,
        /// The character for the argument.
        txt: char,
    },

    /// # sub
    ///
    /// Key::Sub represents a subcommand argument, or a positional token without a key prefix.
    ///
    /// ```
    /// let key: jargon_args_ng::Key = "list".into();
    /// assert!(key.is_sub())
    /// ```
    Sub {
        /// The word for the subcommand.
        txt: String,
    },
}

impl Key {
    /// Return the char at the beginning of each argument, Key::sub returns `\0`.
    pub fn char(&self) -> char {
        match self {
            Key::Dual { char: c, .. } => *c,
            Key::Long { char: c, .. } => *c,
            Key::Short { char: c, .. } => *c,
            Key::Sub { .. } => '\0',
        }
    }

    /// Returns only the text of each argument as String. `--all` is `all`.
    pub fn text(&self) -> String {
        match self {
            Key::Dual { l_txt: txt, .. } => txt.clone(),
            Key::Long { txt, .. } => txt.clone(),
            Key::Short { txt, .. } => txt.to_string(),
            Key::Sub { txt, .. } => txt.clone(),
        }
    }

    /// Returns true if Key is Key::Dual.
    pub fn is_dual(&self) -> bool {
        matches!(self, Self::Dual { .. })
    }
    /// Returns true if Key is Key::Long.
    pub fn is_long(&self) -> bool {
        matches!(self, Self::Long { .. })
    }
    /// Returns true if Key is Key::Short.
    pub fn is_short(&self) -> bool {
        matches!(self, Self::Short { .. })
    }
    /// Returns true if Key is Key::Sub.
    pub fn is_sub(&self) -> bool {
        matches!(self, Self::Sub { .. })
    }

    pub(crate) fn matches(&self, arg: &str) -> bool {
        match (self, Token::parse(arg)) {
            (Self::Sub { txt }, Token::Sub(s)) => txt == s,
            (
                Self::Short { char, txt }
                | Self::Dual {
                    char, s_txt: txt, ..
                },
                Token::Short(c, t),
            ) => *char == c && *txt == t,
            (
                Self::Long { char, txt }
                | Self::Dual {
                    char, l_txt: txt, ..
                },
                Token::Long(c, t),
            ) => *char == c && txt == t,
            _ => false,
        }
    }
}

// Borrow the original text so scanning arguments needs no allocations.
enum Token<'a> {
    Sub(&'a str),
    Short(char, char),
    Long(char, &'a str),
}

impl<'a> Token<'a> {
    fn parse(s: &'a str) -> Self {
        let mut chars = s.chars();
        let Some(prefix) = chars.next().filter(|c| !c.is_alphabetic()) else {
            return Self::Sub(s);
        };
        let Some(second) = chars.next() else {
            return Self::Sub(s);
        };
        if chars.as_str().is_empty() {
            return Self::Short(prefix, second);
        }
        let text = s.trim_start_matches(prefix);
        if text.is_empty() {
            Self::Sub(s)
        } else {
            Self::Long(prefix, text)
        }
    }
}

impl From<String> for Key {
    fn from(s: String) -> Self {
        match Token::parse(&s) {
            Token::Sub(_) => Self::Sub { txt: s },
            Token::Short(char, txt) => Self::Short { char, txt },
            Token::Long(char, txt) => Self::Long {
                char,
                txt: txt.into(),
            },
        }
    }
}

impl From<&str> for Key {
    fn from(s: &str) -> Self {
        match Token::parse(s) {
            Token::Sub(txt) => Self::Sub { txt: txt.into() },
            Token::Short(char, txt) => Self::Short { char, txt },
            Token::Long(char, txt) => Self::Long {
                char,
                txt: txt.into(),
            },
        }
    }
}

impl<T: Into<Key>> From<[T; 2]> for Key {
    fn from([a, b]: [T; 2]) -> Self {
        match (a.into(), b.into()) {
            (
                Self::Short { char, txt: s_txt },
                Self::Long {
                    char: c,
                    txt: l_txt,
                },
            )
            | (
                Self::Long {
                    char: c,
                    txt: l_txt,
                },
                Self::Short { char, txt: s_txt },
            ) if char == c => Self::Dual { char, s_txt, l_txt },
            _ => panic!("dual keys require one short and one long key with the same prefix"),
        }
    }
}

impl std::fmt::Display for Key {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Dual {
                char: c,
                s_txt: s,
                l_txt: l,
            } => write!(f, "{c}{s}, {c}{c}{l}"),
            Self::Long { char: c, txt } => write!(f, "{c}{c}{txt}"),
            Self::Short { char: c, txt } => write!(f, "{c}{txt}"),
            Self::Sub { txt } => f.write_str(txt),
        }
    }
}
