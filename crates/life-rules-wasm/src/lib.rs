//! `life-rules`をWebAssembly向けに公開するアダプターを提供する。

#![forbid(unsafe_code)]

mod schema;

use life_rules::{Engine, RunResult, Statistics};
use wasm_bindgen::prelude::*;

use crate::schema::DefinitionJson;

/// JSONで注入されたルール定義を保持し、ランを実行するエンジン。
#[wasm_bindgen]
pub struct RuleEngine {
    inner: Engine,
    states_json: String,
}

#[wasm_bindgen]
impl RuleEngine {
    /// JSON文字列のルール定義からエンジンを構築する。
    #[wasm_bindgen(constructor)]
    pub fn new(definition_json: &str) -> Result<RuleEngine, JsError> {
        let states_json = DefinitionJson::states_json(definition_json).map_err(into_error)?;
        let definition = DefinitionJson::parse(definition_json)
            .and_then(DefinitionJson::into_definition)
            .map_err(into_error)?;
        let inner = Engine::from_definition(&definition)
            .map_err(|error| JsError::new(&error.to_string()))?;

        Ok(RuleEngine { inner, states_json })
    }

    /// 初期配置からN世代を一括で実行する。
    ///
    /// シードは`u64`の全範囲をJavaScriptの`Number`で正確に表現できないため、
    /// 倍精度で受け取って非負の整数へ丸める。
    pub fn run(&self, initial: &[u8], generations: u32, seed: f64) -> Result<RunOutcome, JsError> {
        let rounded = seed.abs().trunc();
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "絶対値と切り捨てにより非負の値へ丸めている"
        )]
        let seed = rounded as u64;

        self.inner
            .run(initial, generations, seed)
            .map(|inner| RunOutcome { inner })
            .map_err(|error| JsError::new(&error.to_string()))
    }

    /// 盤面の幅を返す。
    pub fn width(&self) -> u32 {
        self.inner.width()
    }

    /// 盤面の高さを返す。
    pub fn height(&self) -> u32 {
        self.inner.height()
    }

    /// 状態数を返す。
    #[wasm_bindgen(js_name = stateCount)]
    pub fn state_count(&self) -> usize {
        self.inner.state_count()
    }

    /// 状態名に対応する内部IDを返す。
    #[wasm_bindgen(js_name = stateId)]
    pub fn state_id(&self, name: &str) -> Option<u8> {
        self.inner.state_id(name)
    }

    /// 内部IDに対応する状態名を返す。
    #[wasm_bindgen(js_name = stateName)]
    pub fn state_name(&self, id: u8) -> Option<String> {
        self.inner.state_name(id).map(str::to_owned)
    }

    /// 状態ごとの表示情報をJSON文字列として返す。
    #[wasm_bindgen(js_name = statesJson)]
    pub fn states_json(&self) -> String {
        self.states_json.clone()
    }
}

/// ラン1回分の結果。
///
/// 盤面履歴を所有するため、JavaScript側がこのハンドルを保持する間は
/// [`RunOutcome::history_ptr`]が返すアドレスが有効であり続ける。
#[wasm_bindgen]
pub struct RunOutcome {
    inner: RunResult,
}

#[wasm_bindgen]
impl RunOutcome {
    /// 盤面履歴の先頭ポインターを返す。
    #[wasm_bindgen(js_name = historyPtr)]
    pub fn history_ptr(&self) -> *const u8 {
        self.inner.history().as_ptr()
    }

    /// 盤面履歴の長さを返す。
    #[wasm_bindgen(js_name = historyLen)]
    pub fn history_len(&self) -> usize {
        self.inner.history().len()
    }

    /// 1世代分のセル数を返す。
    ///
    /// 世代`g`の盤面は履歴の`g * この値`から始まる範囲に格納される。
    #[wasm_bindgen(js_name = cellsPerGeneration)]
    pub fn cells_per_generation(&self) -> usize {
        let frames = self.inner.generations() as usize + 1;

        self.inner.history().len() / frames
    }

    /// 実行した世代数を返す。履歴は初期世代を含むため1世代分多い。
    pub fn generations(&self) -> u32 {
        self.inner.generations()
    }

    /// 算出された統計をJavaScriptのオブジェクトとして返す。
    ///
    /// 算出対象でなかった項目はキー自体を持たない。
    /// 算出対象であって検出されなかった項目は`null`になる。
    pub fn statistics(&self) -> Result<JsValue, JsError> {
        let value = statistics_value(self.inner.statistics());
        let encoded = serde_json::to_string(&value)
            .map_err(|error| JsError::new(&format!("failed to encode statistics: {error}")))?;

        js_sys::JSON::parse(&encoded).map_err(|_| JsError::new("failed to build statistics object"))
    }
}

/// 統計をJSONの値へ変換する。
fn statistics_value(statistics: &Statistics) -> serde_json::Value {
    let mut map = serde_json::Map::new();

    if let Some(counts) = statistics.population_by_state() {
        map.insert("population_by_state".to_owned(), counts.into());
    }

    if let Some(series) = statistics.population_series() {
        map.insert(
            "population_series".to_owned(),
            serde_json::json!({
                "state_count": series.state_count(),
                "generation_count": series.generation_count(),
                "counts": series.counts(),
            }),
        );
    }

    if let Some(peak) = statistics.peak_population() {
        map.insert(
            "peak_population".to_owned(),
            serde_json::json!({
                "population": peak.population,
                "generation": peak.generation,
            }),
        );
    }

    if let Some(births) = statistics.births_total() {
        map.insert("births_total".to_owned(), births.into());
    }

    if let Some(deaths) = statistics.deaths_total() {
        map.insert("deaths_total".to_owned(), deaths.into());
    }

    if let Some(stabilized) = statistics.stabilized_at() {
        map.insert("stabilized_at".to_owned(), optional_number(stabilized));
    }

    if let Some(cycle) = statistics.cycle_length() {
        map.insert("cycle_length".to_owned(), optional_number(cycle));
    }

    if let Some(cluster) = statistics.largest_cluster() {
        map.insert("largest_cluster".to_owned(), cluster.into());
    }

    serde_json::Value::Object(map)
}

/// 検出されなかった値を`null`として表現する。
fn optional_number(value: Option<u32>) -> serde_json::Value {
    value.map_or(serde_json::Value::Null, Into::into)
}

/// 変換層の失敗を[`JsError`]へ変換する。
fn into_error(message: String) -> JsError {
    JsError::new(&message)
}
