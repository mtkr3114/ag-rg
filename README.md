# ag-rg

`ag-rg` is a high-performance command-line search tool written in Rust. It is designed to be a faster alternative to standard grep tools for specific use cases, leveraging memory mapping and optimized regular expressions.

[日本語版 (Japanese)](./README_JP.md)

## Features

- **High Speed**: Utilizes `memmap2` for efficient file reading and `regex` for fast pattern matching.
- **Memory Efficient**: Avoids unnecessary user-space buffering by mapping files directly into memory.
- **Developer Friendly**: Supports common flags found in tools like `ripgrep` or `grep`.
- **Cross-Platform**: Runs on Windows, Linux, and macOS.

## Installation

### From Source

Ensure you have Rust installed.

```bash
git clone https://github.com/yourusername/ag-rg.git
cd ag-rg
cargo build --release
```

The binary will be available at `./target/release/ag-rg`.

## Usage

```bash
ag-rg [OPTIONS] <PATTERN> <PATH>
```

### Arguments

- `<PATTERN>`: The regular expression or string to search for.
- `<PATH>`: The file or directory to search.

### Options

| Short | Long | Description |
|-------|------|-------------|
| `-i` | `--ignore-case` | Perform case-insensitive matching. |
| `-n` | `--line-number` | Print line numbers for each match. |
| `-A <N>` | `--after-context <N>` | Print `<N>` lines after each match. |
| `-B <N>` | `--before-context <N>` | Print `<N>` lines before each match. |
| `-C <N>` | `--context <N>` | Print `<N>` lines before and after each match. |
| `-v` | `--invert-match` | Select non-matching lines. |
| `-w` | `--word-match` | Search for whole words only. |
| `-F` | `--literal-search` | Treat the pattern as a literal string instead of a regex. |

### Examples

Search for "error" in a log file:
```bash
ag-rg "error" app.log
```

Search recursively in the current directory, ignoring case:
```bash
ag-rg -i "TODO" .
```

Search for a literal string with line numbers:
```bash
ag-rg -n -F "impl Config" src/
```

## Benchmarks

`ag-rg` has been benchmarked against `ripgrep`.

- **Single Large File**: `ag-rg` can be up to **2.6x faster** than `ripgrep` due to memory mapping optimizations.
- **Directory Traversal**: Performance is comparable to `ripgrep` for recursive searches.

See [BENCHMARK.md](./BENCHMARK.md) for full details.

## License

MIT
