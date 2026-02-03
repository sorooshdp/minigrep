use regex::Regex;
use std::env;
use std::error::Error;
use std::fs::{self, File};
use std::io::{BufReader, Read};
use std::path::Path;

// reference for printing colored text using ANSI escape code
// https://stackoverflow.com/questions/69981449/how-do-i-print-colored-text-to-the-terminal-in-rust
const RED: &str = "\x1b[31m";
const BOLD: &str = "\x1b[1m";
const RESET: &str = "\x1b[0m";
const BRIGHT_MAGENTA: &str = "\x1b[95m";
const YELLOW: &str = "\x1b[33m";

pub struct Config {
    pub recursive_search: bool,
    pub use_regex: bool,
    pub query: String,
    pub file_path: String,
    pub ignore_case: bool,
}

impl Config {
    pub fn build(mut args: impl Iterator<Item = String>) -> Result<Config, &'static str> {
        args.next(); // skip program name

        let mut recursive_search = false;
        let mut use_regex = false;
        let mut query = None;
        let mut file_path = None;

        for arg in args {
            match arg.as_str() {
                "-r" | "--recursive" => recursive_search = true,
                "-e" | "--regex" => use_regex = true,
                "-i" | "--ignore-case" => {} // handled by env var
                _ => {
                    if query.is_none() {
                        query = Some(arg);
                    } else if file_path.is_none() {
                        file_path = Some(arg);
                    }
                }
            }
        }

        let query = query.ok_or("Didn't get a query string")?;
        let file_path = file_path.ok_or("Didn't get a file path")?;
        let ignore_case = env::var("IGNORE_CASE").is_ok();

        Ok(Config {
            recursive_search,
            use_regex,
            query,
            file_path,
            ignore_case,
        })
    }
}

fn build_matcher(query: &str, use_regex: bool, ignore_case: bool) -> Result<Regex, regex::Error> {
    let pattern = if use_regex {
        query.to_string()
    } else {
        // Escapes special chars like . * + ? etc
        // regex::escape("file.txt") -> Returns "file\.txt"
        regex::escape(query)
    };

    let pattern = if ignore_case {
        format!("(?i){}", pattern)
    } else {
        pattern
    };

    Regex::new(&pattern)
}

pub fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let matcher = build_matcher(&config.query, config.use_regex, config.ignore_case)?;

    let path = Path::new(&config.file_path);

    if path.is_dir() {
        search_directory(path, &config, &matcher)?;
    } else {
        search_file(path, &matcher)?;
    }

    Ok(())
}

fn is_binary(path: &Path) -> bool {
    let file = match File::open(path) {
        Ok(f) => f,
        Err(_) => return false,
    };

    let mut reader = BufReader::new(file);
    let mut buffer = [0u8; 8192];

    let bytes_read = match reader.read(&mut buffer) {
        Ok(n) => n,
        Err(_) => return false,
    };

    // Check for null bytes (strong indicator of binary)
    buffer[..bytes_read].contains(&0)
}

fn search_directory(path: &Path, config: &Config, matcher: &Regex) -> Result<(), Box<dyn Error>> {
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_dir() {
            if config.recursive_search {
                search_directory(&path, config, matcher)?;
            } else {
                eprintln!(
                    "Skipping direcotyr: {} (use -r for recursive search)",
                    path.display()
                );
            }
        } else if path.is_file() {
            if let Err(e) = search_file(&path, matcher) {
                eprintln!(
                    "{}Warning: Could not read {}: {}{}",
                    YELLOW,
                    path.display(),
                    e,
                    RESET
                );
            }
        }
    }

    Ok(())
}

fn search_file(path: &Path, matcher: &Regex) -> Result<(), Box<dyn Error>> {
    if is_binary(path) {
        return Ok(());
    }
    let contents = fs::read_to_string(path)?;
    let results = search(matcher, &contents);

    if !results.is_empty() {
        println!(
            "\n--- {} ---",
            format!("{}{}{}", BRIGHT_MAGENTA, path.display(), BRIGHT_MAGENTA)
        );
        for (line_num, line) in results {
            let highlited =
                matcher.replace_all(line, format!("{}{}{}", RED, matcher.as_str(), RESET));
            println!(
                "{}: {}",
                format!("{}{}{}", BOLD, line_num, RESET),
                highlited
            );
        }
    }

    Ok(())
}

pub fn search<'a>(matcher: &Regex, contents: &'a str) -> Vec<(usize, &'a str)> {
    contents
        .lines()
        .enumerate()
        .filter(|(_, line)| matcher.is_match(line))
        .map(|(num, line)| (num + 1, line))
        .collect()
}

pub fn search_case_insensitive<'a>(query: &str, contents: &'a str) -> Vec<(usize, &'a str)> {
    let query = query.to_lowercase();
    let mut results = Vec::new();

    for line in contents.lines().enumerate() {
        if line.1.to_lowercase().contains(&query) {
            results.push((line.0 + 1, line.1));
        }
    }

    results
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_sensitive() {
        let query = "duct";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.
Duct tape.";

        let matcher = build_matcher(query, false, false).unwrap();
        assert_eq!(
            vec![(2, "safe, fast, productive.")],
            search(&matcher, contents)
        );
    }

    #[test]
    fn case_insensitive() {
        let query = "rUsT";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.
Trust me.";

        let matcher = build_matcher(query, false, true).unwrap();
        assert_eq!(
            vec![(1, "Rust:"), (4, "Trust me.")],
            search(&matcher, contents)
        );
    }

    #[test]
    fn regex_digits() {
        let pattern = r"\d+";
        let contents = "\
No numbers here.
Line with 123 numbers.
Another line.";

        let matcher = build_matcher(pattern, true, false).unwrap();
        assert_eq!(
            vec![(2, "Line with 123 numbers.")],
            search(&matcher, contents)
        );
    }

    #[test]
    fn plain_text_with_special_chars() {
        // Without regex::escape, "file.txt" would match "filextxt"
        let query = "file.txt";
        let contents = "\
Open file.txt now.
Open filextxt now.";

        let matcher = build_matcher(query, false, false).unwrap();
        assert_eq!(vec![(1, "Open file.txt now.")], search(&matcher, contents));
    }
}
