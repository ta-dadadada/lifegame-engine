# アーキテクチャ

## 目的

この文書は、`lifegame-engine`を変更する開発者とコードエージェントのための
技術リファレンスである。プロジェクト計画や進捗は扱わず、現在のコードから確認できる
責務、依存方向、状態の不変条件、変更時の確認事項だけを記載する。

## 全体構成

依存方向は次の一方向に限定する。

```text
web/
  ↓
crates/life-wasm/
  ↓
crates/life-core/
```

| 領域 | 主なファイル | 責務 |
| --- | --- | --- |
| Rustコア | `crates/life-core/src/` | 盤面状態、検証、ルール、境界、世代更新 |
| Wasm境界 | `crates/life-wasm/src/lib.rs` | JavaScript向けAPI、型変換、エラー変換 |
| ブラウザUI | `web/` | 初期化、再生制御、入力、Canvas描画 |
| ビルド | `scripts/` | Wasm生成、静的サイト集約、ローカル配信 |
| 自動化 | `.github/workflows/` | Pull Request検証、GitHub Pagesデプロイ |

`life-core`からWasmやブラウザへ依存させない。`life-wasm`へDOM、Canvas、
イベント処理を追加しない。ブラウザ固有の状態は`web/`だけが所有する。

## `life-core`

### 状態と不変条件

`Universe`は盤面の幅、高さ、世代数、現在盤面、次世代盤面を保持する。

- 幅と高さは1以上
- 盤面は最大16,777,216セル
- セル値は`0`（死亡）または`1`（生存）
- セルは行優先で`y * width + x`の位置へ格納
- 現在盤面と次世代盤面の長さは常に`width * height`
- `tick`は次世代を計算してバッファを交換し、世代数を1増やす
- 世代数が`u64::MAX`の場合は飽和する
- `clear`と`replace_cells`は世代数を0へ戻す
- 不正な座標や盤面データを渡した場合、既存状態を変更しない

ルールはConwayのB3/S23、境界はトーラスとして実装している。ルール判定は
`rule.rs`、境界上の座標計算は`boundary.rs`へ分離されている。

### 公開API

`life-core`の公開面は`Universe`と公開エラー型で構成する。

| 種類 | API |
| --- | --- |
| 生成 | `Universe::new` |
| 更新 | `tick` |
| セル操作 | `set_cell`、`toggle_cell` |
| 盤面操作 | `clear`、`replace_cells` |
| 参照 | `cells`、`width`、`height`、`generation`、`population` |

入力検証を別レイヤーへ複製せず、すべて`life-core`へ到達させる。

## `life-wasm`

`life-wasm::Universe`は`life_core::Universe`を内包する薄いFFIアダプターである。
Rust側のsnake_case APIは、必要な箇所だけ`wasm_bindgen`の`js_name`で
camelCaseへ変換する。

| JavaScript API | Rustコアへの委譲 |
| --- | --- |
| `tick()` | `tick` |
| `clear()` | `clear` |
| `setCell(x, y, alive)` | `set_cell` |
| `toggleCell(x, y)` | `toggle_cell` |
| `replaceCells(cells)` | `replace_cells` |
| `width()`、`height()` | 同名の参照API |
| `generation()`、`population()` | 同名の参照API |
| `cellsPtr()`、`cellsLen()` | 現在盤面のポインターと長さ |

Rustの入力エラーは`JsError`へ変換し、JavaScriptでは同期例外として扱う。
JavaScriptからセル配列を直接変更せず、盤面全体の更新には`replaceCells`を使う。

## WebAssemblyメモリと描画

`web/controller.js`は描画のたびに、次の3値から新しい`Uint8Array`ビューを生成する。

- `memory.buffer`
- `universe.cellsPtr()`
- `universe.cellsLen()`

`tick`ではRust側の現在盤面と次世代盤面が交換される。また、WebAssemblyメモリの
拡張で既存ビューが無効になる可能性がある。そのため、ポインターやビューを
ControllerまたはRendererへ保持し続けない。

`web/renderer.js`は受け取ったセル列をCanvas 2Dへ描画するだけで、
Universeを変更しない。

## Web UI

### コンポーネント

| ファイル | 責務 |
| --- | --- |
| `main.js` | Wasm初期化、DOM取得、コンポーネント接続 |
| `controller.js` | 再生状態、更新間隔、Universe操作、表示同期 |
| `renderer.js` | Canvasサイズ設定、セルとグリッドの描画 |
| `coordinates.js` | 画面座標からセル座標への変換 |
| `index.html` | UI構造とアクセシブルなラベル |
| `style.css` | Cell Atlasの外観とレスポンシブ表示 |

### 実行設定

- 盤面: 160 × 100セル
- Canvas内部サイズ: 1280 × 800
- 初期状態: 生存率28%のランダム盤面、停止状態、世代数0
- 更新速度: 1〜30世代/秒、初期値10
- `Step`、`Clear`、`Randomize`は実行時に一時停止
- 再生中のセル編集を許可
- 1フレームで複数世代を処理する追いつき更新は行わない

盤面サイズを変更する場合は、`main.js`の定数だけでなく、`index.html`の説明、
Canvasのラベル、軸表示も同時に更新する。

## 主なデータフロー

### 初期化

1. `main.js`がWasmモジュールを初期化する
2. 160 × 100のUniverseとRendererを生成する
3. Controllerが生存率28%の`Uint8Array`を生成する
4. `replaceCells`で盤面を一括置換する
5. Wasmメモリのセル列をCanvasへ描画する

### 世代更新

1. `requestAnimationFrame`がControllerを呼び出す
2. 設定速度から更新時刻を判定する
3. `Universe.tick()`を1回呼び出す
4. 新しい`Uint8Array`ビューを生成する
5. Canvasと世代数・生存セル数を更新する

### セル編集

1. Canvasのclick座標を`screenToCell`へ渡す
2. 範囲内のセル座標へ変換する
3. `toggleCell`を呼び出す
4. Canvasと生存セル数を更新する

## ビルドとデプロイ

| コマンド | 結果 |
| --- | --- |
| `./scripts/build-web.sh` | `life-wasm`を`dist/wasm/`へ生成 |
| `./scripts/build-site.sh` | `dist/`を再構築し、UIとWasmを集約 |
| `./scripts/serve-local.sh [port]` | サイトを生成してlocalhostで配信 |

`dist/`は生成物であり、Git管理しない。HTML、CSS、JavaScript、Wasmの参照は
GitHub Pagesの`/lifegame-engine/`サブパスで動作するよう相対パスにする。

`.github/workflows/ci.yml`はPull RequestでRust品質ゲート、Wasmテスト、
サイト生成を確認する。`.github/workflows/pages.yml`は`main`へのpushまたは
手動実行で同じ検証を行い、`dist/`をGitHub Pagesへデプロイする。

## 変更箇所の選び方

| 変更内容 | 主な変更先 | 同時に確認するもの |
| --- | --- | --- |
| ライフゲームの状態遷移 | `life-core` | 単体テスト、プロパティテスト |
| 入力検証やエラー | `life-core` | 状態が変更されない異常系テスト |
| JavaScript公開API | `life-wasm` | Wasmテスト、生成された型定義 |
| 再生や操作の挙動 | `web/controller.js` | 表示同期、停止条件、ブラウザ操作 |
| 描画 | `web/renderer.js` | セル配列長、デスクトップとモバイル表示 |
| 座標変換 | `web/coordinates.js` | CanvasのCSS拡縮とスクロール |
| 配信物 | `scripts/` | `dist/`内容、サブパスでの読み込み |
| CI/CD | `.github/workflows/` | ActionのSHA、PRと`main`の権限差 |

## 変更時の検証

最低限、変更した層とその下位層を確認する。

```sh
cargo fmt --all -- --check
cargo build --workspace --locked
cargo test --workspace --locked
cargo clippy --workspace --all-targets -- -D warnings
RUSTDOCFLAGS='-D warnings' cargo doc --workspace --no-deps --locked
wasm-pack test --node crates/life-wasm
./scripts/build-site.sh
```

JavaScriptを変更した場合は次の構文検査も実行する。

```sh
for file in web/*.js; do
  node --check "$file"
done
```

Shellスクリプトを変更した場合はShellCheck、GitHub Actionsを変更した場合は
Actionlintも実行する。UI変更ではキーボード操作、デスクトップ・モバイル表示、
`/lifegame-engine/`サブパスを実ブラウザで確認する。

## 維持する制約

- `life-core`へWasmやブラウザの依存を追加しない
- `life-wasm`へDOM、Canvas、再生状態を追加しない
- JavaScriptからWebAssemblyメモリを直接変更しない
- 描画用のメモリビューを長期間保持しない
- npm、`node_modules`、JavaScriptバンドラーを導入しない
- `dist/`をコミットしない
- crates.ioへの公開を有効化しない

将来crates.io公開を検討する場合は、`publish`の変更だけでなく、各クレートの
成果物へ`LICENSE-MIT`と`LICENSE-APACHE`を同梱する方法、互換性方針、
バージョニング、公開手順を別途設計する。
