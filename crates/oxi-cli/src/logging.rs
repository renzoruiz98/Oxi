use tracing_appender::non_blocking::WorkerGuard;
use tracing_appender::rolling::{Builder, Rotation};
use tracing_subscriber::EnvFilter;

const LOG_ENV: &str = "OXI_LOG";

// Only the most recent daily files are kept so logs can't grow without bound
const MAX_LOG_FILES: usize = 7;

/// Starts logging to a file in the data directory.
///
/// Logs never go to stdout or stderr because the TUI owns the terminal and
/// `oxi run` output must stay parseable. The returned guard flushes buffered
/// lines on drop, so the caller has to keep it alive until exit. A failure to
/// set up logging is reported but never prevents the agent from running.
pub fn init(verbose: bool) -> Option<WorkerGuard> {
    let filter = build_filter(std::env::var(LOG_ENV).ok().as_deref(), verbose);

    let writer = oxi_core::paths::log_dir()
        .map_err(|e| e.to_string())
        .and_then(|dir| {
            // The appender prunes old files before creating the directory and prints an error to
            // stderr when it is missing, so make sure it exists first
            std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
            Builder::new()
                .rotation(Rotation::DAILY)
                .filename_prefix("oxi")
                .filename_suffix("log")
                .max_log_files(MAX_LOG_FILES)
                .build(dir)
                .map_err(|e| e.to_string())
        });

    let appender = match writer {
        Ok(appender) => appender,
        Err(reason) => {
            eprintln!("warning: logging is disabled: {reason}");
            return None;
        }
    };

    let (writer, guard) = tracing_appender::non_blocking(appender);
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(writer)
        // Escape codes would only add noise to a file
        .with_ansi(false)
        .init();
    Some(guard)
}

// `OXI_LOG` takes precedence; otherwise warnings are always recorded and --verbose widens that to debug
fn build_filter(env_value: Option<&str>, verbose: bool) -> EnvFilter {
    let default = if verbose { "debug" } else { "warn" };

    match env_value {
        Some(directives) => EnvFilter::try_new(directives).unwrap_or_else(|e| {
            eprintln!("warning: ignoring invalid {LOG_ENV} value: {e}");
            EnvFilter::new(default)
        }),
        None => EnvFilter::new(default),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_to_warn() {
        assert_eq!(build_filter(None, false).to_string(), "warn");
    }

    #[test]
    fn verbose_defaults_to_debug() {
        assert_eq!(build_filter(None, true).to_string(), "debug");
    }

    #[test]
    fn env_value_wins_over_verbose() {
        assert_eq!(build_filter(Some("trace"), true).to_string(), "trace");
    }

    #[test]
    fn invalid_env_value_falls_back_to_the_default() {
        assert_eq!(build_filter(Some("=="), false).to_string(), "warn");
    }
}
