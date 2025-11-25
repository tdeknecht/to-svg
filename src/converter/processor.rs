// PNG to SVG conversion processor
// Implements actual PNG to SVG conversion using VTracer

use crate::converter::config::{ColorMode, ConversionConfig, Hierarchical};
use crate::utils::error::{AppError, Result};
use std::path::Path;
use vtracer::{convert_image_to_svg, ColorMode as VtColorMode, Config, Hierarchical as VtHierarchical};

// RUST LEARNING NOTE: Structs can hold configuration and state
pub struct Converter {
    /// Configuration settings for the conversion
    config: ConversionConfig,
}

impl Converter {
    /// Create a new Converter with the given configuration
    ///
    /// RUST LEARNING NOTE: Self (capital S) refers to the type we're implementing
    pub fn new(config: ConversionConfig) -> Self {
        Converter { config }
    }

    /// Convert an image file (PNG, JPEG, WebP) to SVG
    ///
    /// RUST LEARNING NOTE: &Path is a reference to a path
    /// Result<String> means this returns either Ok(String) or Err(AppError)
    pub fn convert(&self, input_path: &Path, output_path: &Path) -> Result<String> {
        // Build VTracer config from our config
        // RUST LEARNING NOTE: We map our config types to VTracer's types
        let color_mode = match self.config.color_mode {
            ColorMode::Color => VtColorMode::Color,
            ColorMode::BlackAndWhite => VtColorMode::Binary,
        };

        let hierarchical = match self.config.hierarchical {
            Hierarchical::Stacked => VtHierarchical::Stacked,
            Hierarchical::Cutout => VtHierarchical::Cutout,
        };

        // Create VTracer Config
        // RUST LEARNING NOTE: Config::default() gives us default settings
        // We then override the fields we care about
        let mut vtracer_config = Config::default();
        vtracer_config.color_mode = color_mode;
        vtracer_config.hierarchical = hierarchical;
        vtracer_config.filter_speckle = self.config.filter_speckle;
        vtracer_config.color_precision = self.config.color_precision as i32;
        vtracer_config.corner_threshold = self.config.corner_threshold;

        // Perform the conversion
        // RUST LEARNING NOTE: VTracer handles loading, converting, and writing
        // It returns Result<(), String> where Err contains error message
        convert_image_to_svg(input_path, output_path, vtracer_config)
            .map_err(|e| AppError::ConversionError(format!("VTracer error: {}", e)))?;

        // RUST LEARNING NOTE: Return success message with output path
        Ok(format!("Successfully converted to {}", output_path.display()))
    }

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_converter_creation() {
        let config = ConversionConfig::default();
        let converter = Converter::new(config);
        // Just testing that we can create a converter
        assert_eq!(converter.config.color_precision, 6);
    }
}
