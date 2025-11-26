# MANDATORY: Claude Code Context & Development Guidelines

⚠️ **CRITICAL INSTRUCTION FOR CLAUDE**:
Before ANY architectural, implementation, or design decision in this project:
1. **MUST** reference this file's decision framework below
2. **MUST** read appropriate `.prompts/` files for the task type
3. **MUST** assess if prompts provide COMPREHENSIVE guidance for the task
4. **MUST** document which guidance files influenced the decision in your response
5. **MUST** apply established patterns consistently (especially Rust idioms and TUI patterns)
6. **MUST** cite specific guidance sections when making architectural choices

🎯 **Non-Negotiable**: This guidance consultation is required for every development task - not optional.

⚠️ **FOR RUST BEGINNERS**: All code must include "RUST LEARNING NOTE" comments explaining Rust concepts in context, following the pattern established in existing files.

---

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository. **All detailed guidance is located in `./.prompts/` and must be referenced for architectural and development decisions.**

## Project Overview

A PNG to SVG conversion utility built in Rust with a TUI (Terminal User Interface). The tool uses true vectorization via the VTracer library to convert raster images (logos, icons, simple graphics) into scalable vector graphics.

**Target Users:** Designers and developers who need to convert simple raster images to vector format.

## How to Use This Framework

### 1. Always Consult Prompts First
Before making any architectural or implementation decisions, reference the appropriate files in `./.prompts/` for detailed guidance and best practices.

### 2. Prompt File Reference Map

**Rust Development:**
- `.prompts/rust-best-practices.md` - Idiomatic Rust patterns, ownership, error handling, common pitfalls
  - **Use for**: Any Rust code writing, error handling, type design, module organization

**TUI Architecture:**
- `.prompts/tui-architecture.md` - Ratatui patterns, state management, event handling, terminal lifecycle
  - **Use for**: UI design, state machines, event handlers, rendering, terminal operations

**Security:**
- `.prompts/security-practices.md` - File handling security, input validation, resource management
  - **Use for**: File I/O, path validation, user input handling, resource limits

**Testing:**
- `.prompts/testing-strategies.md` - Unit/integration testing, TUI testing, coverage, CI/CD
  - **Use for**: Writing tests, test organization, testing TUI components, setting up CI

**Version Control:**
- `.prompts/git-workflow.md` - Git best practices, commit conventions, branch naming, release workflow
  - **Use for**: Committing changes, creating branches, managing releases, Git operations

**CI/CD & Distribution:**
- `.prompts/cicd-practices.md` - GitHub Actions, cross-platform builds, binary releases, automation
  - **Use for**: Setting up CI/CD pipelines, creating releases, distributing binaries, automating workflows

## Decision Framework

### When to Reference Which Prompt

**Adding New Rust Code** →
1. `.prompts/rust-best-practices.md` - Check relevant sections (ownership, error handling, etc.)
2. Include "RUST LEARNING NOTE" comments for complex concepts

**Designing TUI Screens** →
1. `.prompts/tui-architecture.md` - State management, layout patterns
2. `.prompts/rust-best-practices.md` - Enum design for state machines

**Implementing File Operations** →
1. `.prompts/security-practices.md` - Input validation, safe file handling
2. `.prompts/rust-best-practices.md` - Error handling patterns

**Adding Event Handlers** →
1. `.prompts/tui-architecture.md` - Event handling patterns, key filtering
2. `.prompts/rust-best-practices.md` - Pattern matching best practices

**Writing Tests** →
1. `.prompts/testing-strategies.md` - Test organization, TUI testing challenges
2. `.prompts/rust-best-practices.md` - Testing patterns, mocking

**Performance Optimization** →
1. `.prompts/rust-best-practices.md` - String vs &str, avoiding allocations
2. `.prompts/tui-architecture.md` - Rendering optimization

**Fixing Borrow Checker Errors** →
1. `.prompts/rust-best-practices.md` - Section 7: Common Pitfalls for Beginners
2. Understand the specific pitfall and apply the solution pattern

**State Machine Design** →
1. `.prompts/tui-architecture.md` - Section 4: State Management
2. `.prompts/rust-best-practices.md` - Section 3: Type System (enums with data)

**Error Handling** →
1. `.prompts/rust-best-practices.md` - Section 2: Error Handling
2. `.prompts/security-practices.md` - Section 3: Error Messages (user-facing)

**Committing Code** →
1. `.prompts/git-workflow.md` - Commit message conventions, atomic commits
2. Follow conventional commits format (feat, fix, docs, etc.)

**Creating Branches** →
1. `.prompts/git-workflow.md` - Branch naming strategy
2. Use descriptive names: feat/feature-name, fix/bug-name

**Setting Up CI/CD** →
1. `.prompts/cicd-practices.md` - GitHub Actions workflows
2. `.prompts/testing-strategies.md` - CI testing strategy

**Releasing a Version** →
1. `.prompts/cicd-practices.md` - Release management, semantic versioning
2. `.prompts/git-workflow.md` - Tagging releases

**Cross-Platform Builds** →
1. `.prompts/cicd-practices.md` - Build configuration, target platforms
2. Test on all target platforms before release

## Core Working Principles

1. **Reference First**: Always check relevant prompt files before making decisions
2. **Beginner-Friendly**: Include learning notes for Rust concepts (this is a learning project)
3. **Document Decisions**: Reference which prompt files guided your approach
4. **Stay Consistent**: Follow patterns established in existing code and prompt files
5. **Security-Conscious**: Validate all user input, handle files safely

## Workflow Integration

1. **Identify the Problem Type** (Rust code, TUI design, security, testing, etc.)
2. **Reference Appropriate Prompt File(s)** from `./.prompts/`
3. **Read Existing Code** - Check how similar patterns are already implemented
4. **Apply Guidance** - Follow the documented patterns and best practices
5. **Add Learning Notes** - For complex Rust concepts, add "RUST LEARNING NOTE" comments
6. **Document Which Prompts Influenced the Decision** in your response
7. **Test Thoroughly** - Follow testing strategies from prompts

## Session Initialization Protocol

At the start of each development session, Claude must:
- [ ] Acknowledge this guidance framework is active and mandatory
- [ ] Confirm understanding of the decision mapping above
- [ ] Reference appropriate guidance files before making architectural decisions
- [ ] Include "RUST LEARNING NOTE" comments for Rust beginners
- [ ] Document guidance citations in all responses involving design choices

## Response Documentation Template

For any architectural or implementation decision, include:

```markdown
**Guidance References:**
- `.prompts/filename.md` (Section X) - Specific principle applied
- Decision rationale based on documented patterns

**Patterns Applied:**
- Pattern name and implementation approach from prompts
```

## Development Setup

### Prerequisites
- Rust toolchain (installed via rustup)
- Linux, macOS, or Windows with WSL

### Build Commands
```bash
# Navigate to project directory
cd to-svg

# Build in debug mode
cargo build

# Build optimized release binary
cargo build --release

# Run the application
cargo run

# Run tests
cargo test

# Run clippy (linter)
cargo clippy

# Format code
cargo fmt
```

### Dependencies
- **vtracer (0.6)**: Image vectorization with O(n) performance
- **ratatui (0.28)**: TUI framework for interactive terminal interface
- **crossterm (0.28)**: Cross-platform terminal manipulation
- **image (0.25)**: PNG loading and image handling
- **clap (4.5)**: CLI argument parsing
- **anyhow/thiserror**: Error handling utilities

## Best Practices Documentation

The `.prompts/` directory contains comprehensive best practices documentation:

- **[.prompts/README.md](.prompts/README.md)** - Overview and navigation guide for all prompts
- **[rust-best-practices.md](.prompts/rust-best-practices.md)** - Idiomatic Rust patterns, ownership, error handling, common pitfalls (530 lines)
- **[tui-architecture.md](.prompts/tui-architecture.md)** - TUI design patterns, state management, event handling (610 lines)
- **[security-practices.md](.prompts/security-practices.md)** - File handling security, input validation, resource management (520 lines)
- **[testing-strategies.md](.prompts/testing-strategies.md)** - Unit/integration testing, TUI testing approaches (710 lines)

**Total: 3,713 lines of comprehensive guidance**

### Using with AI Assistants

**Claude Code (this session):**
```
"Follow the state machine pattern in .prompts/tui-architecture.md"
"Use error handling from .prompts/rust-best-practices.md Section 2"
"Validate input according to .prompts/security-practices.md Section 1"
```

**Cursor:**
- Open .prompts files in adjacent tabs for context
- Reference specific sections when asking questions

**GitHub Copilot:**
- Keep relevant prompt files open for better suggestions

See [.prompts/README.md](.prompts/README.md) for detailed guidance on using these resources.

## Architecture

### Module Structure
```
src/
├── main.rs              # Entry point, TUI initialization
├── lib.rs               # Library root
├── converter/           # PNG to SVG conversion logic
│   ├── mod.rs
│   ├── config.rs        # VTracer configuration and presets
│   └── processor.rs     # Core conversion implementation
├── tui/                 # Terminal user interface
│   ├── mod.rs
│   ├── app.rs           # Application state machine
│   ├── ui.rs            # UI rendering logic
│   ├── handler.rs       # Event handling
│   └── widgets/         # Custom TUI widgets (future)
└── utils/
    ├── error.rs         # Error types
    └── validation.rs    # Input validation

```

### Application State Flow
```
FileSelection → ConfigurationForm → Converting → Complete
     ↑_______________|__________________|____________|
```

**States:**
- **FileSelection**: User selects input PNG and output SVG paths
- **ConfigurationForm**: Configure conversion settings (presets: Logo/Icon/Photo)
- **Converting**: Show progress during conversion
- **Complete**: Display success message and output info
- **Error**: Display error messages (can transition from any state)

### Key Design Patterns

**State Machine (app.rs)** - See `.prompts/tui-architecture.md` Section 4
- AppState enum represents UI states
- App struct holds application state and provides transition methods
- State transitions are explicit and type-safe

**Error Handling (utils/error.rs)** - See `.prompts/rust-best-practices.md` Section 2
- Custom AppError enum with thiserror for rich error types
- Result<T> type alias for cleaner code
- From implementations for automatic error conversion

**Configuration Presets (converter/config.rs)** - See `.prompts/rust-best-practices.md` Section 6
- Logo: High precision, filter speckle, stacked mode
- Icon: Medium precision, small artifact filtering
- Photo: Lower precision, cutout mode for complex images

## Development Guidelines

### For Rust Beginners
All code includes extensive "RUST LEARNING NOTE" comments explaining Rust concepts in context. Key concepts covered:
- Ownership and borrowing (see `.prompts/rust-best-practices.md` Section 1)
- Result/Option error handling (Section 2)
- Pattern matching (Section 6)
- Module system (Section 4)
- Trait implementations (Section 3)

### Code Style
- Use descriptive variable names
- Include doc comments (///) for public APIs
- Prefer explicit error handling over panics
- Keep functions small and focused
- Add "RUST LEARNING NOTE" for non-obvious Rust patterns

### Testing Strategy
- Unit tests in each module file
- Integration tests in tests/ directory
- Test with sample PNG images of varying sizes
- Follow patterns in `.prompts/testing-strategies.md`

## Implementation Status

**Phase 1: Complete ✓**
- Project setup with cargo
- Module structure created
- Error types defined
- Hello World TUI working (demo mode)

**Phase 2-6: Pending**
- TUI file selection and navigation
- VTracer integration for actual conversion
- Configuration form with presets
- Polish, testing, and distribution

## Common Tasks

### Running the TUI
```bash
cargo run
```
Use 'n' to navigate between screens, 'b' to go back, 'q' or Esc to quit.

### Adding New Dependencies
Edit `Cargo.toml` and run `cargo build` to download and compile.

### Cross-Compilation
```bash
cargo install cross
cross build --release --target x86_64-pc-windows-gnu
cross build --release --target x86_64-apple-darwin
```

## Quick Reference for Common Patterns

| Need to... | Check... | Example File |
|-----------|----------|--------------|
| Handle borrowed values | `.prompts/rust-best-practices.md` → Section 1 | src/tui/ui.rs |
| Create custom error type | `.prompts/rust-best-practices.md` → Section 2 | src/utils/error.rs |
| Design a new TUI screen | `.prompts/tui-architecture.md` → Section 4 | src/tui/app.rs |
| Process keyboard input | `.prompts/tui-architecture.md` → Section 2 | src/tui/handler.rs |
| Validate file path | `.prompts/security-practices.md` → Section 1 | src/utils/validation.rs |
| Write unit tests | `.prompts/testing-strategies.md` → Section 1 | src/converter/config.rs |
| Commit changes | `.prompts/git-workflow.md` → Commit Convention | - |
| Create feature branch | `.prompts/git-workflow.md` → Branch Naming | - |
| Set up CI/CD | `.prompts/cicd-practices.md` → GitHub Actions | .github/workflows/ |
| Release new version | `.prompts/cicd-practices.md` → Release Management | - |

## Notes

- VTracer uses O(n) algorithm vs Potrace's O(n²) for better performance
- Binary size target: 5-8 MB optimized
- TUI uses alternate screen (doesn't affect terminal history)
- Raw mode is enabled for immediate key input (no Enter needed)
- All patterns follow guidance in `.prompts/` directory

---

**Remember**: This is a learning project for Rust beginners. Always include clear comments explaining Rust concepts, and reference the appropriate `.prompts/` files before implementing new features.
