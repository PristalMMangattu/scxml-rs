use thiserror::Error;

#[derive(Error, Debug)]
pub enum ScxmlError {
    #[error("Parse error: {0}")]
    ParseError(String),

    #[error("State not found: {0}")]
    StateNotFound(String),

    #[error("Invalid transition: {0}")]
    InvalidTransition(String),

    #[error("Expression evaluation error: {0}")]
    ExpressionError(String),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("XML error: {0}")]
    XmlError(String),

    #[error("Invoke error: {0}")]
    InvokeError(String),

    #[error("Timeout")]
    Timeout,

    #[error("Unknown error: {0}")]
    Unknown(String),
}

pub type Result<T> = std::result::Result<T, ScxmlError>;
