# lifegame-engine

Rustで実装する、WebAssembly対応のライフゲームエンジンです。

## 必要環境

- Rust 1.97.1（`rust-toolchain.toml` により自動選択）
- `wasm32-unknown-unknown` ターゲット
- wasm-pack 0.15.0
- Node.js（WebAssemblyテストを実行する場合）
- Python 3（ローカルWeb UIを配信する場合）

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

## Web UI

```sh
./scripts/serve-local.sh
```

`http://127.0.0.1:8000/`をブラウザで開きます。ポートを変更する場合は、
引数で指定します。

```sh
./scripts/serve-local.sh 8080
```

配信用の静的サイトだけを生成する場合は、次を実行します。

```sh
./scripts/build-site.sh
```

`web/`の静的ファイルとES Modules向けのWebAssembly生成物は、
`dist/`へ集約されます。

## 品質チェック

```sh
cargo fmt --all -- --check
cargo lint
```

`cargo lint` は、警告をエラーとして扱うClippyのWorkspace全体チェックです。
