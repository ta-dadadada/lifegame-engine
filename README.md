# lifegame-engine

Rustで実装した、WebAssembly対応のConway's Game of Lifeエンジンです。
シミュレーションをブラウザから分離して再利用できることを主眼とし、
依存関係を持たないRustコア、薄いWebAssemblyアダプター、Canvas 2Dによる
Web UIの利用例を同じWorkspaceで提供します。

- デモ: [Cell Atlas](https://ta-dadadada.github.io/lifegame-engine/)（Conway）、
  [Rule Lab](https://ta-dadadada.github.io/lifegame-engine/rules.html)（データ駆動ルール）
- 開発者向け資料: [アーキテクチャ](docs/architecture.md)

## 特徴

- Conwayルール（B3/S23）とトーラス境界
- ダブルバッファによる世代更新
- セル操作、盤面置換、世代数・生存セル数の参照API
- データ駆動セルオートマトン（ルール定義と状態をデータとして注入し解釈実行）
- ブラウザAPIに依存しない`life-core`
- `wasm-bindgen`を使用した薄い`life-wasm`アダプター
- npm、JavaScriptフレームワーク、バンドラーを使用しないWeb UI
- Rust、WebAssembly、GitHub Pagesを検証するGitHub Actions

## アーキテクチャ

依存方向は次の二本の並列鎖に限定しています。

```text
web/index.html          web/rules.html
  ↓                       ↓
life-wasm               life-rules-wasm
  ↓                       ↓
life-core               life-rules
```

| コンポーネント | 役割 |
| --- | --- |
| `life-core` | 盤面状態、入力検証、Conwayルール、世代更新 |
| `life-wasm` | JavaScript向けAPI、型変換、エラー変換、メモリ参照 |
| `life-rules` | 状態とルールの注入、条件評価、一括実行、統計算出 |
| `life-rules-wasm` | JSONルール定義の受け取り、履歴と統計のJavaScript公開 |
| `web/` | Canvas描画、入力、再生制御、表示状態 |
| `scripts/` | WebAssemblyと静的サイトのビルド、ローカル配信 |
| `.github/workflows/` | Pull Request検証とGitHub Pagesデプロイ |

詳細な責務、状態の不変条件、変更時の確認事項は
[docs/architecture.md](docs/architecture.md)を参照してください。

## Rustコアの利用

このリポジトリをチェックアウトし、利用側の`Cargo.toml`から`life-core`を
パス依存として参照できます。

```toml
[dependencies]
life-core = { path = "../lifegame-engine/crates/life-core" }
```

```rust
use life_core::Universe;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut universe = Universe::new(5, 5)?;
    universe.set_cell(1, 2, true)?;
    universe.set_cell(2, 2, true)?;
    universe.set_cell(3, 2, true)?;

    universe.tick();

    println!(
        "generation={}, population={}",
        universe.generation(),
        universe.population()
    );
    Ok(())
}
```

## 必要環境

- Rust 1.97.1（`rust-toolchain.toml`により自動選択）
- `wasm32-unknown-unknown`ターゲット
- wasm-pack 0.15.0
- Node.js（WebAssemblyテストを実行する場合）
- Python 3（ローカルWeb UIを配信する場合）

初回のみ、WebAssemblyターゲットとwasm-packを準備します。

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-pack --version '=0.15.0' --locked
```

## ビルドとテスト

Workspace全体をビルドします。

```sh
cargo build --workspace --locked
```

RustとWebAssemblyのテストを実行します。

```sh
cargo test --workspace --locked
wasm-pack test --node crates/life-wasm
wasm-pack test --node crates/life-rules-wasm
```

ベンチマークを実行します。

```sh
cargo bench -p life-core --bench tick
cargo bench -p life-rules --bench run
```

品質チェックを実行します。

```sh
cargo fmt --all -- --check
cargo lint
RUSTDOCFLAGS='-D warnings' cargo doc --workspace --no-deps --locked
```

`cargo lint`は、警告をエラーとして扱うWorkspace全体のClippyチェックです。

## Web UI

ローカルサーバーを起動します。

```sh
./scripts/serve-local.sh
```

ブラウザで`http://127.0.0.1:8000/`を開きます。ポートは引数で変更できます。

```sh
./scripts/serve-local.sh 8080
```

`web/`は2つのexampleページを提供します。Cell Atlas（`index.html`）はConwayルールの
インタラクティブシミュレーション、Rule Lab（`rules.html`）はデータ駆動型ルール定義の
エディタと実行履歴の再生機能です。ローカル配信時は`http://127.0.0.1:8000/rules.html`で
Rule Labにアクセスできます。

配信用の静的サイトだけを生成する場合は、次を実行します。

```sh
./scripts/build-site.sh
```

`web/`の静的ファイルとES Modules向けのWebAssembly生成物は、
Git管理対象外の`dist/`へ集約されます。

## ディレクトリ構成

```text
.
├── crates/
│   ├── life-core/        # Rustドメインロジック
│   ├── life-wasm/        # WebAssembly FFIアダプター
│   ├── life-rules/       # データ駆動セルオートマトンエンジン
│   └── life-rules-wasm/  # WebAssembly FFIアダプター（life-rules向け）
├── docs/                 # 公開する開発者向け技術資料
├── scripts/              # ビルド・ローカル配信スクリプト
├── web/                  # Example Web UI（Cell Atlas、Rule Lab）
└── .github/workflows/    # CIとGitHub Pagesデプロイ
```

## コントリビューション

変更時は、目的に応じて次の文書を参照してください。

- コードエージェント共通の作業規約: [AGENTS.md](AGENTS.md)
- アーキテクチャ、不変条件、変更箇所: [docs/architecture.md](docs/architecture.md)
- Claude Code固有の入口: [CLAUDE.md](CLAUDE.md)

エージェント固有の手順はREADMEへ重複記載せず、利用方法と公開情報は
このREADMEを正とします。

## 配布方針

このリポジトリは、ソースコードとGitHub Pages上のデモを公開します。
各クレートには`publish = false`を設定しており、crates.ioへの公開は行いません。
GitHub ReleasesやGitHub Packages向けの成果物も現時点では提供していません。

## ライセンス

次のいずれかを選択できます。

- [Apache License, Version 2.0](LICENSE-APACHE)
- [MIT License](LICENSE-MIT)

Unless you explicitly state otherwise, any contribution intentionally
submitted for inclusion in the work by you, as defined in the Apache-2.0
license, shall be dual licensed as above, without any additional terms or
conditions.
