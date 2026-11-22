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
    /// a json serialization or deserialization failed
    JsonError(serde_json::Error),
    /// if no catalog was loaded in self.catalog
    NoCatalog,
    /// the user data directory could not be found 
    NoDataDir,
    /// a csv writing operation failed
    CsvError(csv::Error),
    /// the markdown file was not created by medman and cannot be completed
    InvalidMarkdown,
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

/// convert serde_json errors into AppError to use "?"
impl From<serde_json::Error> for AppError {
    fn from(error: serde_json::Error) -> Self {
        Self::JsonError(error)
    }
}

// convert csv errors into AppError to use "?"
impl From<csv::Error> for AppError {
    fn from(error: csv::Error) -> Self {
        Self::CsvError(error)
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
            Self::JsonError(error) => write!(f, "{error}"),
            Self::NoCatalog => write!(f, "No catalog loaded, run scan first or use --from"),
            Self::NoDataDir => write!(f, "User data directory not found, use --output to choose a path"),
            Self::CsvError(error) => write!(f, "{error}"),
            Self::InvalidMarkdown => write!(f, "This markdown file was not created by medman, use --hard to overwrite it"),
        }
    }
}
