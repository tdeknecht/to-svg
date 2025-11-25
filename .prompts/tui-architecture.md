# TUI Architecture Best Practices

This guide covers best practices for building terminal user interfaces with Ratatui, based on the to-svg project architecture.

---

## Table of Contents

1. [Application Structure](#1-application-structure)
2. [Event Handling](#2-event-handling)
3. [UI Rendering](#3-ui-rendering)
4. [State Management](#4-state-management)
5. [Terminal Handling](#5-terminal-handling)
6. [Widget Development](#6-widget-development)
7. [Performance Considerations](#7-performance-considerations)

---

## 1. Application Structure

### Separation of Concerns Pattern

The to-svg TUI follows a clean three-layer architecture:

```
main.rs          → Entry point, terminal setup/teardown
├── tui/app.rs   → Application state and business logic
├── tui/ui.rs    → UI rendering (pure functions)
└── tui/handler.rs → Event handling and input processing
```

**Benefits:**
- **Testability**: Each layer can be tested independently
- **Maintainability**: Clear responsibilities
- **Reusability**: UI components can be reused across states

### State Machine Pattern for Screens

**✅ DO: Use enum-based state machines**

```rust
// From src/tui/app.rs
#[derive(Debug, Clone, PartialEq)]
pub enum AppState {
    FileSelection,
    ConfigurationForm,
    Converting,
    Complete { output_path: String },
    Error { message: String },
}
```

**Why this works:**
- Compiler ensures all states are handled (exhaustive matching)
- Each state can carry different data
- State transitions are explicit and type-safe
- Impossible states are impossible to represent

### App Struct Design

**✅ DO: Separate application state from UI state**

```rust
// From src/tui/app.rs
pub struct App {
    // Application state (business logic)
    pub state: AppState,
    pub input_path: String,
    pub output_path: String,

    // UI/Control state
    pub should_quit: bool,
    pub progress: f32,
}
```

**Principle:** Keep UI-specific state (scroll position, selected item, cursor) separate from business logic state (data being processed).

### When to Use App State vs Local State

**App State** - Data that:
- Persists across state transitions
- Is shared between multiple screens
- Represents core application data

```rust
pub struct App {
    pub input_path: String,     // Persists across screens
    pub output_path: String,    // Shared data
}
```

**Local State** - Data that:
- Only matters for one screen
- Can be recreated easily
- Is purely UI-related

```rust
// In a widget or render function
fn render_file_selection(frame: &mut Frame, area: Rect, app: &App) {
    // Local: only needed for this screen render
    let current_line = 0;
    let scroll_offset = 0;
}
```

---

## 2. Event Handling

### Event Loop Best Practices

**✅ DO: Use a timeout-based event loop**

```rust
// From src/main.rs
loop {
    // Render first
    terminal.draw(|frame| ui::render(frame, &app))?;

    // Check quit condition
    if app.should_quit() {
        break;
    }

    // Poll with timeout for responsiveness
    if handler::poll_event(Duration::from_millis(250))? {
        let event = handler::read_event()?;
        // Handle event
    }
}
```

**Why timeout?**
- UI stays responsive even without input
- Allows animations/progress updates
- Prevents blocking indefinitely

**Typical timeout values:**
- **250ms** - Good for most applications (to-svg uses this)
- **16ms** - For smooth animations (60 FPS)
- **1000ms** - For applications with rare updates

### KeyEventKind Filtering

**✅ DO: Filter for Press events only**

```rust
// From src/tui/handler.rs
pub fn handle_key_event(app: &mut App, key: KeyEvent) -> Result<()> {
    // CRITICAL: Only process Press events
    if key.kind != KeyEventKind::Press {
        return Ok(());
    }

    match key.code {
        KeyCode::Char('q') => app.quit(),
        _ => {}
    }
    Ok(())
}
```

**Why?** Without this check:
- Keys trigger twice (once on press, once on release)
- Held keys generate many repeat events
- Application feels sluggish and buggy

### Global vs Screen-Specific Key Handlers

**Pattern: Handle global keys first, then delegate to state**

```rust
pub fn handle_key_event(app: &mut App, key: KeyEvent) -> Result<()> {
    if key.kind != KeyEventKind::Press {
        return Ok(());
    }

    // Global keys (work in any state)
    match key.code {
        KeyCode::Char('q') | KeyCode::Esc => {
            app.quit();
            return Ok(());
        }
        _ => {}
    }

    // State-specific keys
    match &app.state {
        AppState::FileSelection => handle_file_selection_keys(app, key)?,
        AppState::ConfigurationForm => handle_config_keys(app, key)?,
        _ => {}
    }

    Ok(())
}

fn handle_file_selection_keys(app: &mut App, key: KeyEvent) -> Result<()> {
    match key.code {
        KeyCode::Enter => app.next_state()?,
        KeyCode::Tab => { /* focus next field */ },
        _ => {}
    }
    Ok(())
}
```

### Mouse Support (Optional)

```rust
// Handle mouse events
if let Event::Mouse(mouse) = event {
    match mouse.kind {
        MouseEventKind::Down(MouseButton::Left) => {
            // Handle click
        }
        _ => {}
    }
}
```

**Note:** to-svg doesn't use mouse input (keyboard-focused), but it's available if needed.

---

## 3. UI Rendering

### Layout Constraint Strategies

**Use `Layout::default()` to split screen space**

```rust
// From src/tui/ui.rs
let chunks = Layout::default()
    .direction(Direction::Vertical)
    .constraints([
        Constraint::Length(3),  // Fixed height: title
        Constraint::Min(0),     // Flexible: content
        Constraint::Length(3),  // Fixed height: footer
    ])
    .split(frame.area());

render_title(frame, chunks[0]);
render_content(frame, chunks[1]);
render_footer(frame, chunks[2]);
```

**Constraint Types:**
- **Length(n)** - Exact size (n cells)
- **Min(n)** - At least n cells, can grow
- **Max(n)** - At most n cells
- **Percentage(n)** - n% of available space
- **Ratio(num, den)** - Fraction of space (num/den)

**✅ DO: Use semantic layouts**

```rust
// Good: Clear intent
constraints([
    Constraint::Length(3),  // Header
    Constraint::Min(10),    // Content (needs space)
    Constraint::Length(2),  // Status bar
])

// Bad: Magic numbers without context
constraints([
    Constraint::Percentage(10),
    Constraint::Percentage(80),
    Constraint::Percentage(10),
])
```

### Widget Composition Patterns

**✅ DO: Break UI into small, focused functions**

```rust
// From src/tui/ui.rs
pub fn render(frame: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(3),
        ])
        .split(frame.area());

    render_title(frame, chunks[0]);

    // Delegate to state-specific renderer
    match &app.state {
        AppState::FileSelection => render_file_selection(frame, chunks[1], app),
        AppState::Converting => render_converting(frame, chunks[1], app),
        _ => {}
    }

    render_footer(frame, chunks[2], &app.state);
}
```

**Benefits:**
- Each function is focused and testable
- Easy to modify individual screens
- Reusable components

### Styling and Theming

**✅ DO: Define color constants for consistency**

```rust
// Define once
const PRIMARY_COLOR: Color = Color::Cyan;
const SUCCESS_COLOR: Color = Color::Green;
const ERROR_COLOR: Color = Color::Red;
const HIGHLIGHT_COLOR: Color = Color::Yellow;

// Use throughout
Style::default().fg(PRIMARY_COLOR)
Style::default().fg(ERROR_COLOR).add_modifier(Modifier::BOLD)
```

**✅ DO: Create style helpers**

```rust
fn success_style() -> Style {
    Style::default()
        .fg(Color::Green)
        .add_modifier(Modifier::BOLD)
}

fn error_style() -> Style {
    Style::default()
        .fg(Color::Red)
        .add_modifier(Modifier::BOLD)
}

// Usage:
Line::from(Span::styled("✓ Success", success_style()))
```

### Avoiding Unnecessary Redraws

**The pattern used in to-svg naturally avoids issues:**

```rust
loop {
    terminal.draw(|frame| ui::render(frame, &app))?;  // Redraw every iteration

    if handler::poll_event(timeout)? {
        // Only process events when they occur
        let event = handler::read_event()?;
        handler::handle_key_event(&mut app, key)?;
    }
}
```

Ratatui handles dirty checking internally - it only updates changed cells.

**For complex apps with animations:**
```rust
// Track if redraw is needed
let mut needs_redraw = true;

loop {
    if needs_redraw {
        terminal.draw(|frame| ui::render(frame, &app))?;
        needs_redraw = false;
    }

    if handler::poll_event(timeout)? {
        let event = handler::read_event()?;
        needs_redraw = handler::handle_key_event(&mut app, key)?;  // Returns bool
    }

    // For progress bars, always redraw:
    if app.state == AppState::Converting {
        needs_redraw = true;
    }
}
```

---

## 4. State Management

### Enum-Based State Machines

**✅ DO: Make invalid states unrepresentable**

```rust
// Good: Impossible to have Complete without output_path
pub enum AppState {
    Converting,
    Complete { output_path: String },
}

// Bad: output_path might be None when Complete
pub enum AppState {
    Converting,
    Complete,
}
pub struct App {
    pub state: AppState,
    pub output_path: Option<String>,  // Could be None in Complete state!
}
```

### State Transition Validation

**✅ DO: Validate transitions in methods**

```rust
// From src/tui/app.rs
impl App {
    pub fn next_state(&mut self) -> Result<()> {
        self.state = match &self.state {
            AppState::FileSelection => {
                // Validate before transitioning
                if self.input_path.is_empty() {
                    return Err(AppError::Other("No input file selected".to_string()));
                }
                AppState::ConfigurationForm
            }
            AppState::ConfigurationForm => AppState::Converting,
            AppState::Converting => AppState::Complete {
                output_path: self.output_path.clone(),
            },
            AppState::Complete { .. } => AppState::FileSelection,
            AppState::Error { .. } => AppState::FileSelection,
        };
        Ok(())
    }
}
```

### Passing Data Between Screens

**Pattern 1: Store in App struct**
```rust
pub struct App {
    // Data that persists across screens
    pub input_path: String,
    pub output_path: String,
    pub config: ConversionConfig,
}
```

**Pattern 2: Carry in state enum**
```rust
pub enum AppState {
    ConfigForm { temp_config: ConversionConfig },
    Converting { config: ConversionConfig },
    Complete { result: ConversionResult },
}
```

**Use Pattern 1 when:** Data is needed by multiple states
**Use Pattern 2 when:** Data is only relevant to specific state transitions

### Progress Tracking Patterns

**✅ DO: Update progress in app state**

```rust
pub struct App {
    pub progress: f32,  // 0.0 to 1.0
}

// In conversion logic:
app.progress = 0.25;  // 25% complete

// In UI:
fn render_converting(frame: &mut Frame, area: Rect, app: &App) {
    let percent = (app.progress * 100.0) as u16;
    let text = format!("Progress: {}%", percent);
    // Render progress bar
}
```

**For indeterminate progress (spinner):**
```rust
pub struct App {
    pub spinner_state: usize,
}

// Update in event loop
if app.state == AppState::Converting {
    app.spinner_state = (app.spinner_state + 1) % 4;
}

// Render
let spinner = ["⠋", "⠙", "⠹", "⠸"];
let frame_char = spinner[app.spinner_state];
```

---

## 5. Terminal Handling

### Raw Mode Setup/Teardown

**✅ DO: Use RAII pattern with proper cleanup**

```rust
// From src/main.rs
fn main() -> Result<(), AppError> {
    setup_terminal()?;

    let result = run();  // Run app

    // ALWAYS restore terminal, even on error
    restore_terminal()?;

    result
}

fn setup_terminal() -> Result<(), AppError> {
    enable_raw_mode()
        .map_err(|e| AppError::TerminalError(e.to_string()))?;

    stdout()
        .execute(EnterAlternateScreen)
        .map_err(|e| AppError::TerminalError(e.to_string()))?;

    Ok(())
}

fn restore_terminal() -> Result<(), AppError> {
    disable_raw_mode()
        .map_err(|e| AppError::TerminalError(e.to_string()))?;

    stdout()
        .execute(LeaveAlternateScreen)
        .map_err(|e| AppError::TerminalError(e.to_string()))?;

    Ok(())
}
```

**What Raw Mode Does:**
- Disables line buffering (get input immediately, no Enter needed)
- Disables echo (you control what's displayed)
- Disables Ctrl+C default behavior (you handle it)

### Alternate Screen Usage

**Alternate screen = separate buffer from normal terminal**

Benefits:
- User's terminal history is preserved
- Clean slate for your UI
- Exit leaves no trace

```rust
use crossterm::terminal::{EnterAlternateScreen, LeaveAlternateScreen};

// Enter alternate screen
stdout().execute(EnterAlternateScreen)?;

// Run TUI
// ...

// Leave alternate screen (back to normal terminal)
stdout().execute(LeaveAlternateScreen)?;
```

### Terminal Restoration on Panic

**✅ DO: Set up panic hook to restore terminal**

```rust
fn main() -> Result<(), AppError> {
    // Set up panic hook BEFORE entering raw mode
    let original_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic_info| {
        // Restore terminal on panic
        let _ = disable_raw_mode();
        let _ = execute!(io::stdout(), LeaveAlternateScreen);

        // Call original panic handler
        original_hook(panic_info);
    }));

    setup_terminal()?;
    let result = run();
    restore_terminal()?;

    result
}
```

**Why?** If your app panics without this, the user's terminal will be left in raw mode (no echo, weird behavior).

### Cross-Platform Considerations

**✅ DO: Use crossterm for platform abstraction**

Crossterm handles platform differences automatically:
- Windows vs Unix terminal APIs
- Key code variations
- Color support detection

**✅ DO: Test on multiple platforms**
- Linux, macOS, Windows
- Different terminal emulators (Terminal, iTerm2, Windows Terminal, etc.)

**Common issues:**
- **Alt key:** Some terminals use Alt for menus
- **Fn keys:** May be captured by terminal/OS
- **Colors:** Not all terminals support all colors

---

## 6. Widget Development

### Creating Reusable Custom Widgets

**Pattern: Stateless widget struct**

```rust
pub struct FilePickerWidget {
    pub current_path: String,
    pub is_focused: bool,
}

impl FilePickerWidget {
    pub fn new(path: String) -> Self {
        Self {
            current_path: path,
            is_focused: false,
        }
    }

    pub fn render(&self, frame: &mut Frame, area: Rect) {
        let style = if self.is_focused {
            Style::default().fg(Color::Yellow)
        } else {
            Style::default()
        };

        let paragraph = Paragraph::new(self.current_path.clone())
            .style(style)
            .block(Block::default().borders(Borders::ALL).title("File Path"));

        frame.render_widget(paragraph, area);
    }
}
```

### Stateful vs Stateless Widgets

**Stateless** - No internal state, renders based on props:
```rust
fn render_button(frame: &mut Frame, area: Rect, label: &str, focused: bool) {
    // Renders based on parameters only
}
```

**Stateful** - Maintains state between renders:
```rust
struct TextInput {
    content: String,
    cursor: usize,
}

impl TextInput {
    fn handle_input(&mut self, c: char) {
        self.content.insert(self.cursor, c);
        self.cursor += 1;
    }
}
```

**✅ DO: Prefer stateless when possible** - Easier to reason about and test.

### Input Handling in Widgets

**Pattern: Widget handles its own events**

```rust
impl TextInput {
    pub fn handle_key(&mut self, key: KeyEvent) -> bool {
        match key.code {
            KeyCode::Char(c) => {
                self.content.insert(self.cursor, c);
                self.cursor += 1;
                true  // Handled
            }
            KeyCode::Backspace => {
                if self.cursor > 0 {
                    self.cursor -= 1;
                    self.content.remove(self.cursor);
                }
                true
            }
            _ => false  // Not handled
        }
    }
}

// In main event handler:
if let Some(widget) = app.active_widget() {
    if widget.handle_key(key) {
        return Ok(());  // Widget handled it
    }
}
// Handle app-level keys
```

---

## 7. Performance Considerations

### Efficient Rendering Strategies

**Ratatui is already optimized:**
- Only updates changed cells
- Double buffering prevents flicker
- Efficient terminal write batching

**Your job:** Don't create unnecessary work
```rust
// Bad: Creating new strings every frame
fn render(frame: &mut Frame, counter: usize) {
    let text = format!("Count: {}", counter);  // Allocates every frame
}

// Better: Only allocate when value changes
fn render(frame: &mut Frame, app: &App) {
    // app.display_text is updated only when needed
    let text = &app.display_text;
}
```

### Debouncing User Input

**For rapid input (like typing):**

```rust
use std::time::Instant;

pub struct App {
    last_input_time: Instant,
    input_buffer: String,
}

impl App {
    pub fn handle_char_input(&mut self, c: char) {
        self.input_buffer.push(c);
        self.last_input_time = Instant::now();
    }

    pub fn should_process_input(&self) -> bool {
        // Only process if no input for 300ms
        self.last_input_time.elapsed() > Duration::from_millis(300)
    }
}
```

**Use case:** Search-as-you-type, auto-save, etc.

### Handling Large Data Sets

**✅ DO: Implement virtual scrolling**

```rust
pub struct ListWidget {
    pub items: Vec<String>,
    pub scroll_offset: usize,
    pub visible_lines: usize,
}

impl ListWidget {
    pub fn render(&self, frame: &mut Frame, area: Rect) {
        let visible_lines = area.height as usize;

        // Only render visible items
        let visible_items = self.items
            .iter()
            .skip(self.scroll_offset)
            .take(visible_lines);

        // Render visible_items...
    }

    pub fn scroll_down(&mut self) {
        if self.scroll_offset + self.visible_lines < self.items.len() {
            self.scroll_offset += 1;
        }
    }
}
```

**Don't render all 10,000 items - just the 20-30 that fit on screen.**

### Async Operations

**For long-running operations (like conversion):**

```rust
use std::sync::mpsc;
use std::thread;

// In app:
let (tx, rx) = mpsc::channel();

// Start conversion in background
thread::spawn(move || {
    let result = convert_image();
    tx.send(result).unwrap();
});

// In event loop:
if let Ok(result) = app.result_receiver.try_recv() {
    app.state = AppState::Complete { result };
}
```

**Pattern used in to-svg (simpler):**
- Short operations: Run synchronously
- Show "Converting..." screen while working
- For longer ops: Use threads + channels as above

---

## Architecture Patterns Summary

### The to-svg Architecture

```
┌─────────────────────────────────────────┐
│              main.rs                    │
│  - Terminal setup/teardown              │
│  - Main event loop                      │
│  - Panic handler                        │
└──────────────┬──────────────────────────┘
               │
       ┌───────┴───────┬───────────────┐
       │               │               │
       ▼               ▼               ▼
  ┌────────┐     ┌─────────┐    ┌──────────┐
  │ app.rs │     │  ui.rs  │    │handler.rs│
  │        │     │         │    │          │
  │ State  │────▶│ Render  │    │  Events  │
  │ Logic  │     │ (pure)  │    │          │
  └────────┘     └─────────┘    └─────┬────┘
       ▲                              │
       └──────────────────────────────┘
```

**Data flow:**
1. Event occurs → Handler processes it
2. Handler modifies App state
3. App state changes → UI re-renders
4. UI reads App state (never modifies)

---

## Quick Reference

| Task | Pattern | File |
|------|---------|------|
| Add new screen | Add AppState variant | src/tui/app.rs |
| Handle new key | Update handle_key_event | src/tui/handler.rs |
| Create UI component | Add render_xxx function | src/tui/ui.rs |
| State transition | Update next_state/previous_state | src/tui/app.rs |
| Progress bar | Update app.progress field | src/tui/app.rs |
| Layout screen | Use Layout::default() | src/tui/ui.rs |
| Global key (like quit) | Handle before state match | src/tui/handler.rs |
| Screen-specific key | Handle in state match branch | src/tui/handler.rs |

---

## Further Resources

- **Ratatui Documentation**: https://ratatui.rs/
- **Ratatui Book**: https://ratatui.rs/book/
- **Ratatui Examples**: https://github.com/ratatui/ratatui/tree/main/examples
- **Crossterm Documentation**: https://docs.rs/crossterm/

**Example TUI apps to study:**
- **bottom**: System monitor (https://github.com/ClementTsang/bottom)
- **gitui**: Git TUI (https://github.com/extrawurst/gitui)
- **spotify-tui**: Spotify client (https://github.com/Rigellute/spotify-tui)
