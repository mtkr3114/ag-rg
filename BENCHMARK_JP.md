# パフォーマンスベンチマークレポート

## 概要
本ドキュメントでは `ag-rg` と `ripgrep` (rg) のパフォーマンス比較について記述します。

**実施日**: 2025-12-24
**OS**: Windows

## テストケース 1: 単一巨大ファイル検索

- **対象**: 約500MB テキストファイル (自動生成)
- **クエリ**: `"SECRET_KEY"` (1000行ごとに出現)
- **設定**: デフォルト (速度計測のためオプションなし)

### 結果

| ツール | 時間 | 速度比 | 備考 |
|------|-----:|--------:|------|
| **ag-rg** | **355 ms** | **1.0x** | 最適化: `memmap2` + `regex::bytes` |
| ripgrep | 929 ms | 0.38x | |

> **分析**: この特定の単一ファイルシナリオにおいて、`ag-rg` は大幅に高いパフォーマンス（約2.6倍高速）を達成しました。主な要因は以下の通りです：
> 1.  **メモリマッピング**: `memmap2` を使用してユーザ空間でのバッファリングを回避。
> 2.  **バイトベース検索**: ファイル全体のUTF-8検証をスキップし、生のバイト列として走査。

## テストケース 2: 大量の小ファイル (ディレクトリトラバーサル)

- **対象**: 10,000 ファイル (100フォルダ x 100ファイル, 小さなテキスト)
- **クエリ**: `"SECRET_KEY"`
- **設定**: デフォルト

### 結果

| ツール | 時間 | 速度比 | 備考 |
|------|-----:|--------:|------|
| ag-rg | 154 ms | 0.75x | `ignore::WalkBuilder::build_parallel` |
| **ripgrep** | **116 ms** | **1.0x** | 高度に最適化された並列ウォーカー |

> **分析**: `ag-rg` は `ripgrep` にかなり肉薄しています（差は約40ms）。わずかな差は、`ripgrep` が持つ独自の最適化されたディレクトリウォーカーとワークスティーリングスケジューラによるもので、標準の `ignore` クレート実装をわずかに上回っています。

---

## 再現手順

以下のスクリプトを使用して結果を再現できます。

### 1. データ生成スクリプト (`src/bin/gen_data.rs`)

負荷テスト用の巨大ファイルを生成するために作成します。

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

### 2. ベンチマークスクリプト (`benchmark.ps1`)

```powershell
$ag_rg = ".\target\release\ag-rg.exe"
$rg = "rg.exe"
$target = "large_test.txt"
$query = "SECRET_KEY"

# リリースビルドを確認
cargo build --release

# データ生成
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
