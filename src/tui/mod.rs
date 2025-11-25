// The TUI module handles all terminal user interface logic
// This includes the state machine, rendering, and event handling

pub mod app;
pub mod handler;
pub mod ui;
pub mod widgets;

// Re-export the main App type
pub use app::App;
