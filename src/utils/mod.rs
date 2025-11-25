// Utility modules for validation, error handling, and other helpers

pub mod completion;
pub mod error;
pub mod validation;

// Re-export error types
pub use error::AppError;
