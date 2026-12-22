use std::path::PathBuf;

/// Return directories to scan for user-installed theme TOML files.
///
/// Includes the Opaline-specific config directory only.
/// For app-specific paths as well, use [`app_theme_dirs`].
pub fn theme_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();

    if let Some(config) = dirs::config_dir() {
        dirs.push(config.join("opaline").join("themes"));
    }

    dirs
}

/// Return theme directories for a specific application.
///
/// Adds `<app_name>/themes/` under the platform config directory
/// (`~/.config` on Linux, `~/Library/Application Support` on macOS,
/// `%APPDATA%` on Windows) to the base opaline theme directories. This lets consumers like `git-iris` or `unifly-tui`
/// discover themes from their own config paths.
pub fn app_theme_dirs(app_name: &str) -> Vec<PathBuf> {
    let mut dirs = theme_dirs();

    if let Some(config) = dirs::config_dir() {
        dirs.push(config.join(app_name).join("themes"));
    }

    dirs
}

/// Every `.toml` file in `dir` with its theme id, in filename order.
///
/// A missing or unreadable directory yields nothing: apps pass config paths
/// that most users never create.
#[cfg(feature = "builtin-themes")]
pub(crate) fn theme_files(dir: &std::path::Path) -> Vec<(String, PathBuf)> {
    let mut files: Vec<(String, PathBuf)> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "toml"))
        .filter_map(|path| {
            let id = crate::builtins::theme_id(&path.file_stem()?.to_string_lossy());
            Some((id, path))
        })
        .collect();
    files.sort_by(|a, b| a.1.cmp(&b.1));
    files
}
