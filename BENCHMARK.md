# Performance Benchmark Report

## Overview
This document outlines the performance comparison between `ag-rg` and `ripgrep` (rg).

**Date**: 2025-12-24
**OS**: Windows

## Test Case 1: Single Large File Search

- **Target**: ~500MB Text File (Generated)
- **Query**: `"SECRET_KEY"` (appearing every 1000 lines)
- **Settings**: Default (checking strictly for speed)

### Results

| Tool | Time | Speedup | Note |
|------|-----:|--------:|------|
| **ag-rg** | **355 ms** | **1.0x** | Optimization: `memmap2` + `regex::bytes` |
| ripgrep | 929 ms | 0.38x | |

> **Analysis**: `ag-rg` achieved significantly higher performance (~2.6x faster) in this specific single-file scenario. This is primarily due to:
> 1.  **Memory Mapping**: Using `memmap2` to avoid user-space buffering.
> 2.  **Byte-based Search**: Skipping strict UTF-8 validation for the entire file, traversing raw bytes instead.

## Test Case 2: Many Small Files (Directory Traversal)

- **Target**: 10,000 Files (100 folders x 100 files, small text)
- **Query**: `"SECRET_KEY"`
- **Settings**: Default

### Results

| Tool | Time | Speedup | Note |
|------|-----:|--------:|------|
| ag-rg | 154 ms | 0.75x | `ignore::WalkBuilder::build_parallel` |
| **ripgrep** | **116 ms** | **1.0x** | Highly optimized parallel walker |

> **Analysis**: `ag-rg` is very close to `ripgrep` (within ~40ms). The slight difference is likely due to `ripgrep`'s extremely optimized custom directory walker and work-stealing scheduler, which beats the standard `ignore` crate implementation slightly in high-churn directory traversal.

---

## Reproduction Steps


You can reproduce these results using the following scripts.

### 1. Data Generator (`src/bin/gen_data.rs`)

Create this file to generate a heavier test load.

```rust
use std::io::{Write, BufWriter};
use std::fs::File;

fn main() {
    let file = File::create("large_test.txt").unwrap();
    let mut writer = BufWriter::new(file);
    let line = "This is a test line with some content to search for. RUST is great.\n";
    let target = "This line contains the SECRET_KEY that we want to find.\n";

    for i in 0..10_000_000 {
        if i % 1000 == 0 {
            writer.write_all(target.as_bytes()).unwrap();
        } else {
            writer.write_all(line.as_bytes()).unwrap();
        }
    }
}
```

### 2. Benchmark Script (`benchmark.ps1`)

```powershell
$ag_rg = ".\target\release\ag-rg.exe"
$rg = "rg.exe"
$target = "large_test.txt"
$query = "SECRET_KEY"

# Ensure release build
cargo build --release

# Generate Data
if (-not (Test-Path $target)) {
    Write-Host "Generating data..."
    cargo run --bin gen_data
}

Write-Host "Benchmarking ag-rg..."
$time1 = Measure-Command { & $ag_rg $query $target }
Write-Host "ag-rg: $($time1.TotalMilliseconds) ms"

Write-Host "Benchmarking ripgrep..."
$time2 = Measure-Command { & $rg $query $target }
Write-Host "rg:    $($time2.TotalMilliseconds) ms"
```
