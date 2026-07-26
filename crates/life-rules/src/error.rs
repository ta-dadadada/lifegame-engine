//! 公開APIが返すエラー型を定義する。

use std::error::Error;
use std::fmt;

/// 状態名がどこから参照されたかを表す。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StateReference {
    /// ルールの対象セルの状態として参照された。
    RuleSubject {
        /// 対象ルールの位置。
        rule_index: usize,
    },
    /// ルールの近傍条件の対象として参照された。
    RuleNeighbor {
        /// 対象ルールの位置。
        rule_index: usize,
    },
    /// ルールの遷移先として参照された。
    RuleTransition {
        /// 対象ルールの位置。
        rule_index: usize,
    },
    /// 既定の遷移先として参照された。
    Default,
}

impl fmt::Display for StateReference {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RuleSubject { rule_index } => {
                write!(formatter, "rule subject at {rule_index}")
            }
            Self::RuleNeighbor { rule_index } => {
                write!(formatter, "rule neighbor at {rule_index}")
            }
            Self::RuleTransition { rule_index } => {
                write!(formatter, "rule transition at {rule_index}")
            }
            Self::Default => write!(formatter, "default state"),
        }
    }
}

/// ルール定義の検証に失敗した理由。
#[derive(Clone, Debug, PartialEq)]
pub enum DefinitionError {
    /// 状態が1つも定義されていない。
    NoStates,
    /// 状態数が許容上限を超えている。
    TooManyStates {
        /// 定義された状態数。
        requested: usize,
        /// 許容される最大状態数。
        maximum: usize,
    },
    /// 同じ状態名が複数回定義されている。
    DuplicateState {
        /// 重複した状態名。
        name: String,
        /// 先に定義された位置。
        first_index: usize,
        /// 重複して定義された位置。
        duplicate_index: usize,
    },
    /// 定義されていない状態名を参照している。
    UnknownState {
        /// 参照された状態名。
        name: String,
        /// 参照元。
        reference: StateReference,
    },
    /// 近傍条件を構文として解釈できない。
    MalformedCondition {
        /// 対象ルールの位置。
        rule_index: usize,
        /// 条件が指定された状態名。
        state: String,
        /// 指定された条件式。
        condition: String,
    },
    /// 近傍条件のカウントが近傍数の範囲外である。
    ConditionOutOfRange {
        /// 対象ルールの位置。
        rule_index: usize,
        /// 条件が指定された状態名。
        state: String,
        /// 指定された条件式。
        condition: String,
    },
    /// 近傍条件の範囲の下限が上限を上回っている。
    InvertedConditionRange {
        /// 対象ルールの位置。
        rule_index: usize,
        /// 条件が指定された状態名。
        state: String,
        /// 指定された条件式。
        condition: String,
    },
    /// 適用確率が0.0以上1.0以下の範囲外である。
    ChanceOutOfRange {
        /// 対象ルールの位置。
        rule_index: usize,
        /// 指定された確率。
        chance: f64,
    },
    /// 盤面の幅または高さが0である。
    ZeroDimension {
        /// 指定された幅。
        width: u32,
        /// 指定された高さ。
        height: u32,
    },
    /// 盤面のセル数が許容上限を超えている。
    TooManyCells {
        /// 要求されたセル数。
        requested: u64,
        /// 許容される最大セル数。
        maximum: u64,
    },
}

impl fmt::Display for DefinitionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoStates => {
                write!(formatter, "definition must declare at least one state")
            }
            Self::TooManyStates { requested, maximum } => {
                write!(
                    formatter,
                    "definition has too many states (requested: {requested}, maximum: {maximum})"
                )
            }
            Self::DuplicateState {
                name,
                first_index,
                duplicate_index,
            } => {
                write!(
                    formatter,
                    "state name is declared more than once (name: {name}, first_index: {first_index}, duplicate_index: {duplicate_index})"
                )
            }
            Self::UnknownState { name, reference } => {
                write!(
                    formatter,
                    "definition references an undefined state (name: {name}, reference: {reference})"
                )
            }
            Self::MalformedCondition {
                rule_index,
                state,
                condition,
            } => {
                write!(
                    formatter,
                    "neighbor condition is malformed (rule_index: {rule_index}, state: {state}, condition: {condition})"
                )
            }
            Self::ConditionOutOfRange {
                rule_index,
                state,
                condition,
            } => {
                write!(
                    formatter,
                    "neighbor condition is out of range (rule_index: {rule_index}, state: {state}, condition: {condition})"
                )
            }
            Self::InvertedConditionRange {
                rule_index,
                state,
                condition,
            } => {
                write!(
                    formatter,
                    "neighbor condition range is inverted (rule_index: {rule_index}, state: {state}, condition: {condition})"
                )
            }
            Self::ChanceOutOfRange { rule_index, chance } => {
                write!(
                    formatter,
                    "chance must be within 0.0 and 1.0 (rule_index: {rule_index}, chance: {chance})"
                )
            }
            Self::ZeroDimension { width, height } => {
                write!(
                    formatter,
                    "board dimensions must be non-zero (width: {width}, height: {height})"
                )
            }
            Self::TooManyCells { requested, maximum } => {
                write!(
                    formatter,
                    "board has too many cells (requested: {requested}, maximum: {maximum})"
                )
            }
        }
    }
}

impl Error for DefinitionError {}

/// ランの実行に失敗した理由。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunError {
    /// 初期配置の長さが盤面サイズと一致しない。
    LengthMismatch {
        /// 期待されるセル数。
        expected: usize,
        /// 実際のセル数。
        actual: usize,
    },
    /// 初期配置に定義されていない状態IDが含まれている。
    UnknownStateId {
        /// 不正値が格納されている添字。
        index: usize,
        /// 不正な状態ID。
        value: u8,
        /// 定義されている状態数。
        state_count: usize,
    },
    /// 世代数が0である。
    ZeroGenerations,
    /// 盤面履歴を実行環境の`usize`で表現できない。
    HistoryOverflow {
        /// 盤面のセル数。
        cells: usize,
        /// 要求された世代数。
        generations: u32,
    },
}

impl fmt::Display for RunError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LengthMismatch { expected, actual } => {
                write!(
                    formatter,
                    "cell count does not match the board (expected: {expected}, actual: {actual})"
                )
            }
            Self::UnknownStateId {
                index,
                value,
                state_count,
            } => {
                write!(
                    formatter,
                    "initial cells contain an undefined state id (index: {index}, value: {value}, state_count: {state_count})"
                )
            }
            Self::ZeroGenerations => {
                write!(formatter, "generations must be greater than zero")
            }
            Self::HistoryOverflow { cells, generations } => {
                write!(
                    formatter,
                    "board history overflows the platform size (cells: {cells}, generations: {generations})"
                )
            }
        }
    }
}

impl Error for RunError {}
