//! Where the application's logs go: the console, and optionally a file.
//!
//! The console is always written. A file is added only when the application asks for one —
//! [`App::log_file`](crate::http::App::log_file) or the `LOG_FILE` variable — so an
//! application that sets neither logs exactly as before. A daemon nobody watches (a NAS, a
//! Windows service) needs the file: its console goes nowhere.
//!
//! - `LOG_FILE=/var/log/app.log` — appended to, created with its folder if missing;
//! - `LOG_FILE_LEVEL=warn` — the file's own level (default: the console's, `RUST_LOG` or
//!   `LOG_LEVEL`), to keep only what deserves a look later.
//!
//! A file that cannot be opened never stops the application: it logs to the console and says
//! why.

use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use tracing::Subscriber;
use tracing_subscriber::registry::LookupSpan;
use tracing_subscriber::{EnvFilter, Layer, fmt, layer::SubscriberExt, util::SubscriberInitExt};

/// Path of the log file, when set.
pub const LOG_FILE_ENV: &str = "LOG_FILE";
/// Level of the log file (`error`, `warn`, `info`… or a full `RUST_LOG`-style directive).
pub const LOG_FILE_LEVEL_ENV: &str = "LOG_FILE_LEVEL";

/// The log file named by `LOG_FILE`, if any.
pub(crate) fn log_file_from_env() -> Option<PathBuf> {
    non_empty_env(LOG_FILE_ENV).map(PathBuf::from)
}

/// Installs the global logger: the console, plus `log_file` when given, at `file_level`
/// (or `LOG_FILE_LEVEL`, or the console's level).
pub(crate) fn init_tracing(log_level: &str, log_file: Option<&Path>, file_level: Option<&str>) {
    let Some(path) = log_file else {
        // No file: the console alone, exactly as Karbon has always set it up.
        tracing_subscriber::registry()
            .with(console_filter(log_level))
            .with(fmt::layer())
            .init();
        return;
    };

    match open_log_file(path) {
        Ok(file) => {
            tracing_subscriber::registry()
                .with(fmt::layer().with_filter(console_filter(log_level)))
                .with(file_layer(file, file_filter(log_level, file_level)))
                .init();
            tracing::info!("Logging to {}", path.display());
        }
        Err(error) => {
            tracing_subscriber::registry()
                .with(console_filter(log_level))
                .with(fmt::layer())
                .init();
            tracing::warn!("Log file {} cannot be opened ({error}) — logging to the console only", path.display());
        }
    }
}

/// Opens the log file for appending, creating it and its folder when missing.
fn open_log_file(path: &Path) -> std::io::Result<File> {
    if let Some(parent) = path.parent().filter(|parent| !parent.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)?;
    }

    OpenOptions::new().create(true).append(true).open(path)
}

/// The file's layer: plain text (no colour codes), its own level.
fn file_layer<S>(file: File, filter: EnvFilter) -> impl Layer<S>
where
    S: Subscriber + for<'a> LookupSpan<'a>,
{
    fmt::layer().with_ansi(false).with_writer(Mutex::new(file)).with_filter(filter)
}

/// The console's level: `RUST_LOG` when set, `LOG_LEVEL` otherwise.
fn console_filter(log_level: &str) -> EnvFilter {
    EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(log_level))
}

/// The file's level: the one set in code, then `LOG_FILE_LEVEL`, then the console's.
fn file_filter(log_level: &str, file_level: Option<&str>) -> EnvFilter {
    match file_level.map(str::to_string).or_else(|| non_empty_env(LOG_FILE_LEVEL_ENV)) {
        Some(level) => EnvFilter::new(level),
        None => console_filter(log_level),
    }
}

fn non_empty_env(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_path(name: &str) -> PathBuf {
        std::env::temp_dir()
            .join(format!("karbon-log-{}", uuid::Uuid::new_v4()))
            .join(name)
    }

    #[test]
    fn the_file_and_its_folder_are_created_then_appended_to() {
        let path = temp_path("logs/app.log");

        std::io::Write::write_all(&mut open_log_file(&path).unwrap(), b"first\n").unwrap();
        std::io::Write::write_all(&mut open_log_file(&path).unwrap(), b"second\n").unwrap();

        assert_eq!(std::fs::read_to_string(&path).unwrap(), "first\nsecond\n");
        let _ = std::fs::remove_dir_all(path.parent().unwrap().parent().unwrap());
    }

    /// The file keeps its own level and carries no terminal colour codes.
    #[test]
    fn the_file_receives_plain_text_at_its_own_level() {
        let path = temp_path("app.log");
        let file = open_log_file(&path).unwrap();
        let subscriber = tracing_subscriber::registry().with(file_layer(file, EnvFilter::new("warn")));

        tracing::subscriber::with_default(subscriber, || {
            tracing::info!("below the file level");
            tracing::warn!("worth keeping");
        });

        let written = std::fs::read_to_string(&path).unwrap();
        assert!(written.contains("worth keeping"), "{written}");
        assert!(!written.contains("below the file level"), "{written}");
        assert!(!written.contains('\u{1b}'), "colour codes in the file: {written:?}");
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }
}
