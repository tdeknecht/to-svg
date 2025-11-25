// The converter module handles PNG to SVG conversion
// In Rust, mod.rs is the entry point for a module folder
// Other files in this folder will be declared here

// Re-export the main types from submodules
// This allows users to write: converter::Config instead of converter::config::Config
pub mod config;
pub mod processor;

// Re-export commonly used types at the module level
pub use config::ConversionConfig;
pub use processor::Converter;
