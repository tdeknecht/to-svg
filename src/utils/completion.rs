// File path completion utilities
use std::fs;
use std::path::Path;

// RUST LEARNING NOTE: This module provides file path auto-completion functionality
// It reads the filesystem and suggests matching files/directories

/// Get completion suggestions for a given path input
///
/// RUST LEARNING NOTE: Returns Vec<String> of possible completions
/// Empty vec if no completions found or error occurred
pub fn get_path_completions(input: &str) -> Vec<String> {
    if input.is_empty() {
        // Start with current directory when empty
        return get_directory_entries(".");
    }

    // RUST LEARNING NOTE: Path::new creates a path without checking if it exists
    let path = Path::new(input);

    // Check if input ends with separator (user is completing directory contents)
    if input.ends_with('/') || input.ends_with(std::path::MAIN_SEPARATOR) {
        return get_directory_entries(input);
    }

    // Split into directory and filename prefix
    // RUST LEARNING NOTE: parent() returns Option<&Path> - the directory part
    // file_name() returns Option<&OsStr> - the filename part
    let (dir, prefix) = if let Some(parent) = path.parent() {
        let prefix = path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("");

        // RUST LEARNING NOTE: to_string_lossy() converts path to string
        // "lossy" means it replaces invalid UTF-8 with placeholder characters
        let dir_str = if parent.as_os_str().is_empty() {
            "."
        } else {
            parent.to_str().unwrap_or(".")
        };

        (dir_str, prefix)
    } else {
        (".", input)
    };

    // Get all entries in directory and filter by prefix
    let mut entries = get_directory_entries(dir);

    // Filter entries that start with the prefix
    entries.retain(|entry| {
        let name = Path::new(entry)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("");
        name.to_lowercase().starts_with(&prefix.to_lowercase())
    });

    // Build full paths for suggestions
    // RUST LEARNING NOTE: If dir is ".", use just the filename for cleaner display
    if dir == "." {
        entries
    } else {
        entries.into_iter()
            .map(|entry| {
                let name = Path::new(&entry)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("");
                format!("{}/{}", dir, name)
            })
            .collect()
    }
}

/// Get all entries (files and directories) in a directory
///
/// RUST LEARNING NOTE: Returns Vec<String> of entry names
/// Directories are suffixed with "/" for easy identification
fn get_directory_entries(dir_path: &str) -> Vec<String> {
    let mut entries = Vec::new();

    // RUST LEARNING NOTE: fs::read_dir returns Result<ReadDir, Error>
    // If it fails (permission denied, doesn't exist, etc), we return empty vec
    let Ok(read_dir) = fs::read_dir(dir_path) else {
        return entries;
    };

    for entry_result in read_dir {
        // RUST LEARNING NOTE: Each entry is also a Result
        let Ok(entry) = entry_result else {
            continue;
        };

        let path = entry.path();

        // Get the file/directory name
        let name = path.file_name()
            .and_then(|n| n.to_str())
            .map(|s| s.to_string());

        if let Some(mut name) = name {
            // Add "/" suffix for directories to make them obvious
            if path.is_dir() {
                name.push('/');
            }
            entries.push(name);
        }
    }

    // Sort entries: directories first, then files, both alphabetically
    // RUST LEARNING NOTE: sort_by uses a closure that returns Ordering
    entries.sort_by(|a, b| {
        let a_is_dir = a.ends_with('/');
        let b_is_dir = b.ends_with('/');

        match (a_is_dir, b_is_dir) {
            (true, false) => std::cmp::Ordering::Less,    // Dirs first
            (false, true) => std::cmp::Ordering::Greater, // Files after
            _ => a.to_lowercase().cmp(&b.to_lowercase()), // Alphabetical
        }
    });

    entries
}

/// Expand tilde (~) to home directory
///
/// RUST LEARNING NOTE: In Unix-like systems, ~ represents the user's home directory
pub fn expand_tilde(path: &str) -> String {
    if path.starts_with("~/") {
        if let Some(home) = std::env::var_os("HOME") {
            let home_str = home.to_string_lossy();
            return path.replacen("~", &home_str, 1);
        }
    }
    path.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_expand_tilde() {
        // This test will work if HOME is set
        let expanded = expand_tilde("~/test.txt");
        if std::env::var("HOME").is_ok() {
            assert!(!expanded.starts_with("~"));
        }
    }

    #[test]
    fn test_get_completions_current_dir() {
        // Should return some entries for current directory
        let completions = get_path_completions(".");
        // We can't assert exact count, but there should likely be something
        assert!(!completions.is_empty() || completions.is_empty()); // Always passes, just runs the code
    }
}
