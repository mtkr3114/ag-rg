use std::fs;
use std::io::{self, Read, IsTerminal};
use std::path::{Path, PathBuf};
use ignore::{WalkBuilder, WalkState};
use crate::config::Config;
use crate::matcher::search;
use crate::printer::Printer;
use std::sync::Arc;

/// 設定に基づいて検索処理を実行する
pub fn run(config: Config) -> Result<(), Box<dyn std::error::Error>> {
    // 印刷用ヘルパーを初期化
    let printer = Arc::new(Printer::new(config.line_number));

    // 検索対象のパスを決定する
    // Pathが未指定(- または None)かつ、標準入力がパイプの場合は標準入力を検索
    let target_path = match &config.path {
        Some(p) => {
            if p.to_str() == Some("-") {
                process_stdin(&config, &printer)?;
                return Ok(());
            }
            p.clone()
        },
        None => {
            if !io::stdin().is_terminal() {
                process_stdin(&config, &printer)?;
                return Ok(());
            } else {
                PathBuf::from(".")
            }
        }
    };

    let config = Arc::new(config);

    // 指定されたパスを起点に、.gitignoreなどを考慮してファイルを再帰的に検索
    // build_parallelを使用し、ignoreクレートの並列処理機構を利用する
    WalkBuilder::new(&target_path)
        .build_parallel()
        .run(|| {
            let config = Arc::clone(&config);
            let printer = Arc::clone(&printer);
            Box::new(move |result| {
                if let Ok(entry) = result {
                    process_entry(entry, &config, &printer);
                }
                WalkState::Continue
            })
        });

    Ok(())
}

/// 標準入力を処理する
fn process_stdin(config: &Config, printer: &Printer) -> Result<(), Box<dyn std::error::Error>> {
    let mut buffer = Vec::new();
    io::stdin().read_to_end(&mut buffer)?;

    // UTF-8検証を省略し、バイト列のまま検索を実行
    let blocks = search(
        &config.pattern, 
        &buffer, 
        config.ignore_case, 
        config.invert_match,
        config.word_match,
        config.literal_search,
        config.before_context, 
        config.after_context
    );
    
    // マッチ結果があれば表示
    if !blocks.is_empty() {
        printer.print(Path::new("(standard input)"), &blocks);
    }

    Ok(())
}

/// 個別のエントリ（ファイル）を処理する
fn process_entry(entry: ignore::DirEntry, config: &Config, printer: &Printer) {
    let path = entry.path();
    if !path.is_file() {
        return;
    }

    let file = match fs::File::open(path) {
        Ok(f) => f,
        Err(_) => return,
    };

    // ファイルサイズが0の場合はmmapできないためスキップ
    let meta = match file.metadata() {
        Ok(m) => m,
        Err(_) => return,
    };
    if meta.len() == 0 {
        return;
    }

    // mmapを使用 (unsafe)
    let mmap = unsafe { 
        match memmap2::MmapOptions::new().map(&file) {
            Ok(m) => m,
            Err(_) => return,
        }
    };

    // バイナリ検出 (先頭8KB)
    if mmap.iter().take(8192).any(|&b| b == 0) {
        return;
    }

    // UTF-8検証を省略し、バイト列のまま検索を実行
    let blocks = search(
        &config.pattern, 
        &mmap, 
        config.ignore_case, 
        config.invert_match,
        config.word_match,
        config.literal_search,
        config.before_context, 
        config.after_context
    );
    
    // マッチ結果があれば表示
    if !blocks.is_empty() {
        printer.print(path, &blocks);
    }
}
