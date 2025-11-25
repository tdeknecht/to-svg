// Text input widget for file path entry
// Follows patterns from .prompts/tui-architecture.md Section 6 - Widget Development

use crate::utils::completion;
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

// RUST LEARNING NOTE: This widget maintains its own state
// We use a struct to encapsulate both data (content, cursor) and behavior (methods)
#[derive(Debug, Clone)]
pub struct TextInput {
    /// The text content
    content: String,

    /// Cursor position (index in the string)
    cursor: usize,

    /// Whether this input is currently focused
    focused: bool,

    /// Label to display
    label: String,

    /// Placeholder text when empty
    placeholder: String,

    /// Auto-completion suggestions
    /// RUST LEARNING NOTE: Vec<String> is a growable array of strings
    suggestions: Vec<String>,

    /// Currently selected suggestion index
    /// RUST LEARNING NOTE: Option<usize> means "maybe an index, maybe nothing"
    selected_suggestion: Option<usize>,
}

impl TextInput {
    /// Create a new text input widget
    ///
    /// RUST LEARNING NOTE: This is the constructor pattern in Rust
    /// We return Self (which is TextInput) rather than the type name
    pub fn new(label: String, placeholder: String) -> Self {
        Self {
            content: String::new(),
            cursor: 0,
            focused: false,
            label,
            placeholder,
            suggestions: Vec::new(),
            selected_suggestion: None,
        }
    }

    /// Set the content programmatically
    pub fn set_content(&mut self, content: String) {
        // RUST LEARNING NOTE: We need to update cursor position when content changes
        // Otherwise cursor might be out of bounds
        self.content = content;
        self.cursor = self.content.len();
    }

    /// Get the current content
    ///
    /// RUST LEARNING NOTE: We return &str instead of String to avoid cloning
    /// The caller can read the content without taking ownership
    pub fn content(&self) -> &str {
        &self.content
    }

    /// Set focus state
    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// Check if this input is focused
    pub fn is_focused(&self) -> bool {
        self.focused
    }

    /// Refresh auto-completion suggestions based on current content
    ///
    /// RUST LEARNING NOTE: This method updates the suggestions list
    /// Called automatically when text changes
    fn refresh_suggestions(&mut self) {
        if self.focused && !self.content.is_empty() {
            self.suggestions = completion::get_path_completions(&self.content);
            // Limit to first 10 suggestions for UI manageability
            self.suggestions.truncate(10);

            // Reset selection when suggestions change
            self.selected_suggestion = if !self.suggestions.is_empty() {
                Some(0) // Auto-select first suggestion
            } else {
                None
            };
        } else {
            self.suggestions.clear();
            self.selected_suggestion = None;
        }
    }

    /// Get the current suggestions (for external rendering)
    pub fn suggestions(&self) -> &[String] {
        &self.suggestions
    }

    /// Get the selected suggestion index
    pub fn selected_suggestion(&self) -> Option<usize> {
        self.selected_suggestion
    }

    /// Move selection to next suggestion
    fn select_next_suggestion(&mut self) {
        if self.suggestions.is_empty() {
            return;
        }

        self.selected_suggestion = Some(match self.selected_suggestion {
            Some(idx) if idx + 1 < self.suggestions.len() => idx + 1,
            Some(_) => 0, // Wrap to beginning
            None => 0,
        });
    }

    /// Move selection to previous suggestion
    fn select_previous_suggestion(&mut self) {
        if self.suggestions.is_empty() {
            return;
        }

        self.selected_suggestion = Some(match self.selected_suggestion {
            Some(0) => self.suggestions.len() - 1, // Wrap to end
            Some(idx) => idx - 1,
            None => 0,
        });
    }

    /// Apply the currently selected suggestion
    ///
    /// RUST LEARNING NOTE: Returns true if a suggestion was applied
    fn apply_selected_suggestion(&mut self) -> bool {
        if let Some(idx) = self.selected_suggestion {
            if let Some(suggestion) = self.suggestions.get(idx) {
                self.content = completion::expand_tilde(suggestion);
                self.cursor = self.content.len();
                self.suggestions.clear();
                self.selected_suggestion = None;
                return true;
            }
        }
        false
    }

    /// Handle keyboard input
    ///
    /// RUST LEARNING NOTE: Returns bool indicating if the key was handled
    /// This allows the caller to know whether to process the key further
    pub fn handle_key(&mut self, key: KeyEvent) -> bool {
        // Only handle input if focused
        if !self.focused {
            return false;
        }

        // RUST LEARNING NOTE: match is exhaustive - we handle all KeyCode variants we care about
        // _ at the end catches all other cases
        match key.code {
            KeyCode::Char(c) => {
                // Insert character at cursor position
                self.content.insert(self.cursor, c);
                self.cursor += 1;
                // Refresh suggestions after text change
                self.refresh_suggestions();
                true
            }
            KeyCode::Backspace => {
                if self.cursor > 0 {
                    self.cursor -= 1;
                    self.content.remove(self.cursor);
                    // Refresh suggestions after text change
                    self.refresh_suggestions();
                }
                true
            }
            KeyCode::Delete => {
                if self.cursor < self.content.len() {
                    self.content.remove(self.cursor);
                    // Refresh suggestions after text change
                    self.refresh_suggestions();
                }
                true
            }
            KeyCode::Left => {
                if self.cursor > 0 {
                    self.cursor -= 1;
                }
                true
            }
            KeyCode::Right => {
                if self.cursor < self.content.len() {
                    self.cursor += 1;
                }
                true
            }
            KeyCode::Home => {
                self.cursor = 0;
                true
            }
            KeyCode::End => {
                self.cursor = self.content.len();
                true
            }
            KeyCode::Up => {
                // Navigate suggestions up
                if !self.suggestions.is_empty() {
                    self.select_previous_suggestion();
                    true
                } else {
                    false
                }
            }
            KeyCode::Down => {
                // Navigate suggestions down (or trigger suggestions if empty)
                if self.suggestions.is_empty() && !self.content.is_empty() {
                    self.refresh_suggestions();
                }
                if !self.suggestions.is_empty() {
                    self.select_next_suggestion();
                    true
                } else {
                    false
                }
            }
            KeyCode::Tab => {
                // Apply selected suggestion with Tab key
                // RUST LEARNING NOTE: If no suggestions, let parent handle Tab (for field navigation)
                if !self.suggestions.is_empty() {
                    self.apply_selected_suggestion();
                    true
                } else {
                    false // Let parent handle Tab for field switching
                }
            }
            // Enter is handled by parent (for form submission)
            KeyCode::Enter => false,
            _ => false,
        }
    }

    /// Render the text input widget
    ///
    /// RUST LEARNING NOTE: &self means we borrow self immutably
    /// The render function doesn't modify the widget state
    pub fn render(&self, frame: &mut Frame, area: Rect) {
        // Determine the display text
        let display_text = if self.content.is_empty() {
            // Show placeholder when empty
            Span::styled(
                &self.placeholder,
                Style::default().fg(Color::DarkGray).add_modifier(Modifier::ITALIC),
            )
        } else {
            // Show content
            Span::raw(&self.content)
        };

        // Create the visual cursor indicator
        // RUST LEARNING NOTE: We build up a Vec of Spans to show cursor position
        let text_with_cursor = if self.focused && !self.content.is_empty() {
            // Split content at cursor to insert cursor indicator
            let before = &self.content[..self.cursor];
            let after = &self.content[self.cursor..];

            // RUST LEARNING NOTE: Handle cursor display carefully
            // If at end, show space cursor. Otherwise show character under cursor.
            if after.is_empty() {
                // Cursor at end - just show space cursor after content
                Line::from(vec![
                    Span::raw(before),
                    Span::styled(
                        " ",
                        Style::default()
                            .bg(Color::White)
                            .fg(Color::Black)
                            .add_modifier(Modifier::BOLD),
                    ),
                ])
            } else {
                // Cursor in middle - highlight character under cursor
                // RUST LEARNING NOTE: chars().next() safely gets first character
                let cursor_char = after.chars().next().unwrap();
                let cursor_char_len = cursor_char.len_utf8();

                Line::from(vec![
                    Span::raw(before),
                    Span::styled(
                        &after[..cursor_char_len],
                        Style::default()
                            .bg(Color::White)
                            .fg(Color::Black)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::raw(&after[cursor_char_len..]),
                ])
            }
        } else if self.focused && self.content.is_empty() {
            // Show cursor at beginning when empty
            Line::from(vec![
                Span::styled(
                    " ",
                    Style::default()
                        .bg(Color::White)
                        .fg(Color::Black),
                ),
                display_text,
            ])
        } else {
            // Not focused - just show content
            Line::from(display_text)
        };

        // Determine border style based on focus
        let border_style = if self.focused {
            Style::default().fg(Color::Cyan)
        } else {
            Style::default().fg(Color::Gray)
        };

        // Create the paragraph widget
        let paragraph = Paragraph::new(text_with_cursor)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(border_style)
                    .title(self.label.clone()),
            );

        // Render to the frame
        frame.render_widget(paragraph, area);
    }
}

// RUST LEARNING NOTE: We implement Default trait for convenience
// This provides a default() method that creates a basic TextInput
impl Default for TextInput {
    fn default() -> Self {
        Self::new("Input".to_string(), "Enter text...".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::KeyModifiers;

    // Helper to create a key event
    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::empty())
    }

    #[test]
    fn test_text_input_creation() {
        let input = TextInput::new("Test".to_string(), "Placeholder".to_string());
        assert_eq!(input.content(), "");
        assert_eq!(input.cursor, 0);
        assert!(!input.is_focused());
    }

    #[test]
    fn test_insert_characters() {
        let mut input = TextInput::default();
        input.set_focused(true);

        input.handle_key(key(KeyCode::Char('h')));
        input.handle_key(key(KeyCode::Char('i')));

        assert_eq!(input.content(), "hi");
        assert_eq!(input.cursor, 2);
    }

    #[test]
    fn test_backspace() {
        let mut input = TextInput::default();
        input.set_focused(true);
        input.set_content("hello".to_string());

        input.handle_key(key(KeyCode::Backspace));

        assert_eq!(input.content(), "hell");
        assert_eq!(input.cursor, 4);
    }

    #[test]
    fn test_cursor_movement() {
        let mut input = TextInput::default();
        input.set_focused(true);
        input.set_content("hello".to_string());

        // Move to beginning
        input.handle_key(key(KeyCode::Home));
        assert_eq!(input.cursor, 0);

        // Move right
        input.handle_key(key(KeyCode::Right));
        assert_eq!(input.cursor, 1);

        // Move to end
        input.handle_key(key(KeyCode::End));
        assert_eq!(input.cursor, 5);
    }

    #[test]
    fn test_ignores_input_when_not_focused() {
        let mut input = TextInput::default();
        input.set_focused(false);

        let handled = input.handle_key(key(KeyCode::Char('x')));

        assert!(!handled);
        assert_eq!(input.content(), "");
    }
}
