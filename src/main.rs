use std::env;
use std::process;
use ag_rg::Config;

fn main() {
    // コマンドライン引数を解析して設定を構築する
    let config = Config::build(env::args()).unwrap_or_else(|err| {
        eprintln!("引数の解析中に問題が発生しました: {err}");
        process::exit(1);
    });

    // 検索処理を実行する
    if let Err(e) = ag_rg::run(config) {
        eprintln!("アプリケーションエラー: {e}");
        process::exit(1);
    }
}
