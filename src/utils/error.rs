// Error types for the application
// We use thiserror to automatically implement error traits
use thiserror::Error;

// RUST LEARNING NOTE: The #[derive(Error, Debug)] attribute automatically
// implements the std::error::Error trait for our enum
// This makes our custom errors work like standard Rust errors

#[derive(Error, Debug)]
pub enum AppError {
    // File I/O errors
    #[error("Failed to read file: {path}")]
    FileRead { path: String },

    #[error("Failed to write file: {path}")]
    FileWrite { path: String },

    #[error("File not found: {path}")]
    FileNotFound { path: String },

    // Image processing errors
    #[error("Invalid image format (supported: PNG, JPEG, WebP)")]
    InvalidImageFormat,

    #[error("Failed to load image: {0}")]
    ImageLoadError(String),

    #[error("Failed to convert image: {0}")]
    ConversionError(String),

    // Validation errors
    #[error("Invalid file path: {0}")]
    InvalidPath(String),

    #[error("Output file already exists: {path}")]
    FileExists { path: String },

    // TUI errors
    #[error("Terminal error: {0}")]
    TerminalError(String),

    #[error("Failed to render UI: {0}")]
    RenderError(String),

    // Generic error for anything else
    #[error("An unexpected error occurred: {0}")]
    Other(String),
}

// RUST LEARNING NOTE: We implement From traits to convert from other error types
// This allows us to use the ? operator to propagate errors automatically

impl From<std::io::Error> for AppError {
    fn from(err: std::io::Error) -> Self {
        AppError::Other(err.to_string())
    }
}

impl From<image::ImageError> for AppError {
    fn from(err: image::ImageError) -> Self {
        AppError::ImageLoadError(err.to_string())
    }
}

// RUST LEARNING NOTE: Result is Rust's way of handling operations that can fail
// Result<T, E> is either Ok(T) for success or Err(E) for errors
// We create a type alias to make our code cleaner
pub type Result<T> = std::result::Result<T, AppError>;
