// Library root - exposes public API of make-svg
// In Rust, lib.rs makes your code reusable as a library
// This is separate from main.rs (the binary entry point)

// Declare modules - this tells Rust about our module structure
pub mod converter;
pub mod tui;
pub mod utils;

// Re-export key types for easy access
pub use converter::{ConversionConfig, Converter};
pub use tui::App;
pub use utils::AppError;
