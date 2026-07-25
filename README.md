# lifegame-engine

Rustで実装する、WebAssembly対応のライフゲームエンジンです。

## 必要環境

- Rust 1.97.1（`rust-toolchain.toml` により自動選択）

## ローカルビルド

```sh
cargo build --workspace
```

## テスト

```sh
cargo test --workspace
```

## 品質チェック

```sh
cargo fmt --all -- --check
cargo lint
```

`cargo lint` は、警告をエラーとして扱うClippyのWorkspace全体チェックです。
