// Configuration for VTracer conversion
// This will be implemented in Phase 4

// RUST LEARNING NOTE: Enums can be used to represent a fixed set of options
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ColorMode {
    Color,
    BlackAndWhite,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Hierarchical {
    Stacked,
    Cutout,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Preset {
    Logo,
    Icon,
    Photo,
    Custom,
}

// RUST LEARNING NOTE: The #[derive(...)] attributes automatically implement common traits
// Debug: lets you print the struct with {:?}
// Clone: allows making copies of the struct
#[derive(Debug, Clone)]
pub struct ConversionConfig {
    // VTracer settings
    pub color_mode: ColorMode,
    pub color_precision: u8,         // 1-8 bits per channel
    pub filter_speckle: usize,       // Minimum patch size in pixels
    pub corner_threshold: i32,       // Angle in degrees
    pub hierarchical: Hierarchical,
    pub preset: Preset,
}

// RUST LEARNING NOTE: impl blocks can implement traits
// The Default trait provides a default() method for constructing values
impl Default for ConversionConfig {
    fn default() -> Self {
        // Default settings optimized for logos
        ConversionConfig {
            color_mode: ColorMode::Color,
            color_precision: 6,
            filter_speckle: 4,
            corner_threshold: 60,
            hierarchical: Hierarchical::Stacked,
            preset: Preset::Logo,
        }
    }
}

impl ConversionConfig {
    /// Creates a new config with logo preset
    pub fn logo_preset() -> Self {
        ConversionConfig {
            preset: Preset::Logo,
            color_precision: 6,
            filter_speckle: 4,
            ..Default::default()  // RUST LEARNING NOTE: .. spreads remaining fields from default
        }
    }

    /// Creates a new config with icon preset
    pub fn icon_preset() -> Self {
        ConversionConfig {
            preset: Preset::Icon,
            color_precision: 5,
            filter_speckle: 2,
            ..Default::default()
        }
    }

    /// Creates a new config with photo preset
    pub fn photo_preset() -> Self {
        ConversionConfig {
            preset: Preset::Photo,
            color_precision: 4,
            filter_speckle: 0,
            hierarchical: Hierarchical::Cutout,
            ..Default::default()
        }
    }
}
