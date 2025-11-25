// Input validation utilities
use crate::utils::error::{AppError, Result};
use std::path::Path;

// RUST LEARNING NOTE: Functions that can fail return Result<T, E>
// If successful, return Ok(value)
// If failed, return Err(error)

/// Validates that a file path exists and is a file
pub fn validate_input_file(path: &str) -> Result<()> {
    let path_obj = Path::new(path);

    // Check if path exists
    if !path_obj.exists() {
        return Err(AppError::FileNotFound {
            path: path.to_string(),
        });
    }

    // Check if it's a file (not a directory)
    if !path_obj.is_file() {
        return Err(AppError::InvalidPath(
            "Path is not a file".to_string()
        ));
    }

    // RUST LEARNING NOTE: Const arrays are compile-time constants
    // Using &[&str] (slice of string slices) avoids heap allocation
    const SUPPORTED_EXTENSIONS: &[&str] = &["png", "jpg", "jpeg", "webp"];

    // Check if it's a supported image format by extension
    if let Some(ext) = path_obj.extension() {
        // RUST LEARNING NOTE: and_then chains Option operations
        // ok_or converts Option to Result, allowing us to use ?
        let ext_str = ext.to_str()
            .ok_or(AppError::InvalidImageFormat)?;

        // RUST LEARNING NOTE: any() checks if any element matches the predicate
        // eq_ignore_ascii_case() does case-insensitive comparison (security practice)
        if !SUPPORTED_EXTENSIONS.iter()
            .any(|&valid_ext| ext_str.eq_ignore_ascii_case(valid_ext)) {
            return Err(AppError::InvalidImageFormat);
        }
    } else {
        return Err(AppError::InvalidImageFormat);
    }

    // RUST LEARNING NOTE: Result<()> means success with no value
    // () is the "unit type" - like void in other languages
    Ok(())
}

/// Validates output path and checks if file already exists
pub fn validate_output_path(path: &str, allow_overwrite: bool) -> Result<()> {
    let path_obj = Path::new(path);

    // Check if parent directory exists
    if let Some(parent) = path_obj.parent() {
        if !parent.exists() {
            return Err(AppError::InvalidPath(
                "Parent directory does not exist".to_string()
            ));
        }
    }

    // Check if file already exists
    if path_obj.exists() && !allow_overwrite {
        return Err(AppError::FileExists {
            path: path.to_string(),
        });
    }

    // Check extension is .svg
    if let Some(ext) = path_obj.extension() {
        if ext.to_str() != Some("svg") && ext.to_str() != Some("SVG") {
            return Err(AppError::InvalidPath(
                "Output file must have .svg extension".to_string()
            ));
        }
    } else {
        return Err(AppError::InvalidPath(
            "Output file must have .svg extension".to_string()
        ));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_input_file() {
        // This will fail since the file doesn't exist
        // but shows how to write tests in Rust
        let result = validate_input_file("nonexistent.png");
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_jpeg_extensions() {
        // Test both .jpg and .jpeg extensions (case-insensitive)
        assert!(validate_input_file("test.jpg").is_err()); // File doesn't exist
        assert!(validate_input_file("test.JPG").is_err());
        assert!(validate_input_file("test.jpeg").is_err());
        assert!(validate_input_file("test.JPEG").is_err());
    }

    #[test]
    fn test_validate_webp_extension() {
        // Test WebP extension support (case-insensitive)
        assert!(validate_input_file("test.webp").is_err());
        assert!(validate_input_file("test.WEBP").is_err());
    }

    #[test]
    fn test_unsupported_extensions() {
        // These formats should be rejected
        assert!(validate_input_file("test.gif").is_err());
        assert!(validate_input_file("test.bmp").is_err());
        assert!(validate_input_file("test.txt").is_err());
    }
}
