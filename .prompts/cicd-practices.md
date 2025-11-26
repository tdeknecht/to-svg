# CI/CD Practices for Rust CLI Tools

**Context**: Rust Binary Distribution & GitHub Actions
**Last Updated**: 2025-11-26

## Overview

CI/CD best practices for building, testing, and distributing Rust command-line tools. Focused on cross-platform binary releases via GitHub Actions.

---

## Core CI/CD Principles for Rust Projects

### 1. Automation First

**What to Automate**:
- Code formatting checks (`cargo fmt`)
- Linting (`cargo clippy`)
- Unit and integration tests (`cargo test`)
- Security audits (`cargo audit`)
- Cross-platform builds
- Binary releases to GitHub
- Version tagging

**Benefits**:
- Consistent code quality
- Catch issues early
- Reliable releases across platforms
- Reduced manual effort

---

### 2. Fast Feedback Loops

**Rust-Specific Optimizations**:
- Cache Cargo dependencies between builds
- Use `cargo nextest` for faster test execution
- Run clippy and fmt checks in parallel with tests
- Fail fast on compilation errors

**Target Metrics**:
- Lint + test run: < 5 minutes
- Full cross-platform build: < 15 minutes
- Deploy to GitHub Releases: < 20 minutes total

---

### 3. Build Once, Deploy Everywhere

**Principle**: Build release binaries once and distribute to all platforms

**Implementation**:
1. Build optimized release binaries in CI
2. Create artifacts for each platform (Linux, macOS, Windows)
3. Attach binaries to GitHub Releases
4. Users download pre-built binaries (no Rust toolchain needed)

**Binary Naming Convention**:
```
to-svg-v1.0.0-x86_64-unknown-linux-gnu
to-svg-v1.0.0-x86_64-apple-darwin
to-svg-v1.0.0-aarch64-apple-darwin
to-svg-v1.0.0-x86_64-pc-windows-msvc.exe
```

---

## GitHub Actions Workflow Structure

### Workflow 1: Continuous Integration (CI)

**Trigger**: On every push and pull request
**Purpose**: Validate code quality and tests

```yaml
name: CI

on:
  push:
    branches: [ main ]
  pull_request:
    branches: [ main ]

jobs:
  test:
    name: Test Suite
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4

      - uses: dtolnay/rust-toolchain@stable

      - uses: Swatinem/rust-cache@v2

      - name: Run tests
        run: cargo test --all-features

  fmt:
    name: Rustfmt
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: rustfmt
      - run: cargo fmt --all -- --check

  clippy:
    name: Clippy
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: clippy
      - uses: Swatinem/rust-cache@v2
      - run: cargo clippy --all-targets --all-features -- -D warnings
```

---

### Workflow 2: Release Builds (CD)

**Trigger**: On version tags (v*)
**Purpose**: Build and publish release binaries

```yaml
name: Release

on:
  push:
    tags:
      - 'v*'

jobs:
  build:
    name: Build Release Binaries
    strategy:
      matrix:
        include:
          - target: x86_64-unknown-linux-gnu
            os: ubuntu-latest
          - target: x86_64-apple-darwin
            os: macos-latest
          - target: aarch64-apple-darwin
            os: macos-latest
          - target: x86_64-pc-windows-msvc
            os: windows-latest

    runs-on: ${{ matrix.os }}

    steps:
      - uses: actions/checkout@v4

      - uses: dtolnay/rust-toolchain@stable
        with:
          targets: ${{ matrix.target }}

      - uses: Swatinem/rust-cache@v2

      - name: Build release binary
        run: cargo build --release --target ${{ matrix.target }}

      - name: Create archive
        run: |
          # Platform-specific archive creation
          # Linux/macOS: tar.gz
          # Windows: zip

      - name: Upload artifact
        uses: actions/upload-artifact@v4
        with:
          name: to-svg-${{ matrix.target }}
          path: target/${{ matrix.target }}/release/to-svg*

  release:
    name: Create GitHub Release
    needs: build
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4

      - name: Download all artifacts
        uses: actions/download-artifact@v4

      - name: Create Release
        uses: softprops/action-gh-release@v1
        with:
          files: |
            to-svg-*/*
          generate_release_notes: true
        env:
          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
```

---

## Testing Strategy in CI

### Unit Tests

**What to Test**:
- Converter logic
- Validation functions
- Configuration presets
- Path completion logic
- Error handling

**CI Configuration**:
```bash
# Run all tests
cargo test --all-features

# Run with coverage (optional)
cargo tarpaulin --out Xml
```

### Integration Tests

**What to Test**:
- End-to-end conversion workflows
- TUI state transitions
- CLI argument parsing
- File I/O operations

**CI Configuration**:
```bash
# Integration tests in tests/ directory
cargo test --test integration_tests
```

### Linting and Formatting

**Clippy** (Rust linter):
```bash
# Run clippy with strict settings
cargo clippy --all-targets --all-features -- -D warnings

# This fails the build on any warnings
```

**Rustfmt** (Code formatter):
```bash
# Check formatting without changing files
cargo fmt --all -- --check

# Fail CI if code isn't formatted
```

---

## Release Management

### Semantic Versioning

**Version Format**: `vMAJOR.MINOR.PATCH`

**When to Increment**:
- **MAJOR**: Breaking changes (v1.0.0 → v2.0.0)
  - CLI argument changes that break scripts
  - Output format changes
  - Removed features

- **MINOR**: New features (v0.1.0 → v0.2.0)
  - Add CLI mode
  - Add configuration file support
  - Add new presets

- **PATCH**: Bug fixes (v0.1.0 → v0.1.1)
  - Fix crashes
  - Fix incorrect output
  - Performance improvements

### Release Process

**Manual Steps**:
1. Update version in `Cargo.toml`
2. Update `CHANGELOG.md`
3. Commit changes: `git commit -m "chore: bump version to v0.2.0"`
4. Create tag: `git tag -a v0.2.0 -m "Release v0.2.0"`
5. Push tag: `git push origin v0.2.0`

**Automated Steps** (via GitHub Actions):
1. Trigger release workflow on tag push
2. Build binaries for all platforms
3. Run full test suite
4. Create GitHub Release
5. Attach binaries to release
6. Generate release notes from commits

### CHANGELOG.md Format

```markdown
# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0] - 2025-12-01

### Added
- CLI mode for non-interactive usage (#9)
- Configuration file support with .toml format (#2)
- Advanced manual settings for VTracer parameters (#1)

### Changed
- Improved error messages for invalid file paths (#3)

### Fixed
- Fixed panic on empty input path (#23)
- Fixed progress bar percentage calculation (#4)

## [0.1.0] - 2025-11-15

### Added
- Initial release with TUI interface
- PNG to SVG conversion with VTracer
- Three conversion presets (Logo, Icon, Photo)
- Path auto-completion in file selection
```

---

## Cross-Platform Build Considerations

### Target Platforms

**Primary Targets**:
- `x86_64-unknown-linux-gnu` - Linux (most common)
- `x86_64-apple-darwin` - macOS Intel
- `aarch64-apple-darwin` - macOS Apple Silicon
- `x86_64-pc-windows-msvc` - Windows

**Additional Targets** (optional):
- `x86_64-unknown-linux-musl` - Static Linux binary
- `aarch64-unknown-linux-gnu` - Linux ARM (Raspberry Pi)

### Platform-Specific Issues

**Windows Considerations**:
- Use `.exe` extension
- Handle backslash path separators
- Test terminal capabilities (color support)

**macOS Considerations**:
- Build for both Intel and Apple Silicon
- Code signing (optional, for distribution)
- Notarization (optional, for distribution)

**Linux Considerations**:
- Use `musl` target for maximum compatibility
- Consider creating AppImage or Snap package

---

## Dependency Management

### Security Audits

**cargo-audit**: Check for known vulnerabilities

```yaml
# In CI workflow
- name: Security audit
  run: |
    cargo install cargo-audit
    cargo audit
```

### Dependency Updates

**Dependabot Configuration** (.github/dependabot.yml):
```yaml
version: 2
updates:
  - package-ecosystem: "cargo"
    directory: "/"
    schedule:
      interval: "weekly"
    open-pull-requests-limit: 5
```

**Manual Updates**:
```bash
# Check for outdated dependencies
cargo outdated

# Update dependencies
cargo update

# Update to latest compatible versions
cargo upgrade  # Requires cargo-edit
```

---

## Caching Strategies

### Cargo Cache

**GitHub Actions Caching**:
```yaml
- uses: Swatinem/rust-cache@v2
  with:
    cache-all-crates: true
```

**What Gets Cached**:
- `~/.cargo/registry` - Dependency metadata
- `~/.cargo/git` - Git dependencies
- `target/` - Compiled dependencies

**Benefits**:
- Faster CI runs (2-5x speedup)
- Reduced network usage
- More reliable builds

---

## Optimization for Release Binaries

### Cargo.toml Configuration

```toml
[profile.release]
# Optimize for size and speed
opt-level = 3
lto = true           # Link-time optimization
codegen-units = 1    # Single codegen unit for better optimization
strip = true         # Strip debug symbols

# For smaller binaries (optional)
[profile.release.package."*"]
opt-level = "z"      # Optimize for size
```

### Binary Size Comparison

**Default release build**: ~8-10 MB
**Optimized**: ~5-7 MB
**With upx compression**: ~2-3 MB (optional)

---

## Distribution Channels

### GitHub Releases

**Primary distribution method** for Rust CLI tools

**Benefits**:
- Free hosting
- Automatic versioning
- Direct download links
- Release notes integration

**Usage**:
```bash
# Users download pre-built binary
curl -L https://github.com/user/to-svg/releases/download/v0.1.0/to-svg-linux -o to-svg
chmod +x to-svg
./to-svg
```

### Package Managers

**Cargo** (Rust package manager):
```bash
# Publish to crates.io
cargo publish

# Users install via cargo
cargo install to-svg
```

**Homebrew** (macOS/Linux):
```ruby
# Formula: to-svg.rb
class ToSvg < Formula
  desc "PNG to SVG converter with TUI"
  homepage "https://github.com/user/to-svg"
  url "https://github.com/user/to-svg/releases/download/v0.1.0/to-svg-v0.1.0.tar.gz"
  sha256 "..."

  def install
    bin.install "to-svg"
  end
end
```

**Other Package Managers**:
- **Scoop** (Windows): JSON manifest
- **Chocolatey** (Windows): NuGet package
- **AUR** (Arch Linux): PKGBUILD script

---

## Monitoring CI/CD Health

### Key Metrics

**Build Health**:
- Build success rate: > 95%
- Average build time: < 15 minutes
- Cache hit rate: > 80%

**Test Health**:
- Test pass rate: 100%
- Test coverage: > 70% (target 80%)
- Flaky test rate: < 1%

**Release Health**:
- Release frequency: On-demand (tagged releases)
- Time from tag to release: < 20 minutes
- Binary size: Monitor trends (should stay stable or decrease)

### GitHub Actions Dashboard

**Monitor**:
- Workflow run history
- Failed jobs and reasons
- Dependency alerts (Dependabot)
- Security advisories

---

## CI/CD Checklist

### Pre-Release Checklist
- [ ] All tests passing locally
- [ ] Version bumped in Cargo.toml
- [ ] CHANGELOG.md updated
- [ ] README.md updated (if needed)
- [ ] Run `cargo fmt` and `cargo clippy`
- [ ] Commit changes with appropriate message
- [ ] Create and push version tag

### Post-Release Checklist
- [ ] GitHub Release created successfully
- [ ] All platform binaries attached
- [ ] Release notes generated
- [ ] Download and test binaries on each platform
- [ ] Update documentation if needed
- [ ] Announce release (if applicable)

---

## Common CI/CD Anti-Patterns

**For Rust Projects**:
- ❌ Not caching Cargo dependencies (slow builds)
- ❌ Running tests without `--all-features`
- ❌ Ignoring clippy warnings
- ❌ Not testing on all target platforms
- ❌ Manual binary creation (error-prone)
- ❌ Forgetting to update CHANGELOG.md
- ❌ Inconsistent version numbering
- ❌ Not stripping debug symbols from release builds
- ❌ Deploying without testing cross-platform
- ❌ Not using semantic versioning

---

## Troubleshooting CI/CD Issues

### Build Failures

**Dependency Issues**:
```bash
# Clear cache and rebuild
cargo clean
cargo build --release

# Update lockfile
cargo update
```

**Platform-Specific Failures**:
```bash
# Test cross-compilation locally
rustup target add x86_64-pc-windows-msvc
cargo build --target x86_64-pc-windows-msvc
```

### Test Failures in CI

**Flaky Tests**:
- Identify and fix flaky tests immediately
- Use `cargo test -- --test-threads=1` to isolate
- Add retries only as last resort

**Platform-Specific Test Failures**:
- Use conditional compilation for platform-specific code
- Test path handling on Windows and Unix separately

---

## Resources

### Rust CI/CD
- [GitHub Actions for Rust](https://github.com/actions-rs)
- [Swatinem/rust-cache](https://github.com/Swatinem/rust-cache)
- [Cross-compilation with cross](https://github.com/cross-rs/cross)

### Release Automation
- [cargo-release](https://github.com/crate-ci/cargo-release)
- [cargo-dist](https://github.com/axodotdev/cargo-dist)
- [softprops/action-gh-release](https://github.com/softprops/action-gh-release)

### Best Practices
- [Cargo Book - Publishing](https://doc.rust-lang.org/cargo/reference/publishing.html)
- [GitHub Actions Documentation](https://docs.github.com/en/actions)
- [Semantic Versioning](https://semver.org/)

---

## Implementation Status for to-svg

**Current State** (as of v0.1.0):
- ✅ Basic project structure
- ✅ Manual local builds
- ⏳ GitHub Actions CI (Issue #8)
- ⏳ Cross-platform release builds (Issue #7)
- ⏳ Automated releases
- ⏳ Package manager distribution

**Next Steps**:
1. Set up GitHub Actions CI workflow (Issue #8)
2. Implement cross-platform build workflow (Issue #7)
3. Create release automation
4. Consider package manager distribution
