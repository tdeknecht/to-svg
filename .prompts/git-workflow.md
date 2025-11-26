# Git Workflow & Best Practices

**Context**: Rust CLI/TUI Application
**Last Updated**: 2025-11-26

## Overview

Git workflow best practices for the to-svg project. These guidelines ensure clean history, easy collaboration, and maintainable version control.

---

## Commit Message Convention

### Conventional Commits Format

Follow the [Conventional Commits](https://www.conventionalcommits.org/) specification:

```
<type>(<scope>): <subject>

<body>

<footer>
```

#### Commit Types

- **feat**: New feature or functionality
- **fix**: Bug fix
- **docs**: Documentation changes only
- **style**: Code style changes (formatting, whitespace, no logic changes)
- **refactor**: Code restructuring without changing behavior
- **perf**: Performance improvements
- **test**: Adding or updating tests
- **chore**: Maintenance tasks (dependencies, build config, etc.)
- **ci**: CI/CD pipeline changes
- **build**: Build system or external dependency changes

#### Good Commit Messages for Rust Projects

```bash
# ✅ Good: Clear, specific, follows convention
feat(converter): add custom color precision parameter

Expose VTracer's color precision setting for advanced users.
Users can now manually adjust color precision from 1-32.

- Add color_precision field to ConversionConfig
- Update UI to show precision slider
- Add validation for valid range

Closes #15

# ✅ Good: Bug fix with context
fix(tui): resolve panic on empty file path input

Handle edge case where user presses Enter without
entering a path. Now shows error message instead of panicking.

Fixes #23

# ✅ Good: Refactoring
refactor(app): simplify state machine transitions

Consolidate duplicate transition logic into helper methods.
No behavior changes, just cleaner code.

# ✅ Good: Testing
test(validation): add unit tests for path validation

Add tests for edge cases:
- Empty paths
- Paths with special characters
- Non-existent directories
- Permission denied scenarios

# ✅ Good: Dependency updates
chore: update vtracer to 0.7.0

Update VTracer dependency for performance improvements
and bug fixes in polygon generation.
```

#### Bad Commit Messages

```bash
# ❌ Bad: Vague, no context
fix: fixed bug

# ❌ Bad: Too generic
update code

# ❌ Bad: Multiple unrelated changes
feat: add CLI mode, update README, fix tests, and refactor utils

# ❌ Bad: Not following convention
Added new feature for conversion

# ❌ Bad: No description
wip
```

---

## Branch Naming Strategy

### Branch Name Format

```
<type>/<short-description>
```

#### Branch Naming Rules

- **Use lowercase only** - No uppercase letters
- **Use hyphens as separators** - Not underscores or spaces
- **Keep descriptions concise** - 2-5 words, max 50 characters
- **Be descriptive** - Name should clearly indicate the purpose
- **Use only alphanumeric and hyphens** - Avoid special characters

```bash
# ✅ Good examples
feat/cli-mode
fix/path-validation-panic
docs/readme-simplification
refactor/converter-module
test/add-integration-tests
chore/update-dependencies

# ❌ Bad examples
feat/Add-CLI-Mode          # Uppercase
fix/path_validation        # Underscores
feat/new-feature           # Too vague
fix/bug                    # Not descriptive
```

#### Branch Types

**Primary Types:**
- **feat/** - New features
- **fix/** - Bug fixes
- **docs/** - Documentation updates
- **refactor/** - Code refactoring
- **test/** - Test additions or updates
- **chore/** - Maintenance tasks
- **perf/** - Performance improvements

#### Issue Number Integration

Include issue numbers for better traceability:

```bash
# ✅ Good: With issue numbers
feat/cli-mode-#9
fix/path-validation-panic-#23
refactor/converter-module-#45

# ✅ Also acceptable: Without issue numbers (for small changes)
docs/fix-typo
chore/format-code
```

---

## Commit Granularity

### Atomic Commits Principle

Each commit should represent a single, logical change.

#### Good Commit Granularity

```bash
# ✅ Good: Separate logical changes
git add Cargo.toml
git commit -m "chore: add clap dependency for CLI parsing"

git add src/cli.rs
git commit -m "feat(cli): add command-line argument parser"

git add src/main.rs
git commit -m "feat(cli): integrate CLI mode with TUI mode"

git add README.md
git commit -m "docs: document CLI usage in README"
```

#### Bad Commit Granularity

```bash
# ❌ Bad: Too many unrelated changes
git add .
git commit -m "feat: add CLI mode, update docs, fix bugs, refactor code"

# ❌ Bad: Too granular (changes are inseparable)
git add src/cli.rs
git commit -m "feat: add import statements"
git add src/cli.rs
git commit -m "feat: add parse function"
# These should be one commit
```

### Organizing Mixed Changes

When you have multiple unrelated changes, organize them logically:

```bash
# ✅ Good: Organized sequence
# 1. Dependency changes first
git add Cargo.toml Cargo.lock
git commit -m "chore: add clap dependency"

# 2. Source code changes
git add src/cli.rs
git commit -m "feat(cli): implement command-line interface"

# 3. Integration
git add src/main.rs
git commit -m "feat: add CLI mode selection logic"

# 4. Tests
git add src/cli.rs
git commit -m "test(cli): add unit tests for argument parsing"

# 5. Documentation last
git add README.md
git commit -m "docs: add CLI usage examples"
```

---

## Git Workflow for to-svg

### Feature Branch Workflow

```bash
# 1. Start from main branch
git checkout main
git pull origin main

# 2. Create feature branch
git checkout -b feat/cli-mode

# 3. Make changes and commit atomically
git add src/cli.rs
git commit -m "feat(cli): add command-line argument parser"

git add src/main.rs
git commit -m "feat: integrate CLI mode with existing TUI"

git add README.md
git commit -m "docs: document CLI usage and examples"

# 4. Push feature branch
git push -u origin feat/cli-mode

# 5. Create pull request via GitHub UI
# - Fill out PR description
# - Link related issues
# - Request review if needed

# 6. After PR approval and CI passes, merge via GitHub UI
# - Squash or merge commit as appropriate
# - Delete branch after merge

# 7. Clean up local branch
git checkout main
git pull origin main
git branch -d feat/cli-mode
```

### Working with Cargo Files

```bash
# When updating dependencies
git add Cargo.toml Cargo.lock
git commit -m "chore: update ratatui to 0.29"

# When adding new dependencies
git add Cargo.toml Cargo.lock
git commit -m "feat: add serde for config file support"
```

### Rust-Specific Commit Patterns

```bash
# Module additions
git add src/cli/mod.rs src/cli/parser.rs src/cli/validator.rs
git commit -m "feat(cli): add CLI module with parser and validator"

# Error type changes
git add src/utils/error.rs
git commit -m "refactor(error): add CliError variant to AppError enum"

# Test additions
git add src/converter/config.rs  # Contains both code and tests
git commit -m "test(config): add unit tests for preset validation"

# Clippy/formatting fixes
git add src/
git commit -m "style: fix clippy warnings and run rustfmt"
```

---

## Merge vs Rebase

### When to Merge

**Use merge when:**
- Integrating feature branches into main (via Pull Request)
- Preserving complete branch history is important

```bash
# ✅ CORRECT - Merge via Pull Request
git push -u origin feat/new-feature
# Create PR via GitHub UI
# Merge after approval via GitHub's "Merge pull request" button
```

### When to Rebase

**Use rebase when:**
- Updating feature branch with latest main changes
- Cleaning up local commit history before pushing

```bash
# Update feature branch with main changes
git checkout feat/my-feature
git fetch origin
git rebase origin/main

# Interactive rebase to clean up commits
git rebase -i HEAD~3
# Allows squashing, reordering, editing commits
```

### ⚠️ Never Rebase Public Branches

```bash
# ❌ NEVER do this on main/shared branches
git checkout main
git rebase feat/my-feature  # DON'T!

# ✅ CORRECT - Use Pull Requests
git push origin feat/my-feature
# Then merge via GitHub UI
```

---

## Working with Remotes

```bash
# View remotes
git remote -v

# Fetch from remote
git fetch origin

# Pull with rebase (cleaner history)
git pull --rebase origin main

# Push to remote
git push origin feat/my-feature

# Push tags (for releases)
git push origin --tags

# Force push (use with caution, only on feature branches!)
git push --force-with-lease origin feat/my-feature
```

---

## Stashing Changes

```bash
# Save current work in progress
git stash save "WIP: implementing CLI argument parsing"

# List stashes
git stash list

# Apply most recent stash
git stash apply

# Apply and remove stash
git stash pop
```

---

## Tagging Releases

### Semantic Versioning Tags

```bash
# Create annotated tag for release
git tag -a v0.1.0 -m "Initial release with TUI interface"

# List tags
git tag -l

# Push tag to remote
git push origin v0.1.0

# Push all tags
git push origin --tags
```

### Tag Naming Convention

```bash
# ✅ Good: Semantic versioning
v0.1.0    # Initial development release
v0.2.0    # Minor release (new CLI mode)
v0.2.1    # Patch release (bug fixes)
v1.0.0    # First stable release

# ✅ Good: Pre-release tags
v1.0.0-alpha.1
v1.0.0-beta.1
v1.0.0-rc.1
```

---

## .gitignore for Rust Projects

```gitignore
# Rust
/target/
Cargo.lock  # Only if library (include for binaries)
**/*.rs.bk

# IDE
.vscode/
.idea/
*.swp

# OS
.DS_Store
Thumbs.db

# Testing
*.profraw
*.profdata

# Build artifacts
*.o
*.so
*.dylib
*.dll
*.exe

# Temporary
*.tmp
.cache/
```

---

## Git Best Practices Checklist

### Before Committing
- [ ] Review changes: `git diff`
- [ ] Run tests: `cargo test`
- [ ] Run linter: `cargo clippy`
- [ ] Run formatter: `cargo fmt`
- [ ] Stage only related files
- [ ] Write clear commit message

### Before Pushing
- [ ] Commits are atomic and logical
- [ ] No secrets in commits
- [ ] Pull latest: `git pull --rebase origin main`
- [ ] Resolve conflicts if any
- [ ] Tests still pass after rebase

### Before Creating PR
- [ ] Branch is up to date with main
- [ ] All commits follow convention
- [ ] PR has clear description
- [ ] Related issues linked
- [ ] CI checks pass

---

## Common Git Anti-Patterns for Rust Projects

- ❌ Committing `/target/` directory
- ❌ Committing Cargo.lock for libraries (keep for binaries!)
- ❌ Using `git add .` without review
- ❌ Large commits mixing features and refactors
- ❌ Commit messages like "fix", "update", "wip"
- ❌ Not running `cargo fmt` before committing
- ❌ Ignoring clippy warnings
- ❌ Force pushing to main branch
- ❌ Committing with failing tests

---

## Quick Reference Commands

```bash
# Daily workflow
git status                      # Check status
git add <file>                  # Stage changes
git commit -m "type: message"   # Commit
git push                        # Push to remote

# Branching
git checkout -b feat/feature    # Create and switch
git branch -d feat/feature      # Delete local branch

# Syncing
git fetch origin                # Fetch updates
git pull --rebase origin main   # Sync with main

# Rust-specific
cargo fmt                       # Format before commit
cargo clippy                    # Lint before commit
cargo test                      # Test before commit
```

---

## Resources

- [Conventional Commits](https://www.conventionalcommits.org/)
- [Git Official Documentation](https://git-scm.com/doc)
- [Semantic Versioning](https://semver.org/)
- [Rust Project Guidelines](https://rust-lang.github.io/api-guidelines/)
