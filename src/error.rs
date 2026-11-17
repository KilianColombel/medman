use std::fmt;
use std::io;

/// errors returned by application operations
#[derive(Debug)]
pub enum AppError {
    /// an input or output operation failed
    IoError(io::Error),
    /// the user gave an ill-formed query
    WrongQuery,
    /// no command was provided for the application
    NoCommand,
    /// the requested command is not implemented
    NotImplemented,
}

/// implement the Error trait for AppError
impl std::error::Error for AppError {}

/// implement trait to use "?" with AppError::IoErrors
/// fn load(path: &Path) -> Result<String, AppError> {
///     let content = std::fs::read_to_string(path)?;
///     Ok(content)
/// }
impl From<io::Error> for AppError {
    fn from(error: io::Error) -> Self {
        Self::IoError(error)
    }
}

/// displays a custom message for the error
/// structure seen on https://stackoverflow.com/questions/78866960/how-to-implement-display-for-a-trait
impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::IoError(error) => write!(f, "{error}"),
            Self::WrongQuery => write!(f, "Invalid query"),
            Self::NoCommand => write!(f, "No command selected"),
            Self::NotImplemented => write!(f, "Command not implemented yet"),
        }
    }
}
