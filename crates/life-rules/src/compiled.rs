//! 実行用にコンパイルしたルール定義を表す。
//!
//! この層は状態名を`u8`のIDへ解決済みであり、文字列を一切保持しない。
//! 実行中に文字列を扱わないことを型として保証する。

use crate::condition::NeighborCondition;
use crate::rng::Chance;
use crate::statistics::StatisticSet;

/// 実行に必要な情報だけをIDへ解決した定義。
#[derive(Clone, Debug)]
pub(crate) struct CompiledDefinition {
    /// 盤面の幅。
    pub(crate) width: usize,
    /// 盤面の高さ。
    pub(crate) height: usize,
    /// 状態数。
    pub(crate) state_count: usize,
    /// 宣言順に並んだ遷移ルール。
    pub(crate) rules: Vec<CompiledRule>,
    /// どのルールにも一致しない場合の遷移先ID。
    pub(crate) default_state: u8,
    /// 確率付きルールを1件でも含むか。
    ///
    /// 含まない場合、実行は乱数へ一切触れない。
    pub(crate) has_chance: bool,
    /// 算出する統計項目。
    pub(crate) statistics: StatisticSet,
}

/// 実行に必要な情報だけをIDへ解決した1件のルール。
#[derive(Clone, Debug)]
pub(crate) struct CompiledRule {
    /// 対象セルの現在状態ID。`None`はあらゆる状態に一致する。
    pub(crate) state: Option<u8>,
    /// 近傍条件。状態IDと条件の組。
    pub(crate) neighbors: Vec<CompiledNeighbor>,
    /// 遷移先の状態ID。
    pub(crate) become_state: u8,
    /// 適用確率。`None`は常に適用し、乱数を消費しない。
    pub(crate) chance: Option<Chance>,
}

/// 特定の状態の近傍数に対する条件。
#[derive(Clone, Copy, Debug)]
pub(crate) struct CompiledNeighbor {
    /// 数える対象の状態ID。
    pub(crate) state: u8,
    /// 近傍カウントが満たすべき条件。
    pub(crate) condition: NeighborCondition,
}
