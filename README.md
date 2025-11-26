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

## 🤝 Contributing

Contributions are welcome! Check the [GitHub issues](../../issues) for planned features and improvements.

### Development Guidelines

- Follow the patterns in [.prompts/rust-best-practices.md](./.prompts/rust-best-practices.md)
- TUI changes? Check [.prompts/tui-architecture.md](./.prompts/tui-architecture.md)
- Security-sensitive code? Read [.prompts/security-practices.md](./.prompts/security-practices.md)

## 📄 License

Licensed under the Apache License, Version 2.0 ([LICENSE](LICENSE) or http://www.apache.org/licenses/LICENSE-2.0)

Copyright © 2025
