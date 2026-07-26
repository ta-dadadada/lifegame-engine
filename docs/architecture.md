# アーキテクチャ

## 目的

この文書は、`lifegame-engine`を変更する開発者とコードエージェントのための
技術リファレンスである。プロジェクト計画や進捗は扱わず、現在のコードから確認できる
責務、依存方向、状態の不変条件、変更時の確認事項だけを記載する。

## 全体構成

依存方向は次の二本の並列鎖に限定する。二本は互いに依存しない。

```text
web/index.html            web/rules.html
  ↓                         ↓
crates/life-wasm/         crates/life-rules-wasm/
  ↓                         ↓
crates/life-core/         crates/life-rules/
```

| 領域 | 主なファイル | 責務 |
| --- | --- | --- |
| Conwayコア | `crates/life-core/src/` | 盤面状態、検証、ルール、境界、世代更新 |
| Conway Wasm境界 | `crates/life-wasm/src/lib.rs` | JavaScript向けAPI、型変換、エラー変換 |
| ルールエンジン | `crates/life-rules/src/` | 状態とルールの解釈、一括実行、統計算出 |
| ルールWasm境界 | `crates/life-rules-wasm/src/` | JSON定義の解釈、履歴と統計の公開 |
| ブラウザUI | `web/` | 初期化、再生制御、入力、Canvas描画 |
| ビルド | `scripts/` | Wasm生成、静的サイト集約、ローカル配信 |
| 自動化 | `.github/workflows/` | Pull Request検証、GitHub Pagesデプロイ |

`life-core`と`life-rules`からWasmやブラウザへ依存させない。
`life-wasm`と`life-rules-wasm`へDOM、Canvas、イベント処理を追加しない。
ブラウザ固有の状態は`web/`だけが所有する。

`life-rules`は`life-core`に依存しない。等価性テストのための開発依存だけを持つ。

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

## `life-rules`

セル状態と遷移ルールを利用側から注入し、解釈して実行するエンジンである。
`life-core`がConwayルールを実装で固定するのに対し、こちらはルールをデータとして受け取る。

### 状態と不変条件

- 状態名は構築時に`u8`のIDへ解決し、実行中は文字列を扱わない
- 状態数は最大16
- 近傍条件は`u16`のビットマスクへ事前コンパイルする
- ルールは宣言順に評価し、最初に一致したものを適用する
- どのルールにも一致しないセルは既定の状態になる
- 適用確率を満たさなかったルールは不成立とし、次のルールの評価へ進む
- 不正な定義は注入時にすべて拒否し、実行時には失敗させない
- 盤面はトーラスとして扱い、近傍は状態別に数える

### ランの実行

`run`は`&self`を取り、エンジン自身を変更しない。
同じ定義、初期配置、世代数、シードからは常に同じ履歴と統計を得る。

N世代を一括で実行し、盤面履歴を`(世代数 + 1) * 幅 * 高さ`の連続した領域として返す。
世代`g`の盤面は`g * 幅 * 高さ`から始まる。履歴自体をダブルバッファとして用いるため、
毎世代の確保と履歴へのコピーはいずれも発生しない。

乱数はセルを行優先で走査する順にのみ消費する。あるセルが乱数を消費するかは、
前世代の盤面とルール定義だけで決まる。確率付きルールを含まない定義では乱数へ触れない。
`rand`の`SmallRng`はポインタ幅で実装が変わり32bitのWebAssemblyで再現しないため、
SplitMix64を`rng.rs`へ自前で実装している。

### 統計

統計は定義で指定された項目だけを算出する。算出はセル走査のループの内側では行わず、
世代の切り替わりごとにまとめて観測する。

誕生数と死亡数は状態ID`0`を空とみなし、`0`との出入りで数える。

## `life-rules-wasm`

`life-rules`をJavaScriptへ公開するアダプターである。
JSONの解釈をこの層に閉じ込め、`life-rules`はJSONを知らない。

| JavaScript API | 内容 |
| --- | --- |
| `new RuleEngine(json)` | JSON定義を検証してエンジンを構築 |
| `run(initial, generations, seed)` | ランを実行し`RunOutcome`を返す |
| `width()`、`height()`、`stateCount()` | 盤面と状態の情報 |
| `stateId(name)`、`stateName(id)` | 状態名と内部IDの相互変換 |
| `statesJson()` | 状態ごとの表示情報 |
| `historyPtr()`、`historyLen()` | 盤面履歴のポインターと長さ |
| `cellsPerGeneration()` | 1世代分のセル数 |
| `statistics()` | 統計のJavaScriptオブジェクト |

JSON側は`id`、`become`、`default`のような名前を使い、この層で読み替える。
未知のキーは拒否する。`board.boundary`は任意で受け付け、`toroidal`以外は拒否する。

状態の表示情報(`render`)はエンジンへ渡さず、この層が保持して利用側へ返す。

統計の変換では、算出対象でない項目はキー自体を作らず、
算出対象で検出されなかった項目は`null`とする。

`RunOutcome`は盤面履歴を所有する。JavaScript側がハンドルを保持する間はポインターが
有効であり続けるため、不要になった時点で`free()`する必要がある。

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

`web/`は2つのexampleページを持つ。両者はファイルを共有せず、`style.css`だけを共有する。

#### Cell Atlas(`index.html`)

Conwayエンジンを1世代ずつ進める従来のページである。

| ファイル | 責務 |
| --- | --- |
| `main.js` | Wasm初期化、DOM取得、コンポーネント接続 |
| `controller.js` | 再生状態、更新間隔、Universe操作、表示同期 |
| `renderer.js` | Canvasサイズ設定、セルとグリッドの描画 |
| `coordinates.js` | 画面座標からセル座標への変換 |
| `index.html` | UI構造とアクセシブルなラベル |

#### Rule Lab(`rules.html`)

ルール定義をJSONで注入し、一括実行した履歴を再生するページである。

| ファイル | 責務 |
| --- | --- |
| `rules-main.js` | Wasm初期化、既定定義の投入、DOM接続 |
| `rules-controller.js` | 定義の注入、ラン実行、履歴の再生、統計表示 |
| `rules-renderer.js` | 状態ごとの色による多状態セルの描画 |
| `rules.html` | UI構造とアクセシブルなラベル |

`style.css`は両ページで共有する。Rule Labのcanvasは盤面比が可変であるため、
`.rules-canvas`で既定の縦横比を打ち消す。

### 実行設定

Cell Atlas:

- 盤面: 160 × 100セル
- Canvas内部サイズ: 1280 × 800
- 初期状態: 生存率28%のランダム盤面、停止状態、世代数0
- 更新速度: 1〜30世代/秒、初期値10
- `Step`、`Clear`、`Randomize`は実行時に一時停止
- 再生中のセル編集を許可
- 1フレームで複数世代を処理する追いつき更新は行わない

盤面サイズを変更する場合は、`main.js`の定数だけでなく、`index.html`の説明、
Canvasのラベル、軸表示も同時に更新する。

Rule Lab:

- 盤面: 定義で指定する。既定は96 × 64セル
- セルの大きさは盤面の幅から算出する
- 初期状態: 生存率30%のランダム盤面
- 再生は毎秒12世代で履歴の添字を進め、末尾に達したら先頭へ戻る
- 再生中にWasmを呼び出さない
- ラン実行中のセル編集は提供しない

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

### ルール定義の注入とランの再生

1. `rules-main.js`がWasmモジュールを初期化し、既定の定義をtextareaへ入れる
2. Controllerが定義から`RuleEngine`の構築を試みる
3. 失敗した場合はエラーを表示し、既存のエンジンと盤面を保持する
4. 成功した場合は直前の`RunOutcome`とエンジンを解放してから差し替える
5. ランダムな初期配置でランを実行し、履歴と統計を受け取る
6. 世代スライダーまたは再生で履歴の添字を進め、都度ビューを生成して描画する

## ビルドとデプロイ

| コマンド | 結果 |
| --- | --- |
| `./scripts/build-web.sh` | `life-wasm`を`dist/wasm/`へ、`life-rules-wasm`を`dist/wasm-rules/`へ生成 |
| `./scripts/build-site.sh` | `dist/`を再構築し、UIとWasmを集約 |
| `./scripts/serve-local.sh [port]` | サイトを生成してlocalhostで配信 |

Wasmの出力先をクレートごとに分けるのは、`wasm-pack`が`package.json`などを
固定名で書き出し、同じ出力先を共有すると互いに上書きするためである。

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
| Conway用のJavaScript公開API | `life-wasm` | Wasmテスト、生成された型定義 |
| ルールの評価や条件の語彙 | `life-rules` | Conway等価性テスト、決定性のテスト |
| ルール定義の検証 | `life-rules` | 注入時に拒否される異常系テスト |
| 統計の算出 | `life-rules` | 統計テスト、ホットループへの影響 |
| ルール定義のJSON形式 | `life-rules-wasm` | Wasmテスト、未知キーと未対応値の拒否 |
| 再生や操作の挙動 | `web/controller.js` | 表示同期、停止条件、ブラウザ操作 |
| ルール注入と履歴再生 | `web/rules-controller.js` | 失敗時に状態を保つこと、`free()`の呼び出し |
| 描画 | `web/renderer.js`、`web/rules-renderer.js` | セル配列長、デスクトップとモバイル表示 |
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
wasm-pack test --node crates/life-rules-wasm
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

- `life-core`と`life-rules`へWasmやブラウザの依存を追加しない
- `life-wasm`と`life-rules-wasm`へDOM、Canvas、再生状態を追加しない
- `life-rules`をJSONやシリアライズ形式に依存させない
- `life-rules`から`life-core`へ依存させない
- `life-rules`へ勝敗、報酬、進行など、ゲーム固有の概念を持ち込まない
- JavaScriptからWebAssemblyメモリを直接変更しない
- 描画用のメモリビューを長期間保持しない
- Wasmの出力先をクレートごとに分ける
- npm、`node_modules`、JavaScriptバンドラーを導入しない
- `dist/`をコミットしない
- crates.ioへの公開を有効化しない

将来crates.io公開を検討する場合は、`publish`の変更だけでなく、各クレートの
成果物へ`LICENSE-MIT`と`LICENSE-APACHE`を同梱する方法、互換性方針、
バージョニング、公開手順を別途設計する。
