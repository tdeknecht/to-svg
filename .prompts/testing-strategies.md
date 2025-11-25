# Testing Strategies for to-svg

This guide covers testing approaches for Rust and TUI applications, providing practical strategies for writing reliable tests.

---

## Table of Contents

1. [Unit Testing](#1-unit-testing)
2. [Integration Testing](#2-integration-testing)
3. [TUI Testing Challenges](#3-tui-testing-challenges)
4. [Property-Based Testing](#4-property-based-testing)
5. [Test Organization](#5-test-organization)
6. [Coverage](#6-coverage)
7. [Continuous Integration](#7-continuous-integration)

---

## 1. Unit Testing

### Testing Pure Functions

**✅ DO: Test business logic independently**

```rust
// From src/converter/config.rs - example test
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = ConversionConfig::default();
        assert_eq!(config.color_precision, 6);
        assert_eq!(config.filter_speckle, 4);
        assert_eq!(config.color_mode, ColorMode::Color);
    }

    #[test]
    fn test_logo_preset() {
        let config = ConversionConfig::logo_preset();
        assert_eq!(config.preset, Preset::Logo);
        assert_eq!(config.color_precision, 6);
        assert_eq!(config.hierarchical, Hierarchical::Stacked);
    }

    #[test]
    fn test_preset_differences() {
        let logo = ConversionConfig::logo_preset();
        let icon = ConversionConfig::icon_preset();
        let photo = ConversionConfig::photo_preset();

        // Logo should have higher precision than photo
        assert!(logo.color_precision > photo.color_precision);

        // Photo should use cutout mode
        assert_eq!(photo.hierarchical, Hierarchical::Cutout);
    }
}
```

### Testing Error Cases

**✅ DO: Test error conditions explicitly**

```rust
// From src/utils/validation.rs - example tests
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validates_nonexistent_file() {
        let result = validate_input_file("nonexistent.png");
        assert!(result.is_err());

        if let Err(AppError::FileNotFound { path }) = result {
            assert_eq!(path, "nonexistent.png");
        } else {
            panic!("Expected FileNotFound error");
        }
    }

    #[test]
    fn test_rejects_directory() {
        // Create temp directory for test
        let temp_dir = std::env::temp_dir();
        let result = validate_input_file(temp_dir.to_str().unwrap());

        assert!(result.is_err());
        assert!(matches!(result, Err(AppError::InvalidPath(_))));
    }

    #[test]
    fn test_rejects_non_png_extension() {
        // Create temp file with wrong extension
        let temp_file = "/tmp/test.jpg";
        std::fs::write(temp_file, b"fake content").unwrap();

        let result = validate_input_file(temp_file);

        // Cleanup
        let _ = std::fs::remove_file(temp_file);

        assert!(result.is_err());
        assert!(matches!(result, Err(AppError::InvalidImageFormat)));
    }
}
```

### Mock Patterns in Rust

**Traits for mockability:**

```rust
// Define a trait for file operations
pub trait FileSystem {
    fn read(&self, path: &str) -> Result<Vec<u8>>;
    fn write(&self, path: &str, data: &[u8]) -> Result<()>;
}

// Real implementation
pub struct RealFileSystem;

impl FileSystem for RealFileSystem {
    fn read(&self, path: &str) -> Result<Vec<u8>> {
        std::fs::read(path).map_err(|e| AppError::Other(e.to_string()))
    }

    fn write(&self, path: &str, data: &[u8]) -> Result<()> {
        std::fs::write(path, data).map_err(|e| AppError::Other(e.to_string()))
    }
}

// Mock for testing
#[cfg(test)]
pub struct MockFileSystem {
    pub files: std::collections::HashMap<String, Vec<u8>>,
}

#[cfg(test)]
impl FileSystem for MockFileSystem {
    fn read(&self, path: &str) -> Result<Vec<u8>> {
        self.files.get(path)
            .cloned()
            .ok_or_else(|| AppError::FileNotFound { path: path.to_string() })
    }

    fn write(&self, path: &str, data: &[u8]) -> Result<()> {
        // In tests, we could verify the write was attempted
        Ok(())
    }
}

// Use in tests
#[cfg(test)]
mod tests {
    #[test]
    fn test_with_mock() {
        let mut mock_fs = MockFileSystem {
            files: std::collections::HashMap::new(),
        };
        mock_fs.files.insert(
            "test.png".to_string(),
            vec![0, 1, 2, 3]
        );

        let data = mock_fs.read("test.png").unwrap();
        assert_eq!(data, vec![0, 1, 2, 3]);
    }
}
```

### #[cfg(test)] Module Organization

**✅ DO: Keep tests in same file as code**

```rust
// src/converter/config.rs

pub struct ConversionConfig {
    // ...
}

impl ConversionConfig {
    // Implementation
}

#[cfg(test)]
mod tests {
    use super::*;  // Import from parent module

    #[test]
    fn test_something() {
        // Tests can access private items
    }
}
```

**Benefits:**
- Tests have access to private items
- Tests are near the code they test
- Tests are compiled only when running tests

---

## 2. Integration Testing

### tests/ Directory Structure

**✅ DO: Organize integration tests by feature**

```
tests/
├── integration_tests.rs    # Main integration tests
├── converter_tests.rs      # Converter-specific tests
├── validation_tests.rs     # Validation tests
├── common/
│   ├── mod.rs              # Shared test utilities
│   └── fixtures.rs         # Test fixtures
└── test_images/
    ├── valid.png
    ├── invalid.png
    └── large.png
```

### Testing the Converter End-to-End

**Example integration test:**

```rust
// tests/converter_tests.rs
use make_svg::{Converter, ConversionConfig};
use std::path::Path;

#[test]
fn test_convert_simple_image() {
    // Arrange
    let input = Path::new("tests/test_images/simple_logo.png");
    let output = Path::new("/tmp/test_output.svg");
    let config = ConversionConfig::logo_preset();
    let converter = Converter::new(config);

    // Act
    let result = converter.convert(input, output);

    // Assert
    assert!(result.is_ok());
    assert!(output.exists());

    // Verify output is valid SVG
    let svg_content = std::fs::read_to_string(output).unwrap();
    assert!(svg_content.contains("<svg"));
    assert!(svg_content.contains("</svg>"));

    // Cleanup
    let _ = std::fs::remove_file(output);
}

#[test]
fn test_convert_with_invalid_input() {
    let input = Path::new("tests/test_images/invalid.txt");
    let output = Path::new("/tmp/test_output.svg");
    let config = ConversionConfig::default();
    let converter = Converter::new(config);

    let result = converter.convert(input, output);

    assert!(result.is_err());
}
```

### Sample Test Images

**✅ DO: Create a test image suite**

```rust
// tests/common/fixtures.rs
use std::path::PathBuf;

pub struct TestImages {
    pub simple_logo: PathBuf,
    pub complex_image: PathBuf,
    pub large_image: PathBuf,
    pub invalid_file: PathBuf,
}

impl TestImages {
    pub fn new() -> Self {
        let base = PathBuf::from("tests/test_images");
        TestImages {
            simple_logo: base.join("simple_logo.png"),
            complex_image: base.join("complex.png"),
            large_image: base.join("large_5000x5000.png"),
            invalid_file: base.join("not_an_image.txt"),
        }
    }
}

// Usage in tests:
#[test]
fn test_with_fixtures() {
    let images = TestImages::new();
    assert!(images.simple_logo.exists());
}
```

### Comparing SVG Outputs

**✅ DO: Test SVG structure, not exact bytes**

```rust
#[test]
fn test_svg_output_structure() {
    let svg_content = convert_and_read("test.png").unwrap();

    // Check SVG structure
    assert!(svg_content.contains(r#"<svg"#));
    assert!(svg_content.contains(r#"xmlns="http://www.w3.org/2000/svg""#));
    assert!(svg_content.contains(r#"</svg>"#));

    // Check for expected elements
    assert!(svg_content.contains("<path"));

    // Verify it's valid XML (basic check)
    assert!(svg_content.matches("<").count() == svg_content.matches(">").count());
}
```

**For exact comparison (when appropriate):**
```rust
#[test]
fn test_svg_output_matches_expected() {
    let output = convert_image("test.png").unwrap();
    let expected = std::fs::read_to_string("tests/expected/test.svg").unwrap();

    // Normalize whitespace for comparison
    let output_normalized = normalize_svg(&output);
    let expected_normalized = normalize_svg(&expected);

    assert_eq!(output_normalized, expected_normalized);
}

fn normalize_svg(svg: &str) -> String {
    svg.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
```

---

## 3. TUI Testing Challenges

### Testing Without a Real Terminal

**Challenge:** TUI needs a terminal, but tests don't have one.

**Solution: Use TestBackend**

```rust
use ratatui::backend::TestBackend;
use ratatui::Terminal;

#[test]
fn test_render_file_selection() {
    // Create fake terminal
    let backend = TestBackend::new(80, 24);  // 80x24 terminal
    let mut terminal = Terminal::new(backend).unwrap();

    let mut app = App::new();
    app.input_path = "test.png".to_string();
    app.state = AppState::FileSelection;

    // Render
    terminal.draw(|frame| ui::render(frame, &app)).unwrap();

    // Get rendered buffer
    let buffer = terminal.backend().buffer();

    // Check specific cells
    // Note: This is fragile - breaks if layout changes
    // Better to test business logic separately
}
```

**✅ Better approach: Test business logic separately**

```rust
#[test]
fn test_state_transitions() {
    let mut app = App::new();

    assert_eq!(app.state, AppState::FileSelection);

    // Test transition
    app.next_state().unwrap();
    assert_eq!(app.state, AppState::ConfigurationForm);

    // Test back
    app.previous_state().unwrap();
    assert_eq!(app.state, AppState::FileSelection);
}

#[test]
fn test_quit_flag() {
    let mut app = App::new();
    assert!(!app.should_quit());

    app.quit();
    assert!(app.should_quit());
}
```

### Mocking Terminal Backends

**TestBackend captures output without a real terminal:**

```rust
#[cfg(test)]
mod ui_tests {
    use super::*;
    use ratatui::backend::TestBackend;
    use ratatui::Terminal;

    fn create_test_terminal() -> Terminal<TestBackend> {
        let backend = TestBackend::new(100, 50);
        Terminal::new(backend).unwrap()
    }

    #[test]
    fn test_renders_title() {
        let mut terminal = create_test_terminal();
        let app = App::new();

        terminal.draw(|frame| ui::render(frame, &app)).unwrap();

        let buffer = terminal.backend().buffer();

        // Check that title exists somewhere in buffer
        let content = buffer.content();
        let has_title = content.iter()
            .any(|cell| cell.symbol().contains("PNG to SVG"));

        assert!(has_title, "Title should be rendered");
    }
}
```

### Testing State Transitions

**✅ DO: Test all valid transitions**

```rust
#[cfg(test)]
mod state_tests {
    use super::*;

    #[test]
    fn test_forward_transitions() {
        let mut app = App::new();

        // FileSelection -> ConfigurationForm
        app.state = AppState::FileSelection;
        app.next_state().unwrap();
        assert_eq!(app.state, AppState::ConfigurationForm);

        // ConfigurationForm -> Converting
        app.next_state().unwrap();
        assert_eq!(app.state, AppState::Converting);

        // Converting -> Complete
        app.output_path = "output.svg".to_string();
        app.next_state().unwrap();
        match app.state {
            AppState::Complete { output_path } => {
                assert_eq!(output_path, "output.svg");
            }
            _ => panic!("Expected Complete state"),
        }
    }

    #[test]
    fn test_backward_transitions() {
        let mut app = App::new();

        // Can go back from ConfigurationForm
        app.state = AppState::ConfigurationForm;
        app.previous_state().unwrap();
        assert_eq!(app.state, AppState::FileSelection);

        // Can go back from Converting
        app.state = AppState::Converting;
        app.previous_state().unwrap();
        assert_eq!(app.state, AppState::ConfigurationForm);
    }

    #[test]
    fn test_error_recovery() {
        let mut app = App::new();

        app.set_error("Something went wrong".to_string());
        assert!(matches!(app.state, AppState::Error { .. }));

        // Next from error goes to FileSelection
        app.next_state().unwrap();
        assert_eq!(app.state, AppState::FileSelection);
    }
}
```

### Testing Event Handlers

**✅ DO: Test event handlers as pure functions**

```rust
#[cfg(test)]
mod handler_tests {
    use super::*;
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, KeyEventKind};

    fn make_key_event(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::empty())
    }

    #[test]
    fn test_quit_key() {
        let mut app = App::new();
        let key = make_key_event(KeyCode::Char('q'));

        handle_key_event(&mut app, key).unwrap();

        assert!(app.should_quit());
    }

    #[test]
    fn test_navigation_keys() {
        let mut app = App::new();
        app.state = AppState::FileSelection;

        // Press 'n' to go to next screen
        let key = make_key_event(KeyCode::Char('n'));
        handle_key_event(&mut app, key).unwrap();

        assert_eq!(app.state, AppState::ConfigurationForm);
    }

    #[test]
    fn test_ignores_key_release() {
        let mut app = App::new();

        let key = KeyEvent {
            code: KeyCode::Char('q'),
            modifiers: KeyModifiers::empty(),
            kind: KeyEventKind::Release,  // Release, not Press
            state: Default::default(),
        };

        handle_key_event(&mut app, key).unwrap();

        // Should NOT quit (only Press events are handled)
        assert!(!app.should_quit());
    }
}
```

---

## 4. Property-Based Testing

### Using proptest or quickcheck

**Property-based testing:** Generate many random inputs to find edge cases

**Install:**
```toml
[dev-dependencies]
proptest = "1.0"
```

**Example:**

```rust
#[cfg(test)]
mod prop_tests {
    use proptest::prelude::*;
    use super::*;

    proptest! {
        #[test]
        fn test_config_precision_always_valid(precision in 1u8..=8) {
            let mut config = ConversionConfig::default();
            config.color_precision = precision;

            // Property: precision should always be 1-8
            assert!(config.color_precision >= 1);
            assert!(config.color_precision <= 8);
        }

        #[test]
        fn test_path_validation_never_panics(path in ".*") {
            // Property: validation should never panic, always return Result
            let _ = validate_input_file(&path);  // Shouldn't panic
        }

        #[test]
        fn test_state_transitions_reversible(transitions in 0..10usize) {
            let mut app = App::new();
            let start_state = app.state.clone();

            // Go forward N times
            for _ in 0..transitions {
                let _ = app.next_state();
            }

            // Go backward N times
            for _ in 0..transitions {
                let _ = app.previous_state();
            }

            // Property: Should be back at start (if transitions are reversible)
            // Note: This might not always hold depending on your state machine
        }
    }
}
```

### Generating Test Cases

**proptest strategies:**

```rust
use proptest::prelude::*;

prop_compose! {
    fn valid_png_path()(name in "[a-zA-Z0-9_]+") -> String {
        format!("{}.png", name)
    }
}

prop_compose! {
    fn image_dimensions()(
        width in 1u32..10000,
        height in 1u32..10000
    ) -> (u32, u32) {
        (width, height)
    }
}

proptest! {
    #[test]
    fn test_with_generated_paths(path in valid_png_path()) {
        // Test with many generated paths
        assert!(path.ends_with(".png"));
    }

    #[test]
    fn test_dimensions_within_limits((w, h) in image_dimensions()) {
        assert!(w > 0 && w < 10000);
        assert!(h > 0 && h < 10000);
    }
}
```

### Invariants to Test

**Good properties to test:**

1. **Reversibility:** `f(f_inverse(x)) == x`
2. **Idempotence:** `f(f(x)) == f(x)`
3. **Never panics:** `f(x)` always returns, never panics
4. **Bounds:** Output always within valid range
5. **Consistency:** Same input always produces same output

---

## 5. Test Organization

### Naming Conventions

**✅ DO: Use descriptive test names**

```rust
// Good: Describes what is being tested
#[test]
fn test_logo_preset_has_high_color_precision() { }

#[test]
fn test_validates_png_extension_case_insensitive() { }

#[test]
fn test_state_transitions_from_file_selection_to_config() { }

// Bad: Vague names
#[test]
fn test1() { }

#[test]
fn test_config() { }
```

**Pattern:** `test_<what>_<condition>_<expected_result>`

### Setup and Teardown

**Rust doesn't have traditional setup/teardown, but you can:**

```rust
// Helper function for common setup
fn setup_test_app() -> App {
    let mut app = App::new();
    app.input_path = "test.png".to_string();
    app.output_path = "test.svg".to_string();
    app
}

#[test]
fn test_something() {
    let app = setup_test_app();
    // Test with app
}

// For cleanup, use Drop
struct TempFile {
    path: PathBuf,
}

impl Drop for TempFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

#[test]
fn test_with_temp_file() {
    let temp = TempFile {
        path: PathBuf::from("/tmp/test.png"),
    };
    // Use temp file
    // Automatically cleaned up when test ends
}
```

### Shared Test Utilities

**tests/common/mod.rs:**

```rust
// tests/common/mod.rs
pub mod fixtures;
pub mod helpers;

pub fn setup_test_environment() {
    // Common setup
}

pub fn cleanup_test_files() {
    // Common cleanup
}
```

**Usage in tests:**

```rust
// tests/my_test.rs
mod common;

use common::fixtures::TestImages;

#[test]
fn test_something() {
    common::setup_test_environment();

    let images = TestImages::new();
    // Use test images

    common::cleanup_test_files();
}
```

### Test Fixtures

**✅ DO: Use builder pattern for test data**

```rust
pub struct AppFixture {
    app: App,
}

impl AppFixture {
    pub fn new() -> Self {
        Self { app: App::new() }
    }

    pub fn with_input_path(mut self, path: &str) -> Self {
        self.app.input_path = path.to_string();
        self
    }

    pub fn with_state(mut self, state: AppState) -> Self {
        self.app.state = state;
        self
    }

    pub fn build(self) -> App {
        self.app
    }
}

// Usage:
#[test]
fn test_with_fixture() {
    let app = AppFixture::new()
        .with_input_path("test.png")
        .with_state(AppState::ConfigurationForm)
        .build();

    assert_eq!(app.input_path, "test.png");
}
```

---

## 6. Coverage

### Using cargo-tarpaulin

**Install:**
```bash
cargo install cargo-tarpaulin
```

**Run coverage:**
```bash
# Generate coverage report
cargo tarpaulin --out Html

# View results
open tarpaulin-report.html
```

**In CI:**
```bash
cargo tarpaulin --out Xml
# Upload to Codecov or similar
```

### Coverage Goals

**Reasonable targets:**
- **Overall:** 70-80% line coverage
- **Business logic:** 90%+ coverage
- **UI rendering:** Lower priority (hard to test, less critical)
- **Error handling:** 100% (test all error paths)

**✅ DO: Focus on critical paths**

```rust
// Critical: Test thoroughly
pub fn convert_image(input: &Path, output: &Path) -> Result<()> {
    // Conversion logic - must be tested
}

// Less critical: Can have lower coverage
fn format_error_message(e: &AppError) -> String {
    // Formatting logic - less important
}
```

### Hard-to-Test Code Patterns

**Some code is inherently hard to test:**

1. **Terminal I/O** - Use TestBackend or separate logic
2. **File system** - Use traits for abstraction
3. **Time-dependent code** - Inject time source
4. **Random behavior** - Inject RNG seed

**Pattern: Dependency injection**

```rust
// Hard to test
pub fn process() -> Result<()> {
    let timestamp = SystemTime::now();  // Hard to test
    // ...
}

// Easier to test
pub fn process_with_time(timestamp: SystemTime) -> Result<()> {
    // Test can inject specific time
    // ...
}
```

---

## 7. Continuous Integration

### Running Tests in CI

**GitHub Actions example:**

```yaml
# .github/workflows/test.yml
name: Tests

on: [push, pull_request]

jobs:
  test:
    runs-on: ${{ matrix.os }}
    strategy:
      matrix:
        os: [ubuntu-latest, macos-latest, windows-latest]
        rust: [stable, beta]

    steps:
      - uses: actions/checkout@v2

      - name: Install Rust
        uses: actions-rs/toolchain@v1
        with:
          toolchain: ${{ matrix.rust }}
          override: true

      - name: Run tests
        run: cargo test --all-features

      - name: Run tests (release mode)
        run: cargo test --release
```

### Testing on Multiple Platforms

**✅ DO: Test on all target platforms**

```yaml
strategy:
  matrix:
    os: [ubuntu-latest, macos-latest, windows-latest]
```

**Platform-specific tests:**

```rust
#[cfg(target_os = "linux")]
#[test]
fn test_linux_specific() {
    // ...
}

#[cfg(target_os = "windows")]
#[test]
fn test_windows_specific() {
    // ...
}
```

### Clippy Linting

**Add to CI:**

```yaml
- name: Run Clippy
  run: cargo clippy --all-targets --all-features -- -D warnings
```

**Locally:**
```bash
cargo clippy -- -D warnings  # Treat warnings as errors
```

### Formatting with rustfmt

**Add to CI:**

```yaml
- name: Check formatting
  run: cargo fmt -- --check
```

**Locally:**
```bash
cargo fmt           # Format all files
cargo fmt -- --check  # Check without modifying
```

**Configure in rustfmt.toml:**
```toml
max_width = 100
tab_spaces = 4
```

---

## Test Execution Tips

### Running Specific Tests

```bash
# Run all tests
cargo test

# Run specific test
cargo test test_logo_preset

# Run tests matching pattern
cargo test converter_

# Run tests in specific file
cargo test --test converter_tests

# Show output (even for passing tests)
cargo test -- --nocapture

# Run tests in parallel (default)
cargo test

# Run tests serially
cargo test -- --test-threads=1
```

### Test Output

```bash
# Minimal output
cargo test --quiet

# Verbose output
cargo test --verbose

# Show test execution time
cargo test -- --show-output
```

### Benchmarking (Optional)

**For performance-critical code:**

```rust
#[cfg(test)]
mod benches {
    use super::*;

    #[bench]
    fn bench_conversion(b: &mut Bencher) {
        let input = load_test_image();
        let config = ConversionConfig::default();
        let converter = Converter::new(config);

        b.iter(|| {
            converter.convert(&input)
        });
    }
}
```

**Run:**
```bash
cargo bench
```

---

## Testing Checklist

Before committing code:

- [ ] All tests pass (`cargo test`)
- [ ] No clippy warnings (`cargo clippy`)
- [ ] Code is formatted (`cargo fmt`)
- [ ] New features have tests
- [ ] Error cases are tested
- [ ] Coverage is maintained or improved
- [ ] Integration tests pass
- [ ] Tests are named descriptively

---

## Quick Reference

| Task | Command |
|------|---------|
| Run all tests | `cargo test` |
| Run specific test | `cargo test test_name` |
| Run with output | `cargo test -- --nocapture` |
| Run integration tests | `cargo test --test test_file` |
| Run benchmarks | `cargo bench` |
| Check coverage | `cargo tarpaulin` |
| Lint code | `cargo clippy` |
| Format code | `cargo fmt` |
| CI-ready check | `cargo test && cargo clippy && cargo fmt --check` |

---

## Resources

- **The Rust Book** - Chapter 11: Writing Automated Tests
- **cargo test documentation**: https://doc.rust-lang.org/cargo/commands/cargo-test.html
- **proptest**: https://github.com/proptest-rs/proptest
- **cargo-tarpaulin**: https://github.com/xd009642/tarpaulin
- **Ratatui testing**: https://ratatui.rs/how-to/test/

---

## Summary

**Key Testing Principles:**

1. **Test behavior, not implementation** - Tests should survive refactoring
2. **Isolate dependencies** - Use traits and mocks
3. **Test error paths** - Don't just test the happy path
4. **Keep tests simple** - Tests should be easier to understand than the code
5. **Fast tests** - Tests should run quickly (< 1 second total if possible)

**to-svg Testing Strategy:**

- **Unit tests**: Business logic in `app.rs`, `config.rs`, `validation.rs`
- **Integration tests**: Full conversion pipeline in `tests/`
- **Manual testing**: TUI interaction (automated TUI testing is hard)
- **CI/CD**: Run tests on every commit, multiple platforms

**Remember:** Good tests are **readable**, **maintainable**, and **valuable**. Don't test for the sake of coverage - test to prevent bugs and document behavior.
