# lifegame-engine

Rustで実装する、WebAssembly対応のライフゲームエンジンです。

## 必要環境

- Rust 1.97.1（`rust-toolchain.toml` により自動選択）
- `wasm32-unknown-unknown` ターゲット
- wasm-pack 0.15.0
- Node.js（WebAssemblyテストを実行する場合）

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-pack --version '=0.15.0' --locked
```

## ローカルビルド

```sh
cargo build --workspace
```

## テスト

```sh
cargo test --workspace
wasm-pack test --node crates/life-wasm
```

## WebAssemblyビルド

```sh
./scripts/build-web.sh
```

ES Modules向けの生成物は`dist/wasm/`へ出力されます。

## 品質チェック

```sh
cargo fmt --all -- --check
cargo lint
```

`cargo lint` は、警告をエラーとして扱うClippyのWorkspace全体チェックです。
