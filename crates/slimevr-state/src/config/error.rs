use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

use crate::codec::ParseError;

/// A path-qualified failure to read or commit a configuration document.
#[derive(Debug)]
pub struct ConfigError {
    path: Option<PathBuf>,
    cause: ConfigFailure,
}

#[derive(Debug)]
enum ConfigFailure {
    Io(io::Error),
    Syntax(ParseError),
    Schema(&'static str),
}

impl ConfigError {
    /// Returns the configuration file path associated with this failure, if known.
    #[must_use]
    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    pub(super) fn schema(message: &'static str) -> Self {
        Self {
            path: None,
            cause: ConfigFailure::Schema(message),
        }
    }

    pub(super) fn at(mut self, path: &Path) -> Self {
        self.path = Some(path.to_owned());
        self
    }

    pub(super) fn io(path: &Path, source: io::Error) -> Self {
        Self {
            path: Some(path.to_owned()),
            cause: ConfigFailure::Io(source),
        }
    }

    pub(super) fn invalid_utf8(&self) -> bool {
        matches!(&self.cause, ConfigFailure::Io(error) if error.kind() == io::ErrorKind::InvalidData)
    }
}

impl From<ParseError> for ConfigError {
    fn from(error: ParseError) -> Self {
        Self {
            path: None,
            cause: ConfigFailure::Syntax(error),
        }
    }
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(path) = &self.path {
            write!(f, "{}: ", path.display())?;
        }
        match &self.cause {
            ConfigFailure::Io(error) => error.fmt(f),
            ConfigFailure::Syntax(error) => error.fmt(f),
            ConfigFailure::Schema(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for ConfigError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match &self.cause {
            ConfigFailure::Io(error) => Some(error),
            ConfigFailure::Syntax(error) => Some(error),
            ConfigFailure::Schema(_) => None,
        }
    }
}
