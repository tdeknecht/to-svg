// UI rendering logic
use crate::tui::app::{App, AppState};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

// RUST LEARNING NOTE: Frame is a type from ratatui
// The '_ lifetime means "we don't care about the lifetime here"
/// Renders the entire UI based on current app state
pub fn render(frame: &mut Frame, app: &App) {
    // Create a layout with title and content area
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),  // Title
            Constraint::Min(0),     // Content
            Constraint::Length(3),  // Footer
        ])
        .split(frame.area());

    // Render title
    render_title(frame, chunks[0]);

    // Render content based on state
    match &app.state {
        AppState::FileSelection => render_file_selection(frame, chunks[1], app),
        AppState::ConfigurationForm => render_config_form(frame, chunks[1], app),
        AppState::Converting => render_converting(frame, chunks[1], app),
        AppState::Complete { output_path } => render_complete(frame, chunks[1], output_path),
        AppState::Error { message } => render_error(frame, chunks[1], message),
    }

    // Render footer with instructions
    render_footer(frame, chunks[2], &app.state);
}

fn render_title(frame: &mut Frame, area: Rect) {
    let title = Paragraph::new("to-svg")
        .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL));
    frame.render_widget(title, area);
}

fn render_file_selection(frame: &mut Frame, area: Rect, app: &App) {
    use crate::tui::app::FocusedField;

    // RUST LEARNING NOTE: Layout divides the screen into regions
    // Following pattern from .prompts/tui-architecture.md Section 3

    // Calculate suggestion heights dynamically
    let input_suggestions_height = if app.focused_field == FocusedField::InputPath
        && !app.input_path_widget.suggestions().is_empty() {
        app.input_path_widget.suggestions().len().min(5) as u16 + 2 // +2 for borders
    } else {
        0
    };

    let output_suggestions_height = if app.focused_field == FocusedField::OutputPath
        && !app.output_path_widget.suggestions().is_empty() {
        app.output_path_widget.suggestions().len().min(5) as u16 + 2
    } else {
        0
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),  // Instructions
            Constraint::Length(3),  // Input path widget
            Constraint::Length(input_suggestions_height),  // Input suggestions
            Constraint::Length(2),  // Input validation message
            Constraint::Length(3),  // Output path widget
            Constraint::Length(output_suggestions_height), // Output suggestions
            Constraint::Length(2),  // Output validation message
            Constraint::Min(1),     // Spacer
            Constraint::Length(3),  // Help text
        ])
        .split(area);

    // Instructions
    let instructions = Paragraph::new("Enter file paths below. Type to see auto-complete suggestions.")
        .block(Block::default().borders(Borders::ALL).title("Step 1: Select Files"))
        .alignment(Alignment::Center);
    frame.render_widget(instructions, chunks[0]);

    // Render input path widget
    app.input_path_widget.render(frame, chunks[1]);

    // Render input suggestions dropdown
    if app.focused_field == FocusedField::InputPath && input_suggestions_height > 0 {
        render_suggestions(frame, chunks[2], &app.input_path_widget);
    }

    // Render input validation message if present
    // RUST LEARNING NOTE: if let Some(msg) = &option checks if Option has a value
    if let Some(msg) = &app.input_path_validation {
        let error_msg = Paragraph::new(format!("⚠ {}", msg))
            .style(Style::default().fg(Color::Red))
            .alignment(Alignment::Left);
        frame.render_widget(error_msg, chunks[3]);
    }

    // Render output path widget
    app.output_path_widget.render(frame, chunks[4]);

    // Render output suggestions dropdown
    if app.focused_field == FocusedField::OutputPath && output_suggestions_height > 0 {
        render_suggestions(frame, chunks[5], &app.output_path_widget);
    }

    // Render output validation message if present
    if let Some(msg) = &app.output_path_validation {
        let error_msg = Paragraph::new(format!("⚠ {}", msg))
            .style(Style::default().fg(Color::Red))
            .alignment(Alignment::Left);
        frame.render_widget(error_msg, chunks[6]);
    }

    // Help text
    let help_text = vec![
        Line::from(vec![
            Span::styled("↑↓", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw(" - Navigate suggestions  "),
            Span::styled("Tab", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw(" - Complete/Switch  "),
            Span::styled("Enter", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw(" - Continue"),
        ]),
    ];
    let help = Paragraph::new(help_text)
        .block(Block::default().borders(Borders::ALL))
        .alignment(Alignment::Center);
    frame.render_widget(help, chunks[8]);
}

/// Helper function to render auto-completion suggestions
///
/// RUST LEARNING NOTE: This function is scoped to this module (not pub)
fn render_suggestions(frame: &mut Frame, area: Rect, widget: &crate::tui::widgets::TextInput) {
    let suggestions = widget.suggestions();
    let selected = widget.selected_suggestion();

    if suggestions.is_empty() {
        return;
    }

    // Limit to first 5 suggestions for display
    let display_count = suggestions.len().min(5);
    let suggestions_to_show = &suggestions[..display_count];

    // Build suggestion lines with highlighting for selected item
    let suggestion_lines: Vec<Line> = suggestions_to_show
        .iter()
        .enumerate()
        .map(|(idx, suggestion)| {
            let is_selected = selected == Some(idx);
            let style = if is_selected {
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::Cyan)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::Gray)
            };

            let prefix = if is_selected { "▶ " } else { "  " };
            Line::from(Span::styled(format!("{}{}", prefix, suggestion), style))
        })
        .collect();

    let suggestions_widget = Paragraph::new(suggestion_lines)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Cyan))
                .title("Suggestions"),
        )
        .alignment(Alignment::Left);

    frame.render_widget(suggestions_widget, area);
}

fn render_config_form(frame: &mut Frame, area: Rect, app: &App) {
    use crate::converter::config::Preset;

    // Build preset selection UI
    let mut text = vec![
        Line::from(""),
        Line::from(Span::styled(
            "Select Conversion Preset:",
            Style::default().fg(Color::White).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
    ];

    // Define presets with their details
    let presets = [
        (Preset::Logo, "1", "Logo", "Recommended for logos and brand marks"),
        (Preset::Icon, "2", "Icon", "Optimized for icons and simple graphics"),
        (Preset::Photo, "3", "Photo", "Best for complex images with gradients"),
    ];

    // Render each preset option
    for (preset, key, name, description) in presets {
        let is_selected = app.conversion_config.preset == preset;

        // Build the line with selection indicator
        let line = if is_selected {
            Line::from(vec![
                Span::styled(
                    "  ▶ ",
                    Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!("[{}] ", key),
                    Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!("{} ", name),
                    Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!("- {}", description),
                    Style::default().fg(Color::Gray),
                ),
            ])
        } else {
            Line::from(vec![
                Span::raw("    "),
                Span::styled(
                    format!("[{}] ", key),
                    Style::default().fg(Color::DarkGray),
                ),
                Span::styled(
                    format!("{} ", name),
                    Style::default().fg(Color::White),
                ),
                Span::styled(
                    format!("- {}", description),
                    Style::default().fg(Color::DarkGray),
                ),
            ])
        };

        text.push(line);
    }

    // Add instructions
    text.push(Line::from(""));
    text.push(Line::from(""));
    text.push(Line::from(vec![
        Span::styled("Press ", Style::default().fg(Color::Gray)),
        Span::styled("1/2/3", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        Span::styled(" to select a preset", Style::default().fg(Color::Gray)),
    ]));

    let paragraph = Paragraph::new(text)
        .block(Block::default().borders(Borders::ALL).title("Step 2: Configuration"))
        .alignment(Alignment::Left);
    frame.render_widget(paragraph, area);
}

fn render_converting(frame: &mut Frame, area: Rect, app: &App) {
    // RUST LEARNING NOTE: Define spinner frames as array of strings
    // These are Unicode characters that create a spinning animation
    const SPINNER_FRAMES: &[&str] = &["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];

    // Get current spinner frame
    let spinner = SPINNER_FRAMES[app.spinner_frame % SPINNER_FRAMES.len()];

    // Extract file names from paths for cleaner display
    use std::path::Path;
    let input_name = Path::new(&app.input_path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(&app.input_path);

    let output_name = Path::new(&app.output_path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(&app.output_path);

    // Build the display content
    let text = vec![
        Line::from(""),
        Line::from(vec![
            Span::styled(
                format!("{} ", spinner),
                Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "Converting image to SVG...",
                Style::default().fg(Color::White).add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("  Input:  ", Style::default().fg(Color::Gray)),
            Span::styled(input_name, Style::default().fg(Color::Yellow)),
        ]),
        Line::from(vec![
            Span::styled("  Output: ", Style::default().fg(Color::Gray)),
            Span::styled(output_name, Style::default().fg(Color::Green)),
        ]),
        Line::from(""),
        Line::from(Span::styled(
            "  Vectorizing image, please wait...",
            Style::default().fg(Color::DarkGray).add_modifier(Modifier::ITALIC),
        )),
    ];

    let paragraph = Paragraph::new(text)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Cyan))
                .title("Converting"),
        )
        .alignment(Alignment::Left);

    frame.render_widget(paragraph, area);
}

fn render_complete(frame: &mut Frame, area: Rect, output_path: &str) {
    let text = vec![
        Line::from(Span::styled(
            "✓ Conversion Complete!",
            Style::default().fg(Color::Green).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(vec![
            Span::raw("Output: "),
            Span::styled(output_path, Style::default().fg(Color::Yellow)),
        ]),
        Line::from(""),
        Line::from("Press 'n' to convert another file"),
    ];

    let paragraph = Paragraph::new(text)
        .block(Block::default().borders(Borders::ALL).title("Success"))
        .alignment(Alignment::Left);
    frame.render_widget(paragraph, area);
}

fn render_error(frame: &mut Frame, area: Rect, message: &str) {
    let text = vec![
        Line::from(Span::styled(
            "✗ Error",
            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(message),
        Line::from(""),
        Line::from("Press any key to continue"),
    ];

    let paragraph = Paragraph::new(text)
        .block(Block::default().borders(Borders::ALL).title("Error"))
        .alignment(Alignment::Left);
    frame.render_widget(paragraph, area);
}

fn render_footer(frame: &mut Frame, area: Rect, state: &AppState) {
    let instructions = match state {
        AppState::FileSelection => "Enter: Continue | Ctrl+C: Quit",
        AppState::ConfigurationForm => "N: Continue | B: Back | Ctrl+C: Quit",
        AppState::Converting => "Please wait... | Ctrl+C: Quit",
        AppState::Complete { .. } => "N: New conversion | Ctrl+C: Quit",
        AppState::Error { .. } => "Press any key to continue | Ctrl+C: Quit",
    };

    let footer = Paragraph::new(instructions)
        .style(Style::default().fg(Color::Gray))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL));
    frame.render_widget(footer, area);
}
