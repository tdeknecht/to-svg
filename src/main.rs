// Main entry point for the to-svg TUI application

// RUST LEARNING NOTE: These are imports - similar to import/include in other languages
use crossterm::{
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
    ExecutableCommand,
};
use to_svg::{App, AppError};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io::stdout;
use std::time::Duration;

// Import our modules
use to_svg::tui::{handler, ui};

// RUST LEARNING NOTE: main returns Result - if it returns Err, the program exits with error
// The ? operator automatically converts errors to our AppError type
fn main() -> Result<(), AppError> {
    // Set up terminal for TUI
    setup_terminal()?;

    // Run the application
    let result = run();

    // Always restore terminal, even if there was an error
    restore_terminal()?;

    // RUST LEARNING NOTE: Match the result and handle any errors
    // This allows us to print a nice error message before exiting
    match result {
        Ok(_) => Ok(()),
        Err(e) => {
            eprintln!("Error: {}", e);
            Err(e)
        }
    }
}

/// Sets up the terminal for TUI mode
fn setup_terminal() -> Result<(), AppError> {
    // RUST LEARNING NOTE: enable_raw_mode gives us control over terminal input
    // Without this, input is line-buffered (waits for Enter key)
    enable_raw_mode().map_err(|e| AppError::TerminalError(e.to_string()))?;

    // Enter alternate screen (separate from normal terminal output)
    stdout()
        .execute(EnterAlternateScreen)
        .map_err(|e| AppError::TerminalError(e.to_string()))?;

    Ok(())
}

/// Restores the terminal to normal mode
fn restore_terminal() -> Result<(), AppError> {
    disable_raw_mode().map_err(|e| AppError::TerminalError(e.to_string()))?;

    stdout()
        .execute(LeaveAlternateScreen)
        .map_err(|e| AppError::TerminalError(e.to_string()))?;

    Ok(())
}

/// Main application loop
fn run() -> Result<(), AppError> {
    // Create terminal backend
    // RUST LEARNING NOTE: stdout() returns the standard output stream
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))
        .map_err(|e| AppError::TerminalError(e.to_string()))?;

    // Create app state
    // RUST LEARNING NOTE: App::new() returns a fully initialized app with widgets
    let mut app = App::new();

    // Main event loop
    // RUST LEARNING NOTE: loop is an infinite loop - use break to exit
    loop {
        // Render UI
        // RUST LEARNING NOTE: |frame| { ... } is a closure (anonymous function)
        terminal
            .draw(|frame| ui::render(frame, &app))
            .map_err(|e| AppError::RenderError(e.to_string()))?;

        // Update spinner animation
        app.tick_spinner();

        // Check if we should quit
        if app.should_quit() {
            break;
        }

        // Poll for events with 100ms timeout for smoother spinner animation
        if handler::poll_event(Duration::from_millis(100))? {
            // Read the event
            let event = handler::read_event()?;

            // Handle keyboard events
            if let crossterm::event::Event::Key(key) = event {
                handler::handle_key_event(&mut app, key)?;
            }
        }

        // Check if we're in Converting state and haven't started yet
        // RUST LEARNING NOTE: This ensures the spinner renders before conversion starts
        if let to_svg::tui::app::AppState::Converting = &app.state {
            if !app.conversion_started {
                // Mark as started so we don't convert again
                app.conversion_started = true;
            } else {
                // Now perform the actual conversion
                let _ = app.perform_conversion();
            }
        }
    }

    Ok(())
}
