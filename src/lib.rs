//! ag-rg ライブラリクレート
//!
//! このライブラリは、grepのようなファイル検索ツールのコアロジックを提供します。
//! 設定 (`Config`)、検索ロジック (`matcher`)、実行制御 (`runner`)、出力 (`printer`) の
//! モジュールで構成されています。

pub mod config;
pub mod matcher;
pub mod printer;
pub mod runner;

pub use config::Config;
pub use runner::run;





