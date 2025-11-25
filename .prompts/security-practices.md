# Security Practices for to-svg

This guide covers security considerations for the to-svg application, focusing on safe file handling, input validation, and resource management.

**Context:** to-svg is a desktop application, not a web service. Security concerns are different from web applications, focusing primarily on protecting the user's own system and data.

---

## Table of Contents

1. [Input Validation](#1-input-validation)
2. [File System Operations](#2-file-system-operations)
3. [Error Messages](#3-error-messages)
4. [Resource Management](#4-resource-management)
5. [Dependency Security](#5-dependency-security)
6. [Common Vulnerabilities](#6-common-vulnerabilities)

---

## 1. Input Validation

### Path Validation and Sanitization

**✅ DO: Validate all file paths before use**

```rust
// From src/utils/validation.rs
pub fn validate_input_file(path: &str) -> Result<()> {
    let path_obj = Path::new(path);

    // Check existence
    if !path_obj.exists() {
        return Err(AppError::FileNotFound {
            path: path.to_string(),
        });
    }

    // Check it's a file, not a directory
    if !path_obj.is_file() {
        return Err(AppError::InvalidPath(
            "Path is not a file".to_string()
        ));
    }

    // Validate extension
    if let Some(ext) = path_obj.extension() {
        if ext.to_str() != Some("png") && ext.to_str() != Some("PNG") {
            return Err(AppError::InvalidImageFormat);
        }
    } else {
        return Err(AppError::InvalidImageFormat);
    }

    Ok(())
}
```

### File Extension Verification

**✅ DO: Validate file extensions**
```rust
use std::path::Path;

fn validate_png_extension(path: &str) -> bool {
    Path::new(path)
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.eq_ignore_ascii_case("png"))
        .unwrap_or(false)
}
```

**❌ DON'T: Trust extension alone for file type**
```rust
// Bad: Only checks extension
if path.ends_with(".png") {
    // Process as PNG - but file might not actually be a PNG!
}

// Better: Use image crate to verify
use image::ImageFormat;

fn validate_png_file(path: &str) -> Result<()> {
    let format = image::ImageReader::open(path)?
        .with_guessed_format()?
        .format();

    match format {
        Some(ImageFormat::Png) => Ok(()),
        _ => Err(AppError::InvalidImageFormat),
    }
}
```

### Path Traversal Prevention

**✅ DO: Canonicalize paths to prevent traversal**

```rust
use std::fs::canonicalize;
use std::path::PathBuf;

fn safe_path_check(user_path: &str, allowed_dir: &Path) -> Result<PathBuf> {
    // Canonicalize resolves .., symlinks, etc.
    let canonical = canonicalize(user_path)
        .map_err(|_| AppError::InvalidPath("Invalid path".to_string()))?;

    // Ensure the path is within allowed directory
    if !canonical.starts_with(allowed_dir) {
        return Err(AppError::InvalidPath(
            "Path outside allowed directory".to_string()
        ));
    }

    Ok(canonical)
}
```

**Attack example:**
```
User inputs: ../../../../etc/passwd
Without canonicalization: Might read system files
With canonicalization: Detected and rejected
```

### File Size Limits

**✅ DO: Check file size before processing**

```rust
use std::fs::metadata;

const MAX_INPUT_SIZE: u64 = 100 * 1024 * 1024;  // 100 MB

fn validate_file_size(path: &str) -> Result<()> {
    let metadata = metadata(path)
        .map_err(|_| AppError::FileRead { path: path.to_string() })?;

    let size = metadata.len();

    if size > MAX_INPUT_SIZE {
        return Err(AppError::Other(format!(
            "File too large: {} MB (max: {} MB)",
            size / 1024 / 1024,
            MAX_INPUT_SIZE / 1024 / 1024
        )));
    }

    Ok(())
}
```

**Why?** Prevents:
- Out of memory errors
- DoS via huge file processing
- System instability

---

## 2. File System Operations

### Safe File Reading/Writing

**✅ DO: Use proper error handling**

```rust
use std::fs::File;
use std::io::Read;

fn safe_read_file(path: &str) -> Result<Vec<u8>> {
    // Validate first
    validate_input_file(path)?;

    // Read with error handling
    let mut file = File::open(path)
        .map_err(|_| AppError::FileRead { path: path.to_string() })?;

    let mut buffer = Vec::new();
    file.read_to_end(&mut buffer)
        .map_err(|_| AppError::FileRead { path: path.to_string() })?;

    Ok(buffer)
}
```

**✅ DO: Check file permissions before writing**

```rust
use std::fs;

fn safe_write_file(path: &str, data: &[u8], allow_overwrite: bool) -> Result<()> {
    // Check if file exists
    if fs::metadata(path).is_ok() && !allow_overwrite {
        return Err(AppError::FileExists { path: path.to_string() });
    }

    // Check parent directory exists and is writable
    if let Some(parent) = Path::new(path).parent() {
        if !parent.exists() {
            return Err(AppError::InvalidPath(
                "Parent directory does not exist".to_string()
            ));
        }

        // On Unix, check if directory is writable
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let metadata = fs::metadata(parent)?;
            let permissions = metadata.permissions();
            if permissions.mode() & 0o200 == 0 {
                return Err(AppError::InvalidPath(
                    "Directory is not writable".to_string()
                ));
            }
        }
    }

    // Write file
    fs::write(path, data)
        .map_err(|_| AppError::FileWrite { path: path.to_string() })?;

    Ok(())
}
```

### Handling Symbolic Links

**✅ DO: Decide policy on symlinks**

```rust
use std::fs;

fn validate_no_symlink(path: &str) -> Result<()> {
    let metadata = fs::symlink_metadata(path)?;

    if metadata.file_type().is_symlink() {
        return Err(AppError::InvalidPath(
            "Symbolic links are not allowed".to_string()
        ));
    }

    Ok(())
}
```

**Or allow symlinks but validate target:**
```rust
fn validate_symlink_target(path: &str, allowed_dir: &Path) -> Result<()> {
    let canonical = canonicalize(path)?;

    if !canonical.starts_with(allowed_dir) {
        return Err(AppError::InvalidPath(
            "Symlink points outside allowed directory".to_string()
        ));
    }

    Ok(())
}
```

### Atomic File Operations

**✅ DO: Use write-then-rename for atomic writes**

```rust
use std::fs;
use std::path::Path;

fn atomic_write(path: &str, data: &[u8]) -> Result<()> {
    // Write to temporary file first
    let temp_path = format!("{}.tmp", path);

    fs::write(&temp_path, data)
        .map_err(|_| AppError::FileWrite { path: temp_path.clone() })?;

    // Rename is atomic on most systems
    fs::rename(&temp_path, path)
        .map_err(|_| AppError::FileWrite { path: path.to_string() })?;

    Ok(())
}
```

**Why?** If the process crashes during write:
- Without atomic write: Corrupted file
- With atomic write: Original file intact (or new file complete)

### Preventing Race Conditions (TOCTOU)

**TOCTOU = Time Of Check, Time Of Use**

**❌ DON'T: Check then use (race condition)**
```rust
// Bad: File could change between check and use
if Path::new(path).exists() {
    // Race condition here!
    let file = File::open(path)?;
}
```

**✅ DO: Try to use, handle error**
```rust
// Good: Just try to open
match File::open(path) {
    Ok(file) => { /* use file */ },
    Err(e) => { /* handle error */ }
}
```

**For overwrite protection:**
```rust
use std::fs::OpenOptions;

// Good: Opens with exclusive create (fails if exists)
let file = OpenOptions::new()
    .write(true)
    .create_new(true)  // Fails if file exists (atomic check)
    .open(path)?;
```

---

## 3. Error Messages

### Avoiding Information Leakage

**❌ DON'T: Expose system details in user-facing errors**
```rust
// Bad: Reveals internal paths
Err(format!("Failed to read /usr/local/bin/config.txt: Permission denied"))

// Bad: Reveals software versions
Err(format!("ImageMagick 7.0.10 segfault at address 0x...")
```

**✅ DO: Provide helpful but generic messages**
```rust
// Good: User-friendly without details
Err(AppError::FileRead { path: user_provided_path })

// Implementation:
#[error("Failed to read file: {path}")]
FileRead { path: String },
```

### User-Friendly vs Debug Error Messages

**✅ DO: Separate user messages from debug info**

```rust
#[derive(Error, Debug)]
pub enum AppError {
    #[error("Failed to load image. The file may be corrupted or not a valid PNG.")]
    ImageLoadError(#[source] image::ImageError),  // Source is in Debug output only
}

// User sees: "Failed to load image. The file may be corrupted or not a valid PNG."
// Debug/logs include: ImageError details
```

**In TUI error display:**
```rust
// From src/tui/ui.rs
fn render_error(frame: &mut Frame, area: Rect, message: &str) {
    let text = vec![
        Line::from("✗ Error"),
        Line::from(""),
        Line::from(message),  // User-friendly message only
        Line::from(""),
        Line::from("Press any key to continue"),
    ];

    // Don't display full error chain to user
}
```

### Logging Sensitive Information

**❌ DON'T: Log file contents or user data**
```rust
// Bad
println!("Processing file: {} with content: {:?}", path, file_content);
```

**✅ DO: Log actions without sensitive data**
```rust
// Good
log::info!("Processing file: {}", path);
log::debug!("File size: {} bytes", size);
```

---

## 4. Resource Management

### Preventing Resource Exhaustion

**Memory limits for image processing:**

```rust
const MAX_IMAGE_PIXELS: u32 = 25_000_000;  // 25 megapixels (e.g., 5000x5000)

fn validate_image_size(img: &DynamicImage) -> Result<()> {
    let (width, height) = img.dimensions();
    let pixels = width as u64 * height as u64;

    if pixels > MAX_IMAGE_PIXELS as u64 {
        return Err(AppError::Other(format!(
            "Image too large: {}x{} (max {} megapixels)",
            width, height, MAX_IMAGE_PIXELS / 1_000_000
        )));
    }

    Ok(())
}
```

**Why?** A 100,000 x 100,000 image (10 gigapixels) could consume:
- 40 GB+ of RAM uncompressed
- Minutes/hours of processing
- System becomes unresponsive

### Timeout for Operations

**✅ DO: Set timeouts for long operations**

```rust
use std::time::{Duration, Instant};

fn convert_with_timeout(input: &Path, output: &Path, timeout: Duration) -> Result<()> {
    let start = Instant::now();

    // Check timeout periodically during conversion
    loop {
        if start.elapsed() > timeout {
            return Err(AppError::Other("Conversion timed out".to_string()));
        }

        // Do work...

        if work_complete {
            break;
        }
    }

    Ok(())
}
```

### Cleanup on Error

**✅ DO: Clean up temporary files**

```rust
fn convert_with_cleanup(input: &Path, output: &Path) -> Result<()> {
    let temp_file = format!("{}.tmp", output.display());

    // Ensure cleanup happens even on error
    let _cleanup = Cleanup { path: temp_file.clone() };

    // Do conversion...
    let result = perform_conversion(input, &temp_file)?;

    // Success: rename temp to final
    fs::rename(&temp_file, output)?;

    // Prevent cleanup (we renamed the file)
    std::mem::forget(_cleanup);

    Ok(())
}

struct Cleanup {
    path: String,
}

impl Drop for Cleanup {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}
```

---

## 5. Dependency Security

### cargo-audit for Vulnerability Scanning

**✅ DO: Regularly run cargo-audit**

```bash
# Install cargo-audit
cargo install cargo-audit

# Check for vulnerabilities
cargo audit

# In CI/CD
cargo audit --deny warnings
```

**Add to CI pipeline:**
```yaml
# .github/workflows/security.yml
name: Security Audit
on: [push, pull_request]
jobs:
  audit:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v2
      - uses: actions-rs/audit-check@v1
        with:
          token: ${{ secrets.GITHUB_TOKEN }}
```

### Pinning Dependency Versions

**Cargo.lock pins exact versions:**
```toml
# Cargo.toml specifies compatible versions
[dependencies]
vtracer = "0.6"  # Allows 0.6.x

# Cargo.lock specifies exact version used
vtracer = "0.6.5"  # Exactly this version
```

**✅ DO: Commit Cargo.lock for applications**
```bash
git add Cargo.lock
git commit -m "Lock dependency versions"
```

**Why?** Ensures reproducible builds and prevents supply chain attacks via dependency updates.

### Review of Third-Party Code

**✅ DO: Review dependencies before adding**

Check:
- **Maintenance**: Last update, issue response time
- **Security history**: Past CVEs, audit reports
- **Code quality**: Tests, documentation
- **Scope**: Does it do more than needed? (principle of least privilege)

**Red flags:**
- Unmaintained (last commit > 2 years ago)
- No tests
- Asks for unnecessary permissions (network access for math library?)
- Typosquatting (similar name to popular crate)

---

## 6. Common Vulnerabilities

### Command Injection

**Status in to-svg:** ✅ Not applicable

to-svg doesn't execute shell commands, so command injection is not a concern.

**If you add shell execution, be careful:**
```rust
// Bad: Command injection vulnerability
use std::process::Command;
let output = Command::new("sh")
    .arg("-c")
    .arg(format!("convert {} output.svg", user_input))  // Dangerous!
    .output()?;

// Good: Use library functions, not shell commands
// (to-svg uses VTracer library directly, no shell commands)
```

### Path Traversal

**Status in to-svg:** ✅ Mitigated in validation.rs

```rust
// From src/utils/validation.rs
pub fn validate_input_file(path: &str) -> Result<()> {
    let path_obj = Path::new(path);

    if !path_obj.exists() {
        return Err(AppError::FileNotFound { path: path.to_string() });
    }

    if !path_obj.is_file() {
        return Err(AppError::InvalidPath("Path is not a file".to_string()));
    }

    // Additional checks prevent traversal:
    // - Checks file exists (not directory)
    // - Validates extension
    // - Could add: canonicalize + starts_with check
    Ok(())
}
```

**Additional protection:**
```rust
fn prevent_traversal(user_path: &str, base_dir: &Path) -> Result<PathBuf> {
    let canonical = fs::canonicalize(user_path)?;

    if !canonical.starts_with(base_dir) {
        return Err(AppError::InvalidPath(
            "Path traversal detected".to_string()
        ));
    }

    Ok(canonical)
}
```

### Denial of Service via Large Files

**Status in to-svg:** ⚠️ Should add limits

**✅ DO: Add these checks:**

```rust
const MAX_FILE_SIZE: u64 = 100 * 1024 * 1024;  // 100 MB
const MAX_IMAGE_DIMENSION: u32 = 10_000;  // 10k pixels per side

fn validate_before_processing(path: &str) -> Result<()> {
    // Check file size
    let metadata = fs::metadata(path)?;
    if metadata.len() > MAX_FILE_SIZE {
        return Err(AppError::Other("File too large".to_string()));
    }

    // Load image (but don't process yet)
    let img = image::open(path)?;

    // Check dimensions
    let (width, height) = img.dimensions();
    if width > MAX_IMAGE_DIMENSION || height > MAX_IMAGE_DIMENSION {
        return Err(AppError::Other(format!(
            "Image dimensions too large: {}x{} (max: {}x{})",
            width, height, MAX_IMAGE_DIMENSION, MAX_IMAGE_DIMENSION
        )));
    }

    Ok(())
}
```

### Integer Overflow in Image Dimensions

**Status in to-svg:** ✅ Prevented by Rust

Rust checks for integer overflow in debug builds and has defined behavior (wrapping) in release builds.

**✅ DO: Use checked arithmetic for critical calculations**

```rust
// Bad: Might overflow
let total_pixels = width * height;

// Good: Checked arithmetic
let total_pixels = width.checked_mul(height)
    .ok_or_else(|| AppError::Other("Image dimensions overflow".to_string()))?;
```

---

## Security Checklist

Before releasing:

- [ ] All user input is validated
- [ ] File paths are canonicalized
- [ ] File size limits enforced
- [ ] Image dimension limits enforced
- [ ] Error messages don't leak system info
- [ ] Temporary files are cleaned up
- [ ] cargo-audit passes
- [ ] No unwrap() or expect() on user input
- [ ] Symlinks policy is defined
- [ ] File overwrite requires explicit permission

---

## Testing Security

**Example security tests:**

```rust
#[cfg(test)]
mod security_tests {
    use super::*;

    #[test]
    fn test_rejects_path_traversal() {
        let result = validate_input_file("../../../etc/passwd");
        assert!(result.is_err());
    }

    #[test]
    fn test_rejects_non_png() {
        let result = validate_input_file("malicious.exe");
        assert!(result.is_err());
    }

    #[test]
    fn test_rejects_directory() {
        let result = validate_input_file("/tmp");
        assert!(result.is_err());
    }
}
```

---

## Resources

- **OWASP Top 10** (adapted for desktop apps)
- **Rust Security Guidelines**: https://anssi-fr.github.io/rust-guide/
- **cargo-audit**: https://github.com/RustSec/rustsec
- **RustSec Advisory Database**: https://rustsec.org/

---

## Summary

**Key Principles:**
1. **Validate all input** - Never trust user-provided data
2. **Fail securely** - Errors should not expose system details
3. **Limit resources** - Prevent DoS via large files/images
4. **Use safe APIs** - Leverage Rust's safety, avoid unsafe code
5. **Keep dependencies updated** - Run cargo-audit regularly

**to-svg is relatively low-risk** because:
- Desktop application (user has local access anyway)
- Processes user's own files
- No network communication
- No privilege escalation
- Rust prevents memory safety issues

**But still important to:**
- Prevent crashes from malformed input
- Protect against resource exhaustion
- Provide good error handling
- Follow security best practices
