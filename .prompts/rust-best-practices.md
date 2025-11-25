# Rust Best Practices for to-svg

This guide covers idiomatic Rust patterns and best practices specific to the to-svg project. As you're learning Rust, these patterns will help you write safe, efficient, and maintainable code.

---

## Table of Contents

1. [Ownership & Borrowing](#1-ownership--borrowing)
2. [Error Handling](#2-error-handling)
3. [Type System](#3-type-system)
4. [Module Organization](#4-module-organization)
5. [Performance & Efficiency](#5-performance--efficiency)
6. [Idiomatic Patterns](#6-idiomatic-patterns)
7. [Common Pitfalls for Beginners](#7-common-pitfalls-for-beginners)

---

## 1. Ownership & Borrowing

Rust's ownership system is its defining feature. Understanding it is key to writing Rust code.

### Core Concepts

**Ownership Rules:**
1. Each value has a single owner
2. When the owner goes out of scope, the value is dropped
3. You can borrow references (&) without taking ownership

### When to Use References vs Owned Values

**✅ DO: Use references for reading data**
```rust
// From src/tui/ui.rs
fn render_file_selection(frame: &mut Frame, area: Rect, app: &App) {
    // We only need to read app, not modify or own it
    let text = vec![
        Line::from(vec![
            Span::raw("Input:  "),
            Span::styled(&app.input_path, Style::default().fg(Color::Yellow)),
        ]),
    ];
}
```

**✅ DO: Use mutable references for modifying data**
```rust
// From src/tui/handler.rs
pub fn handle_key_event(app: &mut App, key: KeyEvent) -> Result<()> {
    // We need to modify app, so we use &mut
    match key.code {
        KeyCode::Char('q') => {
            app.quit();  // Modifies app
        }
        _ => {}
    }
    Ok(())
}
```

**✅ DO: Take ownership when transferring data**
```rust
// From src/converter/processor.rs
impl Converter {
    pub fn new(config: ConversionConfig) -> Self {
        // config is moved into Converter, we take ownership
        Converter { config }
    }
}
```

**❌ DON'T: Clone unnecessarily**
```rust
// Bad: Unnecessary clone
fn process_path(path: String) {
    let path_copy = path.clone();  // Wasteful!
    println!("{}", path_copy);
}

// Good: Borrow instead
fn process_path(path: &str) {
    println!("{}", path);
}
```

### Common Borrowing Patterns in TUI Code

**Pattern 1: Immutable app state with mutable frame**
```rust
// Typical TUI rendering function signature
fn render(frame: &mut Frame, app: &App) {
    // frame is modified (drawing), app is only read
}
```

**Pattern 2: Event handler modifies state**
```rust
// Typical event handler signature
fn handle_event(app: &mut App, event: Event) -> Result<()> {
    // app is modified based on events
}
```

**Pattern 3: Passing slices instead of vectors**
```rust
// Bad: Forces allocation
fn process_lines(lines: Vec<String>) { }

// Good: Accepts borrowed slice
fn process_lines(lines: &[String]) { }
```

### Lifetime Basics

Most of the time, Rust infers lifetimes. When it doesn't:

```rust
// This function returns a reference, Rust needs to know its lifetime
// 'a says "the returned reference lives as long as the input"
fn get_first_word<'a>(text: &'a str) -> &'a str {
    text.split_whitespace().next().unwrap_or("")
}
```

**In this project, you rarely need explicit lifetimes because:**
- Most functions don't return references
- Structs own their data (like `App` owns `input_path: String`)
- References are temporary (function parameters)

---

## 2. Error Handling

Rust doesn't have exceptions. Instead, it uses `Result<T, E>` for operations that can fail.

### Using Result<T, E> Effectively

**✅ DO: Use Result for operations that can fail**
```rust
// From src/utils/validation.rs
pub fn validate_input_file(path: &str) -> Result<()> {
    let path_obj = Path::new(path);

    if !path_obj.exists() {
        return Err(AppError::FileNotFound {
            path: path.to_string(),
        });
    }

    Ok(())  // Success returns Ok
}
```

**✅ DO: Use the ? operator for error propagation**
```rust
// From src/main.rs
fn main() -> Result<(), AppError> {
    setup_terminal()?;  // If this fails, return the error immediately
    let result = run()?;  // Same here
    restore_terminal()?;  // And here
    Ok(result)
}
```

The `?` operator is shorthand for:
```rust
// This:
setup_terminal()?;

// Is equivalent to:
match setup_terminal() {
    Ok(val) => val,
    Err(e) => return Err(e),
}
```

### Custom Error Types with thiserror

**✅ DO: Create descriptive error variants**
```rust
// From src/utils/error.rs
#[derive(Error, Debug)]
pub enum AppError {
    #[error("Failed to read file: {path}")]
    FileRead { path: String },

    #[error("Invalid image format: expected PNG")]
    InvalidImageFormat,

    #[error("Terminal error: {0}")]
    TerminalError(String),
}
```

Benefits:
- Each error type has context
- Automatic Display implementation via #[error]
- Can pattern match on specific errors

### Converting Between Error Types

**✅ DO: Implement From for automatic conversion**
```rust
// From src/utils/error.rs
impl From<std::io::Error> for AppError {
    fn from(err: std::io::Error) -> Self {
        AppError::Other(err.to_string())
    }
}

// Now you can use ? with io::Error functions:
fn read_file() -> Result<String> {
    let content = std::fs::read_to_string("file.txt")?;  // Auto-converts io::Error to AppError
    Ok(content)
}
```

### When to use expect() vs proper error handling

**✅ DO: Use expect() only for truly impossible errors**
```rust
// OK: We just checked this path exists
if path.exists() {
    let file = File::open(&path).expect("File should exist, we just checked");
}
```

**✅ DO: Use proper error handling for user-facing operations**
```rust
// Good: User might provide bad input
pub fn load_image(path: &str) -> Result<DynamicImage> {
    image::open(path).map_err(|e| AppError::ImageLoadError(e.to_string()))
}
```

**❌ DON'T: Use unwrap() or expect() in production code**
```rust
// Bad: This panics if the file doesn't exist
let content = std::fs::read_to_string("config.json").unwrap();

// Good: Handle the error
let content = std::fs::read_to_string("config.json")
    .map_err(|e| AppError::FileRead { path: "config.json".to_string() })?;
```

### Result Type Alias

**✅ DO: Create a type alias for your Result type**
```rust
// From src/utils/error.rs
pub type Result<T> = std::result::Result<T, AppError>;

// Now you can write:
fn my_function() -> Result<String> {  // Instead of Result<String, AppError>
    Ok("success".to_string())
}
```

---

## 3. Type System

Rust's type system is powerful and ensures safety at compile time.

### Enum Patterns for State Machines

**✅ DO: Use enums with data for state machines**
```rust
// From src/tui/app.rs
#[derive(Debug, Clone, PartialEq)]
pub enum AppState {
    FileSelection,
    ConfigurationForm,
    Converting,
    Complete { output_path: String },  // Variants can hold data!
    Error { message: String },
}
```

Benefits:
- Each state can have associated data
- Compiler ensures you handle all cases with `match`
- Type-safe state transitions

**✅ DO: Use pattern matching to extract data**
```rust
// From src/tui/ui.rs
match &app.state {
    AppState::FileSelection => render_file_selection(frame, area, app),
    AppState::Complete { output_path } => render_complete(frame, area, output_path),
    AppState::Error { message } => render_error(frame, area, message),
    _ => {}
}
```

### Using Option<T> for Optional Values

Option represents a value that might not exist:
```rust
pub enum Option<T> {
    Some(T),    // Has a value
    None,       // No value
}
```

**✅ DO: Use Option instead of null or empty strings**
```rust
pub struct App {
    pub input_path: String,           // Always has a value (might be empty)
    pub selected_preset: Option<Preset>,  // Might not be selected yet
}

// Check if value exists:
if let Some(preset) = app.selected_preset {
    println!("Using preset: {:?}", preset);
}

// Or provide a default:
let preset = app.selected_preset.unwrap_or(Preset::Logo);
```

### Trait Implementations

Traits are like interfaces in other languages.

**Common derived traits:**
```rust
// From src/converter/config.rs
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ColorMode {
    Color,
    BlackAndWhite,
}
```

- **Debug**: Lets you print with `{:?}`
- **Clone**: Allows `.clone()` to create copies
- **Copy**: Allows implicit copying for small types
- **PartialEq**: Allows `==` comparison

**✅ DO: Implement Default for types with sensible defaults**
```rust
// From src/converter/config.rs
impl Default for ConversionConfig {
    fn default() -> Self {
        ConversionConfig {
            color_mode: ColorMode::Color,
            color_precision: 6,
            filter_speckle: 4,
            // ...
        }
    }
}

// Now you can:
let config = ConversionConfig::default();
```

**✅ DO: Implement From for type conversions**
```rust
// Example: Convert string to error
impl From<String> for AppError {
    fn from(msg: String) -> Self {
        AppError::Other(msg)
    }
}

// Now you can:
let error: AppError = "Something went wrong".to_string().into();
```

---

## 4. Module Organization

Rust's module system controls code organization and visibility.

### Re-exports with `pub use`

**✅ DO: Re-export commonly used types at module root**
```rust
// From src/lib.rs
pub mod converter;
pub mod tui;
pub mod utils;

// Re-export key types for easy access
pub use converter::{ConversionConfig, Converter};
pub use tui::App;
pub use utils::AppError;

// Now users can write:
use make_svg::App;  // Instead of use make_svg::tui::App;
```

### Visibility Modifiers

Rust has fine-grained visibility control:

```rust
pub fn public_function() {}         // Visible everywhere
pub(crate) fn crate_only() {}      // Only within this crate
pub(super) fn parent_only() {}     // Only in parent module
fn private_function() {}            // Only in this module
```

**✅ DO: Use appropriate visibility**
```rust
// From src/tui/handler.rs
// Public because main.rs needs it
pub fn handle_key_event(app: &mut App, key: KeyEvent) -> Result<()> { }

// Could be pub(crate) - only used within make_svg crate
pub fn poll_event(timeout: Duration) -> Result<bool> { }

// Private helper functions (no pub)
fn is_navigation_key(key: &KeyCode) -> bool { }
```

### Module File Structure (mod.rs pattern)

```
src/
├── converter/
│   ├── mod.rs          # Module root, declares submodules
│   ├── config.rs       # Submodule
│   └── processor.rs    # Submodule
```

**In mod.rs:**
```rust
// Declare submodules
pub mod config;
pub mod processor;

// Re-export main types
pub use config::ConversionConfig;
pub use processor::Converter;
```

---

## 5. Performance & Efficiency

Write clean code first, then optimize if needed. Rust is fast by default.

### String vs &str Choices

**Use `String` when:**
- You need to own the data
- The string will be modified
- Returning from a function

**Use `&str` when:**
- You're just reading the string
- Passing to a function
- Referencing string literals

```rust
// Good: Function signature
fn validate_extension(filename: &str) -> bool {
    filename.ends_with(".png")
}

// Good: Struct field that owns data
pub struct App {
    pub input_path: String,  // Owns the data
}

// Good: String literals are &str
let message: &str = "Hello, world!";
```

### Vec vs Slice References

```rust
// Bad: Forces caller to create Vec
fn process_items(items: Vec<Item>) { }

// Good: Accepts any slice
fn process_items(items: &[Item]) { }

// Caller can pass:
process_items(&vec);           // Vec<Item>
process_items(&[item1, item2]); // Array
process_items(&items[0..5]);    // Slice of Vec
```

### Avoiding Unnecessary Allocations

**❌ DON'T: Clone in loops**
```rust
// Bad
for item in items {
    let copy = item.clone();  // Allocates on each iteration
    process(copy);
}

// Good: Borrow instead
for item in &items {
    process(item);  // Just a reference
}
```

**❌ DON'T: Convert to String when &str works**
```rust
// Bad
fn display_message(msg: String) {
    println!("{}", msg);
}
display_message(app.status.clone());  // Unnecessary clone and allocation

// Good
fn display_message(msg: &str) {
    println!("{}", msg);
}
display_message(&app.status);  // Just a borrow
```

### When to Use Box, Rc, Arc

For this project, you rarely need these. But for completeness:

**Box<T>**: Heap allocation for large data
```rust
// Use when T is very large and you want to avoid stack overflow
let large_data = Box::new(HugeStruct::new());
```

**Rc<T>**: Reference counting for shared ownership (single-threaded)
```rust
use std::rc::Rc;
// Multiple owners of the same data
let data = Rc::new(expensive_data);
let copy1 = Rc::clone(&data);  // Cheap, just increments counter
let copy2 = Rc::clone(&data);
```

**Arc<T>**: Atomic reference counting (thread-safe)
```rust
use std::sync::Arc;
// Share data between threads
let data = Arc::new(shared_state);
let data_clone = Arc::clone(&data);
thread::spawn(move || {
    // Use data_clone in thread
});
```

---

## 6. Idiomatic Patterns

Patterns that make your Rust code feel "Rusty."

### Builder Pattern for Configuration

**✅ DO: Use builder methods for ergonomic APIs**
```rust
// From src/converter/config.rs
impl ConversionConfig {
    pub fn logo_preset() -> Self {
        ConversionConfig {
            preset: Preset::Logo,
            color_precision: 6,
            ..Default::default()  // Fill remaining fields from default
        }
    }
}

// Usage:
let config = ConversionConfig::logo_preset();
```

### Method Chaining

**✅ DO: Return Self for chainable methods**
```rust
impl ConversionConfig {
    pub fn with_precision(mut self, precision: u8) -> Self {
        self.color_precision = precision;
        self
    }

    pub fn with_speckle_filter(mut self, size: usize) -> Self {
        self.filter_speckle = size;
        self
    }
}

// Usage:
let config = ConversionConfig::default()
    .with_precision(8)
    .with_speckle_filter(2);
```

### Iterator Patterns

**✅ DO: Use iterators instead of manual loops**
```rust
// Instead of:
let mut total = 0;
for item in items {
    if item.active {
        total += item.value;
    }
}

// Use:
let total: i32 = items
    .iter()
    .filter(|item| item.active)
    .map(|item| item.value)
    .sum();
```

### Match Exhaustiveness

**✅ DO: Handle all cases explicitly**
```rust
// Good: Compiler ensures all states are handled
match app.state {
    AppState::FileSelection => handle_file_selection(),
    AppState::ConfigurationForm => handle_config(),
    AppState::Converting => handle_converting(),
    AppState::Complete { .. } => handle_complete(),
    AppState::Error { .. } => handle_error(),
}
```

**Use `_` only when intentional:**
```rust
// Acceptable: Explicitly ignoring other cases
match key.code {
    KeyCode::Char('q') => app.quit(),
    KeyCode::Enter => app.next_state()?,
    _ => {}  // Intentionally ignore other keys
}
```

---

## 7. Common Pitfalls for Beginners

### Pitfall 1: Fighting the Borrow Checker

**Problem: Can't borrow as mutable while borrowed as immutable**
```rust
// Doesn't compile
let mut app = App::new();
let state_ref = &app.state;
app.next_state();  // Error: can't mutate while state_ref exists
println!("{:?}", state_ref);
```

**Solution: Limit scope of borrows**
```rust
let mut app = App::new();
{
    let state_ref = &app.state;
    println!("{:?}", state_ref);
}  // state_ref goes out of scope here
app.next_state();  // Now this works
```

### Pitfall 2: Moving Values Accidentally

**Problem: Value moved into function**
```rust
let path = String::from("/tmp/file.png");
process(path);  // path is moved here
println!("{}", path);  // Error: path was moved
```

**Solution: Pass a reference instead**
```rust
let path = String::from("/tmp/file.png");
process(&path);  // Borrow, don't move
println!("{}", path);  // Works!
```

### Pitfall 3: String vs &str Confusion

**Problem: Type mismatch**
```rust
fn takes_str(s: &str) {}

let owned = String::from("hello");
takes_str(owned);  // Error: expected &str, found String
```

**Solution: Use & to convert String to &str**
```rust
takes_str(&owned);  // &String coerces to &str
```

### Pitfall 4: Lifetime Annotation Confusion

**Problem: Compiler asks for lifetimes**
```rust
// Error: missing lifetime specifier
fn first_word(s: &str) -> &str {
    s.split_whitespace().next().unwrap()
}
```

**Solution: Add lifetime annotations**
```rust
// The returned &str lives as long as the input &str
fn first_word<'a>(s: &'a str) -> &'a str {
    s.split_whitespace().next().unwrap()
}
```

**Or: Return owned data to avoid lifetimes**
```rust
// Returns owned String instead of reference
fn first_word(s: &str) -> String {
    s.split_whitespace()
        .next()
        .unwrap()
        .to_string()  // Convert &str to String
}
```

### Pitfall 5: Not Using ?  Operator

**Problem: Verbose error handling**
```rust
fn process() -> Result<()> {
    match validate_input() {
        Ok(_) => {},
        Err(e) => return Err(e),
    }
    match load_file() {
        Ok(_) => {},
        Err(e) => return Err(e),
    }
    Ok(())
}
```

**Solution: Use ? for cleaner code**
```rust
fn process() -> Result<()> {
    validate_input()?;
    load_file()?;
    Ok(())
}
```

---

## Quick Reference

### Common Patterns in This Project

| Pattern | Example | File |
|---------|---------|------|
| State machine enum | `AppState` | src/tui/app.rs |
| Custom error type | `AppError` | src/utils/error.rs |
| Result type alias | `type Result<T> = ...` | src/utils/error.rs |
| Default implementation | `impl Default for ConversionConfig` | src/converter/config.rs |
| Module re-exports | `pub use app::App;` | src/tui/mod.rs |
| Event handler | `handle_key_event(&mut App, KeyEvent)` | src/tui/handler.rs |
| Input validation | `validate_input_file(&str) -> Result<()>` | src/utils/validation.rs |

### When in Doubt

1. **Can't figure out ownership?** Try borrowing with `&` first
2. **Compiler error about lifetimes?** Return owned data instead of references
3. **Need to share data?** Use `&` for borrowing, `clone()` as last resort
4. **Function failing?** Return `Result<T>` and use `?` operator
5. **Don't know which type?** Use `String` for owned, `&str` for borrowed text

---

## Further Learning

- **The Rust Book** - Chapters 4 (Ownership), 9 (Error Handling), 10 (Generics & Traits)
- **Rust by Example** - Practical code examples
- **Rustlings** - Interactive exercises (https://rustlings.cool)
- **Clippy** - Linter for Rust best practices (`cargo clippy`)

Run `cargo clippy` regularly to catch common mistakes and learn idiomatic patterns!
