use regex::bytes::{Regex, RegexBuilder};
use regex::escape;
use colored::*;
use memchr::memmem;

/// マッチ結果とコンテキスト情報を保持する構造体
#[derive(Debug, PartialEq)]
pub struct ContextLine {
    /// 行番号 (1-based)
    pub line_num: usize,
    /// 行の内容 (UTF-8 lossy conversion applied)
    pub content: String,
    /// マッチした行かどうか
    pub is_match: bool,
}

/// 正規表現検索を実行し、コンテキストを含む行データを返す
pub fn search(query: &str, contents: &[u8], ignore_case: bool, invert_match: bool, word_match: bool, literal_search: bool, before: usize, after: usize) -> Vec<Vec<ContextLine>> {
    let lines: Vec<&[u8]> = contents.split(|&b| b == b'\n').collect();
    let matching_indices;
    let re_for_highlight;

    // 最適化: Literal Search かつ単純な条件の場合は memchr を使用
    if literal_search && !ignore_case && !word_match {
        let finder = memmem::Finder::new(query);
        matching_indices = find_matching_indices_memchr(&finder, &lines, invert_match);
        
        // ハイライト用にRegexを構築 (マッチがあった場合のみ)
        if !matching_indices.is_empty() && !invert_match {
            let pattern = escape(query);
            re_for_highlight = Some(RegexBuilder::new(&pattern).build().unwrap());
        } else {
            re_for_highlight = None;
        }
    } else {
        // 通常の正規表現検索
        let mut pattern = if literal_search {
            escape(query)
        } else {
            query.to_string()
        };

        if word_match {
            pattern = format!(r"\b{}\b", pattern);
        }

        let re = RegexBuilder::new(&pattern)
            .case_insensitive(ignore_case)
            .build()
            .unwrap();
        
        matching_indices = find_matching_indices(&re, &lines, invert_match);
        re_for_highlight = Some(re);
    }

    if matching_indices.is_empty() {
        return Vec::new();
    }

    // マッチ箇所とコンテキスト（前後行）の区間を計算・マージする
    let intervals = merge_intervals(&matching_indices, before, after, lines.len());
    let mut blocks = Vec::new();

    for (start, end) in intervals {
        let mut block = Vec::new();
        for i in start..end {
            let line_bytes = lines[i];
            let is_match = matching_indices.contains(&i);
            
            // invert_match の場合はハイライトしない
            let content = if is_match && !invert_match {
                if let Some(ref re) = re_for_highlight {
                    highlight_match(line_bytes, re)
                } else {
                     // Should not be reached if logic is correct, but safe fallback
                     let s = String::from_utf8_lossy(line_bytes).to_string();
                     if s.ends_with('\r') { s[..s.len()-1].to_string() } else { s }
                }
            } else {
                // そのままUTF-8変換 (lossy)
                let s = String::from_utf8_lossy(line_bytes).to_string();
                if s.ends_with('\r') { s[..s.len()-1].to_string() } else { s }
            };
            
            block.push(ContextLine {
                line_num: i + 1,
                content,
                is_match
            });
        }
        blocks.push(block);
    }
    
    blocks
}

/// マッチする行番号のリストを返す (Regex使用: 正規表現検索)
fn find_matching_indices(re: &Regex, lines: &[&[u8]], invert_match: bool) -> Vec<usize> {
    lines.iter()
        .enumerate()
        .filter(|(_, line)| {
            let matched = re.is_match(*line);
            if invert_match {
                !matched
            } else {
                matched
            }
        })
        .map(|(i, _)| i)
        .collect()
}

/// マッチする行番号のリストを返す (memchr使用: 高速な単純バイト検索)
fn find_matching_indices_memchr(finder: &memmem::Finder, lines: &[&[u8]], invert_match: bool) -> Vec<usize> {
    lines.iter()
        .enumerate()
        .filter(|(_, line)| {
            let matched = finder.find(*line).is_some();
            if invert_match {
                !matched
            } else {
                matched
            }
        })
        .map(|(i, _)| i)
        .collect()
}

/// 重複するコンテキスト範囲をマージして整理された区間リストを返す
fn merge_intervals(indices: &[usize], before: usize, after: usize, limit: usize) -> Vec<(usize, usize)> {
    let mut intervals: Vec<(usize, usize)> = Vec::new();
    for &idx in indices {
        let start = idx.saturating_sub(before);
        let end = (idx + after + 1).min(limit);
        
        if let Some(last) = intervals.last_mut() {
            if start <= last.1 { // Overlap or adjacent
                last.1 = last.1.max(end);
            } else {
                intervals.push((start, end));
            }
        } else {
            intervals.push((start, end));
        }
    }
    intervals
}

/// マッチ箇所を赤色でハイライトした文字列を返す
fn highlight_match(line: &[u8], re: &Regex) -> String {
    // 簡易的な実装: マッチした部分を赤色にする
    // ANSIエスケープコードを直接埋め込むのはバイト列操作が複雑になるため、
    // ここでは単純に String::from_utf8_lossy で文字列化してから、colored クレートの機能を使って置換する
    // ただし、バイト単位のオフセットがずれる可能性があるため、本来はバイトアレイのまま処理すべきだが、
    // エラーの原因特定のため一旦文字列ベースのアプローチに戻して検証する。 -> いや、要件はByte-based search。

    // Try explicit strings for ANSI codes
    let red_prefix = "\x1b[31m";
    let red_suffix = "\x1b[0m";

    let mut last_match = 0;
    let mut highlighted = Vec::new();

    for cap in re.captures_iter(line) {
        let m = cap.get(0).unwrap();
        highlighted.extend_from_slice(&line[last_match..m.start()]);
        
        highlighted.extend_from_slice(red_prefix.as_bytes());
        highlighted.extend_from_slice(m.as_bytes());
        highlighted.extend_from_slice(red_suffix.as_bytes());
        
        last_match = m.end();
    }
    highlighted.extend_from_slice(&line[last_match..]);

    let s = String::from_utf8_lossy(&highlighted).to_string();
    if s.ends_with('\r') { s[..s.len()-1].to_string() } else { s }
}

#[cfg(test)]
mod tests {
    use super::*;
    // use regex::bytes::Regex; // Already imported in super

    #[test]
    fn search_one_result() {
        colored::control::set_override(true);
        let query = "duct";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.";
        let contents_bytes = contents.as_bytes();

        let blocks = search(query, contents_bytes, false, false, false, false, 0, 0);
        assert_eq!(blocks.len(), 1);
        let block = &blocks[0];
        assert_eq!(block.len(), 1);
        
        let line = &block[0];
        assert_eq!(line.line_num, 2);
        assert!(line.is_match);
        
        let re = regex::Regex::new(r"\x1b\[[0-9;]*m").unwrap();
        let stripped = re.replace_all(&line.content, "");
        assert_eq!(stripped, "safe, fast, productive.");
        assert_ne!(line.content, "safe, fast, productive.");
    }

    #[test]
    fn search_with_context() {
        colored::control::set_override(true);
        let query = "duct";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.";
        let contents_bytes = contents.as_bytes();

        // Before=1, After=1. Should start at line 1 and end at line 3.
        let blocks = search(query, contents_bytes, false, false, false, false, 1, 1);
        assert_eq!(blocks.len(), 1);
        let block = &blocks[0];
        assert_eq!(block.len(), 3);
        
        assert_eq!(block[0].line_num, 1);
        assert_eq!(block[0].content, "Rust:");
        assert!(!block[0].is_match);

        assert_eq!(block[1].line_num, 2);
        assert!(block[1].is_match);

        assert_eq!(block[2].line_num, 3);
        assert_eq!(block[2].content, "Pick three.");
        assert!(!block[2].is_match);
    }

    #[test]
    fn case_insensitive() {
        colored::control::set_override(true);
        let query = "rUsT";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.
Trust me.";
        let contents_bytes = contents.as_bytes();

        let blocks = search(query, contents_bytes, true, false, false, false, 0, 0);
        assert_eq!(blocks.len(), 2);
        
        let block1 = &blocks[0];
        assert_eq!(block1[0].line_num, 1);
        assert!(block1[0].is_match);

        let block2 = &blocks[1];
        assert_eq!(block2[0].line_num, 4);
        assert!(block2[0].is_match);
    }

    #[test]
    fn invert_match() {
        colored::control::set_override(true);
        let query = "duct";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.";
        let contents_bytes = contents.as_bytes();

        // "duct" にマッチしない行は 1行目と3行目
        let blocks = search(query, contents_bytes, false, true, false, false, 0, 0);
        assert_eq!(blocks.len(), 2);
        
        let block1 = &blocks[0];
        assert_eq!(block1[0].line_num, 1);
        assert_eq!(block1[0].content, "Rust:");
        assert!(block1[0].is_match); // Inverted match なので is_match は true

        let block2 = &blocks[1];
        assert_eq!(block2[0].line_num, 3);
        assert_eq!(block2[0].content, "Pick three.");
        assert!(block2[0].is_match);
    }

    #[test]
    fn word_match() {
        colored::control::set_override(true);
        let query = "fast";
        let contents = "\
safe, fast, productive.
breakfast is fast.";
        let contents_bytes = contents.as_bytes();

        let blocks = search(query, contents_bytes, false, false, true, false, 0, 0);
        assert_eq!(blocks.len(), 1);
        
        let block = &blocks[0];
        assert_eq!(block.len(), 2);

        // 1行目の "fast"
        assert_eq!(block[0].line_num, 1);
        assert!(block[0].is_match);

        // 2行目の "fast"
        assert_eq!(block[1].line_num, 2);
        assert!(block[1].is_match);
    }

    #[test]
    fn word_match_excludes_partial() {
        colored::control::set_override(true);
        let query = "fast";
        let contents = "breakfast";
        let contents_bytes = contents.as_bytes();
        
        let blocks = search(query, contents_bytes, false, false, true, false, 0, 0);
        assert_eq!(blocks.len(), 0);
    }

    #[test]
    fn literal_search() {
        colored::control::set_override(true);
        let query = "a+b"; 
        let contents = "\
aab
a+b
acb";
        let contents_bytes = contents.as_bytes();

        // literal_search = true
        let blocks = search(query, contents_bytes, false, false, false, true, 0, 0);
        assert_eq!(blocks.len(), 1);
        let block = &blocks[0];
        assert_eq!(block.len(), 1);
        
        assert_eq!(block[0].line_num, 2); 
        assert!(block[0].is_match);

        // literal_search = false (regex mode)
        let blocks_re = search(query, contents_bytes, false, false, false, false, 0, 0);
        assert_eq!(blocks_re.len(), 1); 
        assert_eq!(blocks_re[0].len(), 1);
        assert_eq!(blocks_re[0][0].line_num, 1); // "aab"
    }
}
