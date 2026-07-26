//! JSONで表現されたルール定義を`life-rules`の型へ変換する。
//!
//! JSON側は`id`、`become`、`default`のような利用側にとって自然な名前を使う。
//! `become`と`default`はRustの予約語であるため、この層で読み替える。
//! 近傍条件はJSONではオブジェクトだが、`life-rules`では列として扱う。

use std::collections::BTreeMap;

use life_rules::{
    BoardDefinition, Definition, NeighborRequirement, RuleDefinition, StateDefinition,
    StatisticKind, Transition, When,
};
use serde::Deserialize;

/// 対応する境界条件の名前。
const TOROIDAL: &str = "toroidal";

/// JSONで受け取るルール定義。
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct DefinitionJson {
    board: BoardJson,
    states: Vec<StateJson>,
    #[serde(default)]
    rules: Vec<RuleJson>,
    default: String,
    #[serde(default)]
    statistics: Vec<String>,
}

/// JSONで受け取る盤面の指定。
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct BoardJson {
    width: u32,
    height: u32,
    #[serde(default)]
    boundary: Option<String>,
}

/// JSONで受け取る状態定義。
///
/// `render`は表示のための情報であり、エンジンへは渡さない。
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct StateJson {
    id: String,
    #[serde(default)]
    render: Option<serde_json::Value>,
}

/// JSONで受け取る遷移ルール。
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RuleJson {
    when: WhenJson,
    then: ThenJson,
}

/// JSONで受け取るルールの適用条件。
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct WhenJson {
    #[serde(default)]
    state: Option<String>,
    #[serde(default)]
    neighbors: BTreeMap<String, String>,
}

/// JSONで受け取るルールの適用結果。
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ThenJson {
    #[serde(rename = "become")]
    become_state: String,
    #[serde(default)]
    chance: Option<f64>,
}

impl DefinitionJson {
    /// JSON文字列を解釈する。
    pub(crate) fn parse(source: &str) -> Result<Self, String> {
        serde_json::from_str(source).map_err(|error| format!("invalid definition json: {error}"))
    }

    /// `life-rules`の定義へ変換する。
    pub(crate) fn into_definition(self) -> Result<Definition, String> {
        if let Some(boundary) = self.board.boundary.as_deref()
            && boundary != TOROIDAL
        {
            return Err(format!(
                "unsupported boundary (boundary: {boundary}, supported: {TOROIDAL})"
            ));
        }

        let statistics = self
            .statistics
            .iter()
            .map(|name| parse_statistic(name))
            .collect::<Result<Vec<_>, _>>()?;

        Ok(Definition {
            board: BoardDefinition {
                width: self.board.width,
                height: self.board.height,
            },
            states: self
                .states
                .into_iter()
                .map(|state| StateDefinition { name: state.id })
                .collect(),
            rules: self.rules.into_iter().map(RuleJson::into_rule).collect(),
            default_state: self.default,
            statistics,
        })
    }

    /// 状態ごとの表示情報をJSON配列として返す。
    ///
    /// エンジンは表示を解釈しないため、受け取った内容をそのまま利用側へ返す。
    pub(crate) fn states_json(source: &str) -> Result<String, String> {
        let parsed = Self::parse(source)?;
        let states = parsed
            .states
            .iter()
            .map(|state| {
                serde_json::json!({
                    "id": state.id,
                    "render": state.render.clone().unwrap_or(serde_json::Value::Null),
                })
            })
            .collect::<Vec<_>>();

        serde_json::to_string(&states).map_err(|error| format!("failed to encode states: {error}"))
    }
}

impl RuleJson {
    /// `life-rules`のルールへ変換する。
    fn into_rule(self) -> RuleDefinition {
        RuleDefinition {
            when: When {
                state: self.when.state,
                neighbors: self
                    .when
                    .neighbors
                    .into_iter()
                    .map(|(state, condition)| NeighborRequirement { state, condition })
                    .collect(),
            },
            then: Transition {
                state: self.then.become_state,
                chance: self.then.chance,
            },
        }
    }
}

/// 統計項目の名前を解釈する。
fn parse_statistic(name: &str) -> Result<StatisticKind, String> {
    match name {
        "population_by_state" => Ok(StatisticKind::PopulationByState),
        "population_series" => Ok(StatisticKind::PopulationSeries),
        "peak_population" => Ok(StatisticKind::PeakPopulation),
        "births_total" => Ok(StatisticKind::BirthsTotal),
        "deaths_total" => Ok(StatisticKind::DeathsTotal),
        "stabilized_at" => Ok(StatisticKind::StabilizedAt),
        "cycle_length" => Ok(StatisticKind::CycleLength),
        "largest_cluster" => Ok(StatisticKind::LargestCluster),
        other => Err(format!("unknown statistic (name: {other})")),
    }
}
