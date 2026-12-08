//! Log file, matching Python's `[timestamp] [LEVEL] message` format.

use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::Path;

use chrono::Local;
use serde_json::Value;

use crate::core::events;
use crate::core::paths;

/// Open the log for appending and enforce mode 0600 on both new and existing
/// files. Log lines can include tokens and paths, so they stay private.
fn open_log(path: &Path) -> std::io::Result<File> {
    let file = OpenOptions::new()
        .create(true)
        .append(true)
        .mode(0o600)
        .open(path)?;
    fs::set_permissions(path, fs::Permissions::from_mode(0o600))?;
    Ok(file)
}

/// Append a redacted `[timestamp] [LEVEL] message` line to the log file and
/// emit it as an `event=log` event. Failures to write are ignored.
pub fn log(level: &str, message: &str) {
    let dir = paths::config_dir();
    let _ = fs::create_dir_all(&dir);
    let message = events::redact_message(message);
    let stamp = Local::now().format("%Y-%m-%d %H:%M:%S");
    let level = level.to_uppercase();
    if let Ok(mut file) = open_log(&paths::log_file()) {
        let _ = writeln!(file, "[{stamp}] [{level}] {message}");
    }
    events::emit(
        "log",
        vec![
            ("level", Value::String(level)),
            ("message", Value::String(message)),
        ],
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn log_file_is_created_and_reopened_as_0600() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sync.log");

        fs::write(&path, "old").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();

        drop(open_log(&path).unwrap());

        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }
}
