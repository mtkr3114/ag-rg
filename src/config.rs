use clap::Parser;

/// コマンドライン引数を保持する構造体
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
pub struct Config {
    /// 検索対象のパターン (正規表現)
    pub pattern: String,

    /// 検索対象のファイルパスまたはディレクトリパス (未指定かつパイプ入力時は標準入力、それ以外はカレントディレクトリ)
    pub path: Option<std::path::PathBuf>,

    /// 大文字小文字を区別しない
    #[arg(short, long)]
    pub ignore_case: bool,

    /// 行番号を表示する
    #[arg(short = 'n', long)]
    pub line_number: bool,

    /// マッチした行の後ろn行を表示
    #[arg(short = 'A', long, default_value_t = 0)]
    pub after_context: usize,

    /// マッチした行の前n行を表示
    #[arg(short = 'B', long, default_value_t = 0)]
    pub before_context: usize,

    /// マッチした行の前後n行を表示
    #[arg(short = 'C', long, default_value_t = 0)]
    pub context: usize,

    /// マッチしない行を表示する
    #[arg(short = 'v', long)]
    pub invert_match: bool,

    /// 単語境界でマッチを行う
    #[arg(short = 'w', long)]
    pub word_match: bool,

    /// リテラル文字列として検索する
    #[arg(short = 'F', long)]
    pub literal_search: bool,
}

impl Config {
    /// コマンドライン引数を受け取り、Config構造体を生成する
    pub fn build(args: impl Iterator<Item = String>) -> Result<Config, &'static str> {
        // clapのパーサーを使用して引数を解析
        let mut config = Config::try_parse_from(args).map_err(|_| "引数の解析に失敗しました")?;
        
        // -C オプションが指定された場合、それを -A (after) と -B (before) の両方に適用する
        if config.context > 0 {
            config.after_context = config.context;
            config.before_context = config.context;
        }
        
        Ok(config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_args() {
        let args = vec!["program_name".to_string(), "pattern".to_string(), "path".to_string()];
        let config = Config::build(args.into_iter()).expect("failed to parse args");
        assert_eq!(config.pattern, "pattern");
        assert_eq!(config.path.unwrap().to_str().unwrap(), "path");
    }
}
