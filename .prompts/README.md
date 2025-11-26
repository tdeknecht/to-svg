# .prompts - Development Best Practices

This folder contains comprehensive guidance for developing the **to-svg** PNG to SVG conversion utility using Rust and Ratatui TUI framework.

## Purpose

These prompt files serve as:
- **Reference documentation** for Rust patterns and idioms
- **Best practices guide** for TUI architecture and state management
- **Security checklist** for safe file handling
- **Testing strategies** for reliable code
- **AI assistant context** for tools like Claude Code, Cursor, and GitHub Copilot

## Available Prompts

### 📘 [rust-best-practices.md](./rust-best-practices.md)
Idiomatic Rust patterns for this project

**Topics:**
- Ownership & borrowing
- Error handling with Result and custom types
- Type system (enums, traits, generics)
- Module organization
- Performance & efficiency
- Common pitfalls for beginners

**Use when:** Writing any Rust code, fixing borrow checker errors, optimizing performance

---

### 🖥️ [tui-architecture.md](./tui-architecture.md)
Best practices for Ratatui-based terminal user interfaces

**Topics:**
- State machine patterns
- Event handling and keyboard input
- UI rendering and layout
- Terminal lifecycle management
- Widget development
- Performance optimization

**Use when:** Designing UI screens, handling user input, managing application state

---

### 🔒 [security-practices.md](./security-practices.md)
Security considerations for file handling and user input

**Topics:**
- Input validation and sanitization
- Safe file system operations
- Path traversal prevention
- Resource management
- Dependency security
- Common vulnerabilities

**Use when:** Handling file paths, reading/writing files, validating user input

---

### 🧪 [testing-strategies.md](./testing-strategies.md)
Testing approaches for Rust and TUI applications

**Topics:**
- Unit testing patterns
- Integration testing
- TUI testing challenges
- Property-based testing
- Test organization
- Coverage and CI

**Use when:** Writing tests, setting up CI/CD, debugging test failures

---

### 🔄 [git-workflow.md](./git-workflow.md)
Git best practices and version control workflow

**Topics:**
- Conventional commit messages
- Branch naming conventions
- Commit granularity and organization
- Pull request workflow
- Tagging releases
- Rust-specific Git patterns

**Use when:** Committing changes, creating branches, preparing releases, managing version control

---

### 🚀 [cicd-practices.md](./cicd-practices.md)
CI/CD practices for Rust binary distribution

**Topics:**
- GitHub Actions workflows
- Cross-platform builds
- Release automation
- Binary optimization
- Package distribution
- Dependency management

**Use when:** Setting up CI/CD, creating releases, distributing binaries, automating builds

---

## How to Use These Prompts

### For Developers

Read the relevant prompt file before working on related code:
- Starting a new feature? Check **tui-architecture.md** for patterns
- Handling errors? Review **rust-best-practices.md** error handling section
- Working with files? Consult **security-practices.md** first
- Writing tests? Follow **testing-strategies.md** guidelines

### For AI Coding Assistants

These prompts provide context about project conventions and best practices. When using tools like Claude Code or Cursor:

1. **Reference specific sections:** "Follow the state management patterns in .prompts/tui-architecture.md"
2. **Apply security guidelines:** "Validate the file path according to .prompts/security-practices.md"
3. **Use testing patterns:** "Write tests following .prompts/testing-strategies.md"

### Integration with AI Tools

**Claude Code:**
```
@.prompts/rust-best-practices.md Review this code for idiomatic patterns
```

**Cursor:**
Add `.prompts/` files to your codebase context for automatic suggestions

**GitHub Copilot:**
Open relevant prompt files in adjacent tabs for better context

---

## Project-Specific Patterns

These prompts are tailored to the **to-svg** project and reference actual code:
- `/home/td000/to-svg/src/tui/app.rs` - State machine example
- `/home/td000/to-svg/src/utils/error.rs` - Error handling
- `/home/td000/to-svg/src/utils/validation.rs` - Input validation
- `/home/td000/to-svg/src/converter/config.rs` - Configuration patterns

---

## Learning Path for Rust Beginners

If you're new to Rust, read the prompts in this order:

1. **rust-best-practices.md** (sections 1-4) - Core language concepts
2. **tui-architecture.md** (section 1) - Application structure
3. **security-practices.md** (sections 1-2) - Safe coding basics
4. **testing-strategies.md** (section 1) - Unit testing basics

Then revisit each file in depth as you work on specific features.

---

## Updating These Prompts

As the project evolves, update these prompts to reflect:
- New patterns discovered
- Lessons learned
- Changed conventions
- Additional best practices

Keep examples aligned with actual project code.

---

## Additional Resources

**Official Documentation:**
- [The Rust Book](https://doc.rust-lang.org/book/) - Comprehensive Rust guide
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/) - Practical examples
- [Ratatui Documentation](https://ratatui.rs/) - TUI framework docs
- [VTracer Repository](https://github.com/visioncortex/vtracer) - Vectorization library

**Project Documentation:**
- [CLAUDE.md](../CLAUDE.md) - High-level project guide
- [Cargo.toml](../Cargo.toml) - Dependencies and build config

---

## Quick Reference

| Need to... | Check... |
|-----------|----------|
| Handle borrowed values | rust-best-practices.md → Ownership & Borrowing |
| Create custom error type | rust-best-practices.md → Error Handling |
| Design a new TUI screen | tui-architecture.md → State Management |
| Process keyboard input | tui-architecture.md → Event Handling |
| Validate file path | security-practices.md → Input Validation |
| Prevent path traversal | security-practices.md → File System Operations |
| Write unit tests | testing-strategies.md → Unit Testing |
| Mock terminal for tests | testing-strategies.md → TUI Testing Challenges |
| Commit changes | git-workflow.md → Commit Message Convention |
| Create a branch | git-workflow.md → Branch Naming Strategy |
| Set up CI/CD | cicd-practices.md → GitHub Actions Workflows |
| Release a new version | cicd-practices.md → Release Management |

---

*Last updated: Phase 1 complete - Foundation established*
