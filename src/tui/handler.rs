// Event handling logic
use crate::tui::app::{App, AppState};
use crate::utils::error::Result;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use std::time::Duration;

// RUST LEARNING NOTE: pub(crate) means "public within this crate but not outside"
// This is a way to control visibility of internal APIs

/// Handles keyboard events
///
/// RUST LEARNING NOTE: Following event handling pattern from
/// .prompts/tui-architecture.md Section 2 - Event Handling
pub fn handle_key_event(app: &mut App, key: KeyEvent) -> Result<()> {
    // RUST LEARNING NOTE: Only process key press events, not release or repeat
    // This prevents double-triggering on key release
    // Following pattern from .prompts/tui-architecture.md Section 2
    if key.kind != KeyEventKind::Press {
        return Ok(());
    }

    // Handle global keys first (work in any state)
    // RUST LEARNING NOTE: Check for Ctrl+C to quit (works on both Windows and Mac)
    if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
        app.quit();
        return Ok(());
    }

    // Esc also quits (doesn't conflict with text input)
    if key.code == KeyCode::Esc {
        app.quit();
        return Ok(());
    }

    // Handle state-specific keys
    // RUST LEARNING NOTE: Match on the state to handle keys differently per screen
    match &app.state {
        AppState::FileSelection => handle_file_selection_keys(app, key)?,
        AppState::ConfigurationForm => {
            // Handle config form keys
            use crate::converter::config::Preset;

            match key.code {
                // Preset selection with number keys
                KeyCode::Char('1') => {
                    app.set_preset(Preset::Logo);
                }
                KeyCode::Char('2') => {
                    app.set_preset(Preset::Icon);
                }
                KeyCode::Char('3') => {
                    app.set_preset(Preset::Photo);
                }
                // Navigation
                KeyCode::Enter | KeyCode::Char('n') | KeyCode::Char('N') => {
                    app.next_state()?;
                }
                KeyCode::Char('b') | KeyCode::Char('B') => {
                    app.previous_state()?;
                }
                _ => {}
            }
        }
        _ => {
            // For other states, use simple navigation
            match key.code {
                KeyCode::Enter | KeyCode::Char('n') | KeyCode::Char('N') => {
                    app.next_state()?;
                }
                KeyCode::Char('b') | KeyCode::Char('B') => {
                    app.previous_state()?;
                }
                _ => {}
            }
        }
    }

    Ok(())
}

/// Handle keys specific to file selection screen
///
/// RUST LEARNING NOTE: Helper function for state-specific key handling
/// This pattern keeps the main handler clean and focused
fn handle_file_selection_keys(app: &mut App, key: KeyEvent) -> Result<()> {
    use crate::tui::app::FocusedField;

    // Try to let the focused widget handle the key first
    let handled = match app.focused_field {
        FocusedField::InputPath => app.input_path_widget.handle_key(key),
        FocusedField::OutputPath => app.output_path_widget.handle_key(key),
    };

    // If widget handled it, we're done
    if handled {
        return Ok(());
    }

    // Handle navigation keys that widgets don't handle
    match key.code {
        KeyCode::Tab => {
            // Tab switches focus between fields
            app.focus_next();
        }
        KeyCode::BackTab => {
            // Shift+Tab goes backwards
            app.focus_previous();
        }
        KeyCode::Enter => {
            // Sync paths and validate before moving to next screen
            app.sync_paths();
            if app.validate_paths() {
                app.next_state()?;
            }
            // If validation fails, error messages will be displayed in UI
        }
        KeyCode::Char('b') | KeyCode::Char('B') => {
            app.previous_state()?;
        }
        _ => {}
    }

    Ok(())
}

/// Polls for events with a timeout
/// Returns true if an event was handled, false if timeout occurred
pub fn poll_event(timeout: Duration) -> Result<bool> {
    // RUST LEARNING NOTE: event::poll returns io::Result<bool>
    // The ? operator converts it to our Result type using the From trait we defined
    Ok(event::poll(timeout)?)
}

/// Reads the next event
pub fn read_event() -> Result<Event> {
    // RUST LEARNING NOTE: Another example of ? operator for error propagation
    Ok(event::read()?)
}
