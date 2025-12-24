use std::io::{self, Write};
use crate::matcher::ContextLine;
use colored::*;
use std::path::Path;

/// 結果を出力するための構造体
pub struct Printer {
    pub line_number: bool,
}

impl Printer {
    pub fn new(line_number: bool) -> Self {
        Self { line_number }
    }

    /// マッチしたブロックのリストを出力する
    pub fn print(&self, path: &Path, blocks: &[Vec<ContextLine>]) {
        // 標準出力をロックして、他スレッドの出力と混ざらないようにする
        let stdout = io::stdout();
        let mut handle = stdout.lock();

        for (i, block) in blocks.iter().enumerate() {
            if i > 0 {
                writeln!(handle, "--").unwrap();
            }
            for line in block {
                self.print_line(&mut handle, path, line);
            }
        }
    }

    /// 1行分の情報をフォーマットして出力する
    fn print_line(&self, writer: &mut impl Write, path: &Path, line: &ContextLine) {
        // マッチ行は ":", コンテキスト行は "-" を区切り文字とする
        let sep = if line.is_match { ":" } else { "-" };
        let path_str = path.display().to_string().magenta();
        
        if self.line_number {
            let line_num = line.line_num.to_string().green();
            writeln!(writer, "{}:{}{}{}", path_str, line_num, sep, line.content).unwrap();
        } else {
            writeln!(writer, "{}{}{}", path_str, sep, line.content).unwrap();
        }
    }
}
