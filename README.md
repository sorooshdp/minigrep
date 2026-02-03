# minigrep
command-line search tool written in Rust. An extension of minigrep project implemented in rust book.

## Features

- **Plain text & regex search** (`-e` flag for regex mode)
- **Recursive directory search** (`-r` flag)
- **Case-insensitive matching** (`IGNORE_CASE` environment variable)
- **Line numbers** in results
- **Binary file detection** (automatically skipped)
- **Permission error handling** (gracefully skips inaccessible files)

## Installation

```bash
cargo build --release
```

Executable: `target/release/minigrep.exe`

## Usage

```bash
# Basic search
minigrep "search_term" file.txt

# Recursive directory search
minigrep "search_term" ./src -r

# Regex mode (find lines ending with semicolon)
minigrep -e ";$" ./src -r

# Case-insensitive search
set IGNORE_CASE=1
minigrep "Error" ./logs -r

# Combined flags
minigrep -r -e "\d+" ./src
```
