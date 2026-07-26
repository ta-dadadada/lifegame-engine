//! 利用側から注入されるルール定義を表す。
//!
//! ここでの状態は利用側が命名した文字列で保持する。
//! 実行に用いる`u8`のIDへの解決は[`crate::Engine`]の構築時に行う。

use crate::statistics::StatisticKind;

/// 注入されるルール定義。
#[derive(Clone, Debug, PartialEq)]
pub struct Definition {
    /// 盤面の指定。
    pub board: BoardDefinition,
    /// 状態定義。宣言順が内部IDの順になる。
    pub states: Vec<StateDefinition>,
    /// 遷移ルール。宣言順が優先順位になる。
    pub rules: Vec<RuleDefinition>,
    /// どのルールにも一致しない場合の遷移先となる状態名。
    pub default_state: String,
    /// 算出する統計項目。指定されたものだけを算出する。
    pub statistics: Vec<StatisticKind>,
}

/// 盤面の寸法。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BoardDefinition {
    /// 盤面の幅。
    pub width: u32,
    /// 盤面の高さ。
    pub height: u32,
}

/// 状態の定義。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StateDefinition {
    /// 状態名。ルール記述から参照される。
    pub name: String,
}

/// 1件の遷移ルール。
#[derive(Clone, Debug, PartialEq)]
pub struct RuleDefinition {
    /// 適用条件。
    pub when: When,
    /// 適用結果。
    pub then: Transition,
}

/// ルールの適用条件。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct When {
    /// 対象セルの現在状態名。`None`はあらゆる状態に一致する。
    pub state: Option<String>,
    /// 状態名と近傍カウント条件の組。すべて満たす場合に一致する。
    pub neighbors: Vec<NeighborRequirement>,
}

/// 特定の状態の近傍数に対する要求。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NeighborRequirement {
    /// 数える対象の状態名。
    pub state: String,
    /// 近傍カウントが満たすべき条件式。
    pub condition: String,
}

/// ルールの適用結果。
#[derive(Clone, Debug, PartialEq)]
pub struct Transition {
    /// 遷移先の状態名。
    pub state: String,
    /// 適用確率。0.0以上1.0以下。`None`は1.0とみなす。
    pub chance: Option<f64>,
}
