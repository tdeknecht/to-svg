<div align="center">

<img src="logo.svg" alt="to-svg logo" width="280"/>

# to-svg

> A friendly terminal app that turns your PNG images into crisp SVG vectors

Convert raster images to scalable vector graphics with an interactive TUI. Perfect for logos, icons, and graphics that need to scale without losing quality.

</div>

## ✨ Features

- **Interactive TUI** - Easy-to-use terminal interface with helpful prompts
- **Smart Auto-complete** - File path suggestions as you type
- **Real Vectorization** - Actual vector tracing powered by VTracer, not just embedding
- **Three Presets** - Optimized settings for logos, icons, and photos
- **Instant Feedback** - Live validation and error messages
- **Cross-platform** - Works on Windows, macOS, and Linux

## 🚀 Installation

### From Source

```bash
# Clone the repository
git clone <repo-url>
cd to-svg

# Build the release version
cargo build --release

# Run it
./target/release/to-svg
```

**Requirements:** Rust 1.70+ (install from [rustup.rs](https://rustup.rs))

### Pre-built Binaries

Coming soon in Phase 6! We'll provide ready-to-use binaries for all major platforms.

## 📖 Usage

Run the app:

```bash
cargo run
```

Or use the compiled binary:

```bash
./target/release/to-svg
```

### Step-by-Step

1. **Enter your PNG file path**
   - Start typing and use auto-complete suggestions
   - Press `↑` `↓` to navigate suggestions
   - Press `Tab` to accept a suggestion

2. **Enter your desired SVG output path**
   - Same auto-complete features
   - The app validates paths as you go

3. **Choose a preset**
   - Press `1` for Logo
   - Press `2` for Icon
   - Press `3` for Photo

4. **Watch the magic happen!**
   - An animated spinner shows progress
   - Your SVG is ready in seconds

### Keyboard Shortcuts

| Key | Action |
|-----|--------|
| `Tab` | Auto-complete path / Switch fields |
| `↑` `↓` | Navigate suggestions |
| `Enter` | Continue to next step |
| `1` `2` `3` | Select preset (on config screen) |
| `Ctrl+C` | Quit anytime |
| `Esc` | Quit anytime |
| `B` | Go back (where applicable) |

## 🎨 Presets Explained

### Logo Preset (1)
Perfect for clean logos and brand marks. Produces sharp, crisp edges that look great at any size. Use this for professional designs, wordmarks, and simple graphics.

### Icon Preset (2)
Tuned for UI icons and simple graphics. Balances detail preservation with reasonable file size. Great for app icons, UI elements, and straightforward illustrations.

### Photo Preset (3)
Handles complex images with gradients and subtle color transitions. Best for detailed artwork, illustrations, or photos where you want a stylized vector look.

## 🛠️ Development

### Prerequisites

- Rust 1.70 or newer
- Cargo (comes with Rust)

### Building for Development

```bash
# Build (debug mode, faster compile)
cargo build

# Run directly
cargo run

# Run tests
cargo test

# Check code with Clippy
cargo clippy

# Format code
cargo fmt
```

### Project Structure

```
to-svg/
├── src/
│   ├── main.rs              # Entry point & TUI lifecycle
│   ├── lib.rs               # Library exports
│   ├── tui/
│   │   ├── app.rs          # App state & logic
│   │   ├── ui.rs           # UI rendering
│   │   ├── handler.rs      # Event handling
│   │   └── widgets/        # Custom widgets (TextInput, etc.)
│   ├── converter/
│   │   ├── config.rs       # Conversion settings & presets
│   │   └── processor.rs    # PNG → SVG conversion
│   └── utils/
│       ├── error.rs        # Error types
│       ├── validation.rs   # Input validation
│       └── completion.rs   # Path auto-completion
├── .prompts/                # AI coding assistant guidelines
│   ├── rust-best-practices.md
│   ├── tui-architecture.md
│   ├── security-practices.md
│   └── testing-strategies.md
├── CLAUDE.md                # Project guidance
└── Cargo.toml              # Dependencies
```

### For AI Assistants

If you're working on this project with an AI coding assistant:
- Check out [CLAUDE.md](./CLAUDE.md) for project-specific guidance
- Browse [.prompts/](./.prompts/) for Rust, TUI, and security best practices

## 🗺️ TODO

Curious about what's next? Here's our roadmap organized by development phases:

### Phase 4: Polish & Advanced Features
*Priority: Medium*

#### Configuration Enhancements
- [ ] Custom preset creation and saving
- [ ] Advanced settings panel for power users:
  - [ ] Manual color precision adjustment
  - [ ] Filter speckle fine-tuning
  - [ ] Corner threshold customization
  - [ ] Path precision settings
- [ ] Save/load configuration profiles
- [ ] Configuration file support (.toml or .json)

#### UI/UX Improvements
- [ ] Better error recovery (retry button instead of restart)
- [ ] Conversion history tracking
- [ ] Batch conversion support (process multiple files at once)
- [ ] Drag-and-drop file selection (if terminal supports it)
- [ ] Progress bar with percentage for large files
- [ ] SVG preview in terminal (if feasible)
- [ ] Color theme selection (dark/light mode)
- [ ] Localization/i18n support

#### File Handling
- [x] Support for JPEG/JPG format
- [x] Support for WebP format
- [ ] Support for additional formats (GIF, BMP, TIFF - requires frame/page selection)
- [ ] Output format options (compressed SVG, optimized SVG)
- [ ] Automatic output filename generation
- [ ] Recent files menu for quick access
- [ ] Bookmark favorite directories

### Phase 5: Testing & Quality Assurance
*Priority: High*

#### Testing
- [ ] Unit tests for all modules:
  - [ ] Converter logic tests
  - [ ] Validation function tests
  - [ ] Path completion tests
  - [ ] Widget behavior tests
- [ ] Integration tests:
  - [ ] End-to-end conversion tests
  - [ ] Multiple preset tests
  - [ ] Error handling tests
- [ ] Property-based testing (fuzzing inputs)
- [ ] Test with various image sizes and types
- [ ] Test cross-platform behavior (Windows/Mac/Linux)
- [ ] Performance benchmarks
- [ ] Memory usage profiling

#### Quality Assurance
- [ ] Code review and cleanup
- [ ] Fix all Clippy warnings
- [ ] Consistent code formatting with rustfmt
- [ ] Documentation completeness check
- [ ] Security audit:
  - [ ] Path traversal vulnerability check
  - [ ] Input validation completeness
  - [ ] Resource exhaustion prevention
- [ ] Accessibility review
- [ ] Error message clarity review

#### Documentation
- [ ] API documentation (cargo doc)
- [ ] Architecture decision records
- [ ] Troubleshooting guide
- [ ] FAQ section
- [ ] Video tutorial or animated GIF demo

### Phase 6: Build & Distribution
*Priority: High (for public release)*

#### Build Optimization
- [ ] Release profile tuning
- [ ] Binary size optimization
- [ ] Startup time optimization
- [ ] Cross-compilation setup:
  - [ ] Linux (x86_64, ARM)
  - [ ] macOS (Intel, Apple Silicon)
  - [ ] Windows (x86_64)

#### Distribution
- [ ] GitHub Releases with pre-built binaries
- [ ] Installation scripts (install.sh / install.ps1)
- [ ] Package managers:
  - [ ] Cargo (cargo install to-svg)
  - [ ] Homebrew (macOS/Linux)
  - [ ] Scoop/Chocolatey (Windows)
  - [ ] AUR (Arch Linux)
  - [ ] Snap/Flatpak (Linux)
- [ ] Docker image (optional)
- [ ] WebAssembly build (future possibility)

#### Release Management
- [ ] Semantic versioning
- [ ] CHANGELOG.md
- [ ] Release notes template
- [ ] Automated CI/CD pipeline:
  - [ ] GitHub Actions workflow
  - [ ] Automated testing on pull requests
  - [ ] Automated builds for releases
  - [ ] Cross-platform testing
- [ ] Code signing (macOS/Windows)

#### Community
- [ ] GitHub repository setup
- [ ] Issue templates
- [ ] Pull request templates
- [ ] Contributing guidelines (CONTRIBUTING.md)
- [ ] Code of conduct (CODE_OF_CONDUCT.md)
- [ ] Discussion forum or Discord

### Bonus: Future Ideas
*Priority: Nice-to-have*

- [ ] CLI mode (non-interactive for scripting)
- [ ] Watch mode (auto-convert on file change)
- [ ] Comparison view (before/after preview)
- [ ] SVG optimization pass
- [ ] Custom color palette extraction
- [ ] Tracing quality metrics
- [ ] AI-powered preset selection
- [ ] Plugin system for custom presets
- [ ] Cloud storage integration
- [ ] Web-based version
- [ ] Mobile app version

## 🤝 Contributing

We welcome contributions! Whether it's bug reports, feature requests, or code contributions.

### Getting Started

1. Check out the [.prompts/](./.prompts/) directory for development guidelines
2. Read [CLAUDE.md](./CLAUDE.md) for project-specific context
3. Look at open issues or pick something from the TODO list above
4. Fork, code, test, and submit a PR!

### Development Guidelines

- Follow the patterns in [.prompts/rust-best-practices.md](./.prompts/rust-best-practices.md)
- TUI changes? Check [.prompts/tui-architecture.md](./.prompts/tui-architecture.md)
- Security-sensitive code? Read [.prompts/security-practices.md](./.prompts/security-practices.md)
- All code should have tests (see [.prompts/testing-strategies.md](./.prompts/testing-strategies.md))

## 📄 License

Licensed under the Apache License, Version 2.0 ([LICENSE](LICENSE) or http://www.apache.org/licenses/LICENSE-2.0)

Copyright © 2025

## 🙏 Acknowledgments

This project wouldn't be possible without these amazing open-source libraries:

- **[VTracer](https://github.com/visioncortex/vtracer)** - The powerful raster-to-vector conversion engine
- **[Ratatui](https://github.com/ratatui-org/ratatui)** - The excellent TUI framework
- **[Crossterm](https://github.com/crossterm-rs/crossterm)** - Cross-platform terminal manipulation

---

Made with ❤️ and Rust 🦀
