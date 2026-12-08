use std::env;
use std::fs;
use std::thread;

#[derive(Debug, PartialEq)]
enum EntryType {
    Info,
    Warn,
    Error,
}

#[derive(Debug, PartialEq)]
enum ParseError {
    WrongFieldCount,
    EmptyField,
    InvalidCategory,
}

#[derive(Debug, PartialEq)]
// Borrowed record. lifetime 'a means the LogEntry borrows its text from the original input line.
struct LogEntry<'a> {
    timestamp: &'a str,
    category: EntryType,
    message: &'a str,
}

struct FileSummary {
    filename: String,
    total_entries: usize,
    info_count: usize,
    warn_count: usize,
    error_count: usize,
    malformed_count: usize,
}

// ============= File Reading =============

fn read_file(filename: &str) -> Result<String, std::io::Error> {
    // In rust, the final expression without a semicolon is returned.
    fs::read_to_string(filename)
}

// ============= Parse Line =============

fn parse_line(line: &str) -> Result<LogEntry<'_>, ParseError> {
    let fields: Vec<&str> = line.split('|').collect();

    if fields.len() != 3 {
        return Err(ParseError::WrongFieldCount);
    }

    if fields.iter().any(|field| field.trim().is_empty()) {
        return Err(ParseError::EmptyField);
    }

    let category = match fields[1] {
        "INFO" => EntryType::Info,
        "WARN" => EntryType::Warn,
        "ERROR" => EntryType::Error,
        _ => return Err(ParseError::InvalidCategory),
    };

    Ok(LogEntry {
        timestamp: fields[0],
        category,
        message: fields[2],
    })
}

fn analyze_contents(filename: &str, contents: &str) -> FileSummary {
    let mut summary = FileSummary {
        filename: filename.to_string(),
        total_entries: 0,
        info_count: 0,
        warn_count: 0,
        error_count: 0,
        malformed_count: 0,
    };

    for line in contents.lines() {
        if line.trim().is_empty() {
            continue;
        }

        match parse_line(line) {
            Ok(entry) => {
                summary.total_entries += 1;

                match entry.category {
                    EntryType::Info => summary.info_count += 1,
                    EntryType::Warn => summary.warn_count += 1,
                    EntryType::Error => summary.error_count += 1,
                }
            }

            Err(_) => {
                summary.malformed_count += 1;
            }
        }
    }

    summary
}

fn main() {
    let arguments: Vec<String> = env::args().collect();

    if arguments.len() < 2 {
        eprintln!("Usage: language-strength <log-file> [<log-file> ...]");
        std::process::exit(1);
    }

    // A JoinHandle represents a worker thread that the main thread can wait for later.
    let mut handles = Vec::new();

    for filename in &arguments[1..] {
        // creates an owned String for the worker
        let filename = filename.clone();

        // moves that owned filename into the worker thread.
        // The worker must own the filename because it may continue running after the main loop moves on.
        let handle = thread::spawn(move || -> Result<FileSummary, (String, std::io::Error)> {
            let contents = read_file(&filename).map_err(|error| (filename.clone(), error))?;
            Ok(analyze_contents(&filename, &contents))
        });

        handles.push(handle);
    }

    let mut had_error = false;

    for handle in handles {
        match handle.join() {
            // Thread finished successfully and the file analysis succeeded.
            Ok(Ok(summary)) => {
                println!("File: {}", summary.filename);
                println!("Total entries: {}", summary.total_entries);
                println!("INFO entries: {}", summary.info_count);
                println!("WARN entries: {}", summary.warn_count);
                println!("ERROR entries: {}", summary.error_count);
                println!("Malformed entries: {}", summary.malformed_count);
            }

            // The thread finished, but the file reading failed.
            Ok(Err((filename, error))) => {
                eprintln!("Worker could not read '{}': {}", filename, error);
                had_error = true;
            }

            // The worker thread itself panicked.
            Err(_) => {
                eprintln!("A worker thread panicked.");
                had_error = true;
            }
        }
    }

    if had_error {
        std::process::exit(1);
    }
}

// =========== Unit Tests ===========

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_log_line() {
        let result = parse_line("2026-12-06T10:15:22Z|INFO|server started");

        assert_eq!(
            result,
            Ok(LogEntry {
                timestamp: "2026-12-06T10:15:22Z",
                category: EntryType::Info,
                message: "server started",
            })
        );
    }

    #[test]
    fn rejects_wrong_field_count() {
        assert_eq!(
            parse_line("2026-12-06T10:15:22Z|INFO"),
            Err(ParseError::WrongFieldCount)
        );
    }

    #[test]
    fn rejects_empty_field() {
        assert_eq!(
            parse_line("2026-12-06T10:15:22Z||server started"),
            Err(ParseError::EmptyField)
        );
    }

    #[test]
    fn rejects_invalid_category() {
        assert_eq!(
            parse_line("2026-12-06T10:15:22Z|DEBUG|unexpected category"),
            Err(ParseError::InvalidCategory)
        );
    }

    #[test]
    fn rejects_extra_field() {
        assert_eq!(
            parse_line("2026-12-06T10:15:22Z|INFO|server started|extra"),
            Err(ParseError::WrongFieldCount)
        );
    }

    #[test]
    fn rejects_whitespace_only_field() {
        assert_eq!(
            parse_line("2026-12-06T10:15:22Z|INFO|   "),
            Err(ParseError::EmptyField)
        );
    }

    #[test]
    fn rejects_whitespace_only_timestamp() {
        assert_eq!(
            parse_line("   |INFO|server started"),
            Err(ParseError::EmptyField)
        );
    }

    #[test]
    fn summarizes_valid_entries() {
        let contents = "\
    time|INFO|started
    time|WARN|slow
    time|ERROR|failed";

        let summary = analyze_contents("test.log", contents);

        assert_eq!(summary.filename, "test.log");
        assert_eq!(summary.total_entries, 3);
        assert_eq!(summary.info_count, 1);
        assert_eq!(summary.warn_count, 1);
        assert_eq!(summary.error_count, 1);
        assert_eq!(summary.malformed_count, 0);
    }

    #[test]
    fn counts_malformed_entries_and_skips_blank_lines() {
        let contents = "\
    time|INFO|started

    bad line
    time|DEBUG|unsupported";

        let summary = analyze_contents("test.log", contents);

        assert_eq!(summary.total_entries, 1);
        assert_eq!(summary.info_count, 1);
        assert_eq!(summary.warn_count, 0);
        assert_eq!(summary.error_count, 0);
        assert_eq!(summary.malformed_count, 2);
    }

    #[test]
    fn summarizes_empty_contents() {
        let summary = analyze_contents("empty.log", "");

        assert_eq!(summary.filename, "empty.log");
        assert_eq!(summary.total_entries, 0);
        assert_eq!(summary.info_count, 0);
        assert_eq!(summary.warn_count, 0);
        assert_eq!(summary.error_count, 0);
        assert_eq!(summary.malformed_count, 0);
    }
}
