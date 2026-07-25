use std::error::Error;
use std::fmt;

/// 盤面の生成に失敗した理由。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UniverseError {
    /// 幅または高さが0である。
    ZeroDimension {
        /// 指定された幅。
        width: u32,
        /// 指定された高さ。
        height: u32,
    },
    /// 幅と高さの積を実行環境の`usize`で表現できない。
    SizeOverflow {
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

impl fmt::Display for UniverseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroDimension { width, height } => {
                write!(
                    formatter,
                    "universe dimensions must be non-zero (width: {width}, height: {height})"
                )
            }
            Self::SizeOverflow { width, height } => {
                write!(
                    formatter,
                    "universe dimensions overflow the platform size (width: {width}, height: {height})"
                )
            }
            Self::TooManyCells { requested, maximum } => {
                write!(
                    formatter,
                    "universe has too many cells (requested: {requested}, maximum: {maximum})"
                )
            }
        }
    }
}

impl Error for UniverseError {}

/// セル座標が盤面の範囲外であることを表すエラー。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CoordinateError {
    /// 指定座標が盤面の範囲外である。
    OutOfBounds {
        /// 指定されたX座標。
        x: u32,
        /// 指定されたY座標。
        y: u32,
        /// 盤面の幅。
        width: u32,
        /// 盤面の高さ。
        height: u32,
    },
}

impl fmt::Display for CoordinateError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutOfBounds {
                x,
                y,
                width,
                height,
            } => {
                write!(
                    formatter,
                    "cell coordinate is out of bounds (x: {x}, y: {y}, width: {width}, height: {height})"
                )
            }
        }
    }
}

impl Error for CoordinateError {}

/// 盤面を置き換えるセル配列が不正であることを表すエラー。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InvalidCellsError {
    /// セル配列の長さが盤面サイズと一致しない。
    LengthMismatch {
        /// 期待されるセル数。
        expected: usize,
        /// 実際のセル数。
        actual: usize,
    },
    /// セル配列に0または1以外の値が含まれている。
    InvalidValue {
        /// 不正値が格納されている添字。
        index: usize,
        /// 不正なセル値。
        value: u8,
    },
}

impl fmt::Display for InvalidCellsError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LengthMismatch { expected, actual } => {
                write!(
                    formatter,
                    "cell count does not match the universe (expected: {expected}, actual: {actual})"
                )
            }
            Self::InvalidValue { index, value } => {
                write!(
                    formatter,
                    "cell value must be 0 or 1 (index: {index}, value: {value})"
                )
            }
        }
    }
}

impl Error for InvalidCellsError {}
