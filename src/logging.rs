use chrono::{Local, TimeZone};
use fern::colors::{Color, ColoredLevelConfig};
use std::fs;
use std::io;
use std::path::PathBuf;

/// Initialize the logging system with per-module file logging and rotation
///
/// This creates separate log files for each module in the logs/ directory.
/// Files are rotated daily with the format: logs/{module}/{module}_{date}.log
pub fn init_logging() -> Result<(), fern::InitError> {
    // Ensure logs directory exists
    create_logs_directory()?;

    // Configure colors for console output (useful for development)
    let colors = ColoredLevelConfig::new()
        .error(Color::Red)
        .warn(Color::Yellow)
        .info(Color::Green)
        .debug(Color::Blue)
        .trace(Color::Magenta);

    // Base logger configuration
    let base_config = fern::Dispatch::new()
        .format(move |out, message, record| {
            out.finish(format_args!(
                "[{}][{}][{}] {}",
                Local::now().format("%Y-%m-%d %H:%M:%S%.3f"),
                record.target(),
                colors.color(record.level()),
                message
            ))
        })
        .level(log::LevelFilter::Debug)
        .level_for("gpui", log::LevelFilter::Trace) // More verbose for GPUI
        .level_for("heliovault", log::LevelFilter::Trace); // More verbose for our code

    // Create module-specific loggers
    let gui_logger = create_module_logger("gui", log::LevelFilter::Trace)?;
    let keystore_logger = create_module_logger("keystore", log::LevelFilter::Debug)?;
    let transaction_logger = create_module_logger("transaction", log::LevelFilter::Debug)?;
    let rpc_logger = create_module_logger("rpc", log::LevelFilter::Debug)?;
    let main_logger = create_module_logger("main", log::LevelFilter::Info)?;

    // Chain everything together
    base_config
        .chain(gui_logger)
        .chain(keystore_logger)
        .chain(transaction_logger)
        .chain(rpc_logger)
        .chain(main_logger)
        .chain(io::stdout()) // Also log to console
        .apply()?;

    log::info!("Logging system initialized");
    log::info!("Logs directory: logs/");

    Ok(())
}

/// Create a logger for a specific module that writes to its own file
fn create_module_logger(
    module_name: &str,
    level: log::LevelFilter,
) -> Result<fern::Dispatch, fern::InitError> {
    let log_file_path = get_log_file_path(module_name);

    // Ensure module directory exists
    if let Some(parent) = log_file_path.parent() {
        fs::create_dir_all(parent).map_err(|e| {
            io::Error::new(
                io::ErrorKind::Other,
                format!("Failed to create log directory for {}: {}", module_name, e),
            )
        })?;
    }

    // Create file logger for this module
    let file = fern::log_file(&log_file_path)?;

    // Clone module_name to owned String so it can be moved into the closure
    let module_name_owned = module_name.to_string();
    let module_prefix = format!("heliovault::{}", module_name);

    let dispatch = fern::Dispatch::new()
        .level(level)
        .filter(move |metadata| {
            // Log messages from this module or heliovault::{module}
            metadata.target().starts_with(&module_name_owned) ||
            metadata.target().starts_with(&module_prefix)
        })
        .chain(file);

    Ok(dispatch)
}

/// Get the log file path for a module with date-based rotation
fn get_log_file_path(module_name: &str) -> PathBuf {
    let date = Local::now().format("%Y-%m-%d").to_string();
    let filename = format!("{}_{}.log", module_name, date);

    PathBuf::from("logs")
        .join(module_name)
        .join(filename)
}

/// Create the main logs directory
fn create_logs_directory() -> Result<(), fern::InitError> {
    fs::create_dir_all("logs").map_err(|e| {
        io::Error::new(
            io::ErrorKind::Other,
            format!("Failed to create logs directory: {}", e),
        )
    })?;
    Ok(())
}

/// Clean up old log files (keeps last N days)
pub fn cleanup_old_logs(days_to_keep: i64) -> io::Result<()> {
    let logs_dir = PathBuf::from("logs");
    if !logs_dir.exists() {
        return Ok(());
    }

    let cutoff_date = Local::now() - chrono::Duration::days(days_to_keep);

    // Iterate through module directories
    for entry in fs::read_dir(logs_dir)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_dir() {
            // Iterate through log files in module directory
            for file_entry in fs::read_dir(&path)? {
                let file_entry = file_entry?;
                let file_path = file_entry.path();

                if let Some(filename) = file_path.file_name().and_then(|n| n.to_str()) {
                    // Extract date from filename (format: module_YYYY-MM-DD.log)
                    if let Some(date_str) = extract_date_from_filename(filename) {
                        if let Ok(file_date) = chrono::NaiveDate::parse_from_str(&date_str, "%Y-%m-%d") {
                            let file_datetime = file_date.and_hms_opt(0, 0, 0).unwrap();
                            let file_datetime = Local.from_local_datetime(&file_datetime).single();

                            if let Some(file_datetime) = file_datetime {
                                if file_datetime < cutoff_date {
                                    log::info!("Removing old log file: {:?}", file_path);
                                    fs::remove_file(file_path)?;
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    Ok(())
}

/// Extract date string from log filename
fn extract_date_from_filename(filename: &str) -> Option<String> {
    // Format: module_YYYY-MM-DD.log
    let parts: Vec<&str> = filename.rsplitn(2, '_').collect();
    if parts.len() == 2 {
        let date_part = parts[0].trim_end_matches(".log");
        Some(date_part.to_string())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_date_from_filename() {
        assert_eq!(
            extract_date_from_filename("gui_2025-10-24.log"),
            Some("2025-10-24".to_string())
        );
        assert_eq!(
            extract_date_from_filename("keystore_2025-01-15.log"),
            Some("2025-01-15".to_string())
        );
        assert_eq!(extract_date_from_filename("invalid.log"), None);
    }

    #[test]
    fn test_log_file_path() {
        let path = get_log_file_path("gui");
        let path_str = path.to_str().unwrap();
        assert!(path_str.starts_with("logs/gui/gui_"));
        assert!(path_str.ends_with(".log"));
    }
}
