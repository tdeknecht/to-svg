// Application state and logic
use crate::converter::{ConversionConfig, Converter};
use crate::tui::widgets::TextInput;
use crate::utils::error::Result;
use crate::utils::validation;
use std::path::Path;

// RUST LEARNING NOTE: enums in Rust are powerful - they can hold data!
// This is different from enums in languages like C or Java
#[derive(Debug, Clone, PartialEq)]
pub enum AppState {
    FileSelection,
    ConfigurationForm,
    Converting,
    Complete { output_path: String },
    Error { message: String },
}

// RUST LEARNING NOTE: enum to track which input field is focused
// Using an enum makes focus management type-safe and exhaustive
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FocusedField {
    InputPath,
    OutputPath,
}

// RUST LEARNING NOTE: structs are like classes but without methods by default
// We add methods using an "impl" block below
pub struct App {
    // Application state
    pub state: AppState,

    // Input/output paths (kept for easy access)
    pub input_path: String,
    pub output_path: String,

    // Text input widgets for file paths
    pub input_path_widget: TextInput,
    pub output_path_widget: TextInput,

    // Which field is currently focused
    pub focused_field: FocusedField,

    // Whether the app should quit
    pub should_quit: bool,

    // Progress (0.0 to 1.0)
    pub progress: f32,

    // Spinner frame counter for animated UI
    // RUST LEARNING NOTE: usize is an unsigned integer (size depends on platform)
    pub spinner_frame: usize,

    // Track if conversion has been initiated (to ensure spinner shows)
    pub conversion_started: bool,

    // Validation messages for user feedback
    // RUST LEARNING NOTE: Option<String> means "maybe a String, maybe nothing"
    // None = no error, Some(msg) = error message to display
    pub input_path_validation: Option<String>,
    pub output_path_validation: Option<String>,

    // Conversion configuration and converter
    // RUST LEARNING NOTE: We store the config and recreate converter as needed
    pub conversion_config: ConversionConfig,
}

// RUST LEARNING NOTE: impl blocks define methods on a struct
// &self means "borrow self" - we can read it but not modify it
// &mut self means "borrow self mutably" - we can modify it
impl App {
    /// Create a new App instance
    ///
    /// RUST LEARNING NOTE: Self (capital S) refers to the type we're implementing (App)
    /// This is the constructor pattern in Rust
    pub fn new() -> Self {
        // Create text input widgets with labels and placeholders
        let mut input_widget = TextInput::new(
            "Input Image File".to_string(),
            "Enter path to image file...".to_string(),
        );
        let output_widget = TextInput::new(
            "Output SVG File".to_string(),
            "Enter path for SVG output...".to_string(),
        );

        // Focus the input field by default
        input_widget.set_focused(true);

        App {
            state: AppState::FileSelection,
            input_path: String::new(),
            output_path: String::new(),
            input_path_widget: input_widget,
            output_path_widget: output_widget,
            focused_field: FocusedField::InputPath,
            should_quit: false,
            progress: 0.0,
            spinner_frame: 0,
            conversion_started: false,
            input_path_validation: None,
            output_path_validation: None,
            conversion_config: ConversionConfig::default(),
        }
    }

    /// Check if app should quit
    pub fn should_quit(&self) -> bool {
        self.should_quit
    }

    /// Request the app to quit
    pub fn quit(&mut self) {
        self.should_quit = true;
    }

    /// Move to the next state
    pub fn next_state(&mut self) -> Result<()> {
        // RUST LEARNING NOTE: match is like switch but much more powerful
        // It forces you to handle all cases (exhaustive matching)
        self.state = match &self.state {
            AppState::FileSelection => AppState::ConfigurationForm,
            AppState::ConfigurationForm => {
                // Reset conversion flag when entering Converting state
                self.conversion_started = false;
                AppState::Converting
            }
            AppState::Converting => AppState::Complete {
                output_path: self.output_path.clone(),
            },
            AppState::Complete { .. } => {
                // Reset for next conversion
                self.conversion_started = false;
                AppState::FileSelection
            }
            AppState::Error { .. } => {
                // Reset for retry
                self.conversion_started = false;
                AppState::FileSelection
            }
        };
        Ok(())
    }

    /// Move to the previous state
    pub fn previous_state(&mut self) -> Result<()> {
        self.state = match &self.state {
            AppState::ConfigurationForm => AppState::FileSelection,
            AppState::Converting => AppState::ConfigurationForm,
            _ => return Ok(()), // Stay in current state
        };
        Ok(())
    }

    /// Set error state with message
    pub fn set_error(&mut self, message: String) {
        self.state = AppState::Error { message };
    }

    /// Switch focus to the next input field
    ///
    /// RUST LEARNING NOTE: This demonstrates enum pattern matching with state mutation
    /// Following pattern from .prompts/tui-architecture.md Section 2
    pub fn focus_next(&mut self) {
        // Only handle focus switching in FileSelection state
        if self.state != AppState::FileSelection {
            return;
        }

        // Update focus field
        self.focused_field = match self.focused_field {
            FocusedField::InputPath => FocusedField::OutputPath,
            FocusedField::OutputPath => FocusedField::InputPath,
        };

        // Update widget focus states
        self.update_widget_focus();
    }

    /// Focus the previous input field
    pub fn focus_previous(&mut self) {
        // For two fields, previous is the same as next
        self.focus_next();
    }

    /// Update widget focus states based on current focused_field
    ///
    /// RUST LEARNING NOTE: Private helper method (no pub)
    /// Keeps focus state synchronized between app and widgets
    fn update_widget_focus(&mut self) {
        self.input_path_widget.set_focused(self.focused_field == FocusedField::InputPath);
        self.output_path_widget.set_focused(self.focused_field == FocusedField::OutputPath);
    }

    /// Sync the input paths from widgets to the app state
    ///
    /// RUST LEARNING NOTE: We keep paths in both app and widgets for easy access
    /// This method syncs them before state transitions
    pub fn sync_paths(&mut self) {
        self.input_path = self.input_path_widget.content().to_string();
        self.output_path = self.output_path_widget.content().to_string();
    }

    /// Validate file paths and update validation messages
    ///
    /// RUST LEARNING NOTE: This method validates both paths and stores error messages
    /// Returns true if both paths are valid, false otherwise
    pub fn validate_paths(&mut self) -> bool {
        let mut all_valid = true;

        // Validate input path (only if not empty)
        if !self.input_path.is_empty() {
            match validation::validate_input_file(&self.input_path) {
                Ok(_) => {
                    self.input_path_validation = None;
                }
                Err(e) => {
                    self.input_path_validation = Some(format!("{}", e));
                    all_valid = false;
                }
            }
        } else {
            self.input_path_validation = Some("Input path is required".to_string());
            all_valid = false;
        }

        // Validate output path (only if not empty)
        if !self.output_path.is_empty() {
            // RUST LEARNING NOTE: For now, we allow overwriting existing files
            match validation::validate_output_path(&self.output_path, true) {
                Ok(_) => {
                    self.output_path_validation = None;
                }
                Err(e) => {
                    self.output_path_validation = Some(format!("{}", e));
                    all_valid = false;
                }
            }
        } else {
            self.output_path_validation = Some("Output path is required".to_string());
            all_valid = false;
        }

        all_valid
    }

    /// Clear all validation messages
    pub fn clear_validation(&mut self) {
        self.input_path_validation = None;
        self.output_path_validation = None;
    }

    /// Update spinner animation frame
    ///
    /// RUST LEARNING NOTE: This increments the spinner frame counter
    /// Call this periodically to animate the spinner
    pub fn tick_spinner(&mut self) {
        self.spinner_frame = self.spinner_frame.wrapping_add(1);
    }

    /// Set the conversion preset
    ///
    /// RUST LEARNING NOTE: This updates the conversion config with a preset
    pub fn set_preset(&mut self, preset: crate::converter::config::Preset) {
        use crate::converter::config::ConversionConfig;

        // Apply the preset configuration
        self.conversion_config = match preset {
            crate::converter::config::Preset::Logo => ConversionConfig::logo_preset(),
            crate::converter::config::Preset::Icon => ConversionConfig::icon_preset(),
            crate::converter::config::Preset::Photo => ConversionConfig::photo_preset(),
            crate::converter::config::Preset::Custom => self.conversion_config.clone(),
        };
    }

    /// Perform the PNG to SVG conversion
    ///
    /// RUST LEARNING NOTE: This method performs the actual conversion
    /// It updates the app state based on success or failure
    pub fn perform_conversion(&mut self) -> Result<()> {
        // Create converter with current config
        let converter = Converter::new(self.conversion_config.clone());

        // Convert paths to Path references
        let input = Path::new(&self.input_path);
        let output = Path::new(&self.output_path);

        // Perform conversion
        match converter.convert(input, output) {
            Ok(_message) => {
                // Success - transition to Complete state
                self.state = AppState::Complete {
                    output_path: self.output_path.clone(),
                };
                self.progress = 1.0;
                Ok(())
            }
            Err(e) => {
                // Failure - transition to Error state
                self.state = AppState::Error {
                    message: format!("{}", e),
                };
                Err(e)
            }
        }
    }
}

// RUST LEARNING NOTE: The Default trait provides a default() method
// This is commonly used in Rust for types that have a sensible default value
impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}
