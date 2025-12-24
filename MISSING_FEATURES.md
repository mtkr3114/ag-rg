# Missing Features Comparison (vs ripgrep)

The following is a list of key features available in `ripgrep` (rg) that are currently **not implemented** in `ag-rg`.

## Search & Pattern Matching

- [ ] **Multiline Search** (`-U`, `--multiline`): Matching patterns across multiple lines.
- [ ] **PCRE2 Support** (`-P`, `--pcre2`): Using Perl-compatible regular expressions (e.g., lookarounds, backreferences).
- [ ] **File Type Filtering** (`-t`, `--type`): Searching only specific file types (e.g., `rg -t rust`).
- [ ] **Encoding Detection** (`-E`, `--encoding`): Supporting non-UTF8 encodings (e.g., EUC-JP, Shift_JIS).
- [ ] **Replacement** (`-r`, `--replace`): Replacing matched text in output.
- [ ] **Fixed String Optimization** (`--fixed-strings`): While `ag-rg` has `-F`, `ripgrep` has advanced optimizations for huge lists of fixed strings.

## Output & Formatting

- [ ] **JSON Output** (`--json`): outputting results in machine-readable JSON format.
- [ ] **Advanced Color Control** (`--colors`): Customizing colors for matches, line numbers, paths, etc.
- [ ] **Sorting** (`--sort`, `--sortr`): Sorting results by path, modified time, etc.
- [ ] **Context Separator** (`--context-separator`): Customizing the separator between context blocks.
- [ ] **Stats** (`--stats`): displaying search statistics (files scanned, matches found, execution time).
- [ ] **Heading/Vimgrep Mode** (`--heading`, `--vimgrep`, `--no-heading`): Customizing how file paths and matches are grouped/displayed.

## File System & Traversal

- [ ] **Hidden Files** (`--hidden`): Searching hidden files and directories (default in `ripgrep` is to ignore them, but `ag-rg` relies on `ignore` crate defaults which might need explicit config to toggle).
- [ ] **Gitignore Bypass** (`-u`, `-uu`, `-uuu`): Levels of ignoring `.gitignore`, hidden files, and binary files.
- [ ] **Compressed Files** (`-z`, `--search-zip`): Searching within `.zip`, `.gz` etc.
- [ ] **Follow Symlinks** (`-L`, `--follow`): Following symbolic links.
- [ ] **Max Depth** (`--max-depth`): Limiting directory traversal depth.
- [ ] **Binary File Detection** (`--binary`): Explicit control over binary file searching (ripgrep skips binary by default with a heuristic).

## Performance & System

- [ ] **Memory Map Control** (`--mmap`, `--no-mmap`): `ag-rg` uses mmap by default, but `ripgrep` allows toggling it (auto/always/never).
- [ ] **Threads** (`-j`, `--threads`): Explicitly setting the number of threads.
