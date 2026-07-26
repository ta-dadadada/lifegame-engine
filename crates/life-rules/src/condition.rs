//! 近傍カウントに対する条件を表す。

/// ムーア近傍のセル数。近傍カウントが取りうる最大値でもある。
pub(crate) const MAX_NEIGHBORS: u8 = 8;

/// 近傍カウントに対する条件を事前コンパイルした表現。
///
/// 近傍は8個であるため、0から8までの各カウントに対する真偽を
/// `u16`のビットマスクとして保持する。判定はシフトとANDだけで済む。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct NeighborCondition {
    accepted: u16,
}

/// 近傍条件の解釈に失敗した理由。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ConditionSyntax {
    /// 構文として解釈できない。
    Malformed,
    /// カウントが0から8の範囲外である。
    OutOfRange,
    /// 範囲の下限が上限を上回る。
    InvertedRange,
}

impl NeighborCondition {
    /// 下限から上限までを受理するビットマスクを組み立てる。
    ///
    /// 範囲の両端はいずれも受理対象に含む。
    fn from_range(lower: u8, upper: u8) -> Self {
        let mut accepted = 0u16;
        for count in lower..=upper {
            accepted |= 1u16 << count;
        }

        Self { accepted }
    }

    /// 文字列から近傍条件を構文解析する。
    ///
    /// `"3"`はちょうど3、`"2..3"`は2以上3以下、`">=1"`は1以上、
    /// `"<=4"`は4以下を表す。範囲の両端はいずれも条件に含む。
    ///
    /// # Errors
    ///
    /// 構文として解釈できない場合、カウントが0から8の範囲外の場合、
    /// または範囲の下限が上限を上回る場合に[`ConditionSyntax`]を返す。
    pub(crate) fn parse(source: &str) -> Result<Self, ConditionSyntax> {
        let source = source.trim();

        if let Some(rest) = source.strip_prefix(">=") {
            return Ok(Self::from_range(parse_count(rest)?, MAX_NEIGHBORS));
        }

        if let Some(rest) = source.strip_prefix("<=") {
            return Ok(Self::from_range(0, parse_count(rest)?));
        }

        if let Some((lower, upper)) = source.split_once("..") {
            let lower = parse_count(lower)?;
            let upper = parse_count(upper)?;

            if lower > upper {
                return Err(ConditionSyntax::InvertedRange);
            }

            return Ok(Self::from_range(lower, upper));
        }

        let count = parse_count(source)?;
        Ok(Self::from_range(count, count))
    }

    /// カウントが条件を満たすかを返す。
    ///
    /// 近傍数を超えるカウントは条件を満たさないものとして扱う。
    pub(crate) const fn matches(self, count: u8) -> bool {
        count <= MAX_NEIGHBORS && self.accepted & (1u16 << count) != 0
    }
}

/// カウントを表す数字列を解釈する。
///
/// 前後の空白は許容し、0から8の範囲外は範囲外として扱う。
fn parse_count(source: &str) -> Result<u8, ConditionSyntax> {
    let count: u8 = source
        .trim()
        .parse()
        .map_err(|_| ConditionSyntax::Malformed)?;

    if count > MAX_NEIGHBORS {
        return Err(ConditionSyntax::OutOfRange);
    }

    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::{ConditionSyntax, NeighborCondition};

    #[test]
    fn exact_condition_matches_only_that_count() {
        let cond = NeighborCondition::parse("3").expect("should parse");

        for count in 0..=8 {
            assert_eq!(cond.matches(count), count == 3);
        }
    }

    #[test]
    fn range_condition_matches_counts_in_bounds() {
        let cond = NeighborCondition::parse("2..3").expect("should parse");

        for count in 0..=8 {
            assert_eq!(cond.matches(count), count == 2 || count == 3);
        }
    }

    #[test]
    fn at_least_condition_matches_counts_at_or_above() {
        let cond = NeighborCondition::parse(">=1").expect("should parse");

        for count in 0..=8 {
            assert_eq!(cond.matches(count), count >= 1);
        }
    }

    #[test]
    fn at_most_condition_matches_counts_at_or_below() {
        let cond = NeighborCondition::parse("<=4").expect("should parse");

        for count in 0..=8 {
            assert_eq!(cond.matches(count), count <= 4);
        }
    }

    #[test]
    fn whitespace_is_trimmed_from_input() {
        let trimmed = NeighborCondition::parse("3").expect("should parse");
        let with_spaces = NeighborCondition::parse(" 3 ").expect("should parse");

        assert_eq!(trimmed, with_spaces);
    }

    #[test]
    fn whitespace_inside_range_is_trimmed() {
        let compact = NeighborCondition::parse("2..3").expect("should parse");
        let spaced = NeighborCondition::parse(" 2 .. 3 ").expect("should parse");

        assert_eq!(compact, spaced);
    }

    #[test]
    fn boundary_zero_parses() {
        let cond = NeighborCondition::parse("0").expect("should parse");
        assert!(cond.matches(0));
        assert!(!cond.matches(1));
    }

    #[test]
    fn boundary_eight_parses() {
        let cond = NeighborCondition::parse("8").expect("should parse");
        assert!(!cond.matches(7));
        assert!(cond.matches(8));
    }

    #[test]
    fn boundary_range_zero_to_eight_parses() {
        let cond = NeighborCondition::parse("0..8").expect("should parse");

        for count in 0..=8 {
            assert!(cond.matches(count));
        }
    }

    #[test]
    fn boundary_at_least_zero_parses() {
        let cond = NeighborCondition::parse(">=0").expect("should parse");

        for count in 0..=8 {
            assert!(cond.matches(count));
        }
    }

    #[test]
    fn boundary_at_most_eight_parses() {
        let cond = NeighborCondition::parse("<=8").expect("should parse");

        for count in 0..=8 {
            assert!(cond.matches(count));
        }
    }

    #[test]
    fn matches_returns_false_for_count_above_eight() {
        let cond = NeighborCondition::parse("3").expect("should parse");

        assert!(!cond.matches(9));
        assert!(!cond.matches(255));
    }

    #[test]
    fn empty_string_is_malformed() {
        assert_eq!(
            NeighborCondition::parse(""),
            Err(ConditionSyntax::Malformed)
        );
    }

    #[test]
    fn non_numeric_input_is_malformed() {
        assert_eq!(
            NeighborCondition::parse("abc"),
            Err(ConditionSyntax::Malformed)
        );
    }

    #[test]
    fn hyphen_range_syntax_is_malformed() {
        assert_eq!(
            NeighborCondition::parse("2-3"),
            Err(ConditionSyntax::Malformed)
        );
    }

    #[test]
    fn greater_than_without_equals_is_malformed() {
        assert_eq!(
            NeighborCondition::parse(">3"),
            Err(ConditionSyntax::Malformed)
        );
    }

    #[test]
    fn less_than_without_equals_is_malformed() {
        assert_eq!(
            NeighborCondition::parse("<3"),
            Err(ConditionSyntax::Malformed)
        );
    }

    #[test]
    fn equals_prefix_is_malformed() {
        assert_eq!(
            NeighborCondition::parse("=3"),
            Err(ConditionSyntax::Malformed)
        );
    }

    #[test]
    fn not_equals_is_malformed() {
        assert_eq!(
            NeighborCondition::parse("!=3"),
            Err(ConditionSyntax::Malformed)
        );
    }

    #[test]
    fn multiple_dots_is_malformed() {
        assert_eq!(
            NeighborCondition::parse("2..3..4"),
            Err(ConditionSyntax::Malformed)
        );
    }

    #[test]
    fn negative_number_is_malformed() {
        assert_eq!(
            NeighborCondition::parse("-1"),
            Err(ConditionSyntax::Malformed)
        );
    }

    #[test]
    fn float_is_malformed() {
        assert_eq!(
            NeighborCondition::parse("3.5"),
            Err(ConditionSyntax::Malformed)
        );
    }

    #[test]
    fn empty_range_lower_is_malformed() {
        assert_eq!(
            NeighborCondition::parse("..3"),
            Err(ConditionSyntax::Malformed)
        );
    }

    #[test]
    fn empty_range_upper_is_malformed() {
        assert_eq!(
            NeighborCondition::parse("2.."),
            Err(ConditionSyntax::Malformed)
        );
    }

    #[test]
    fn only_dots_is_malformed() {
        assert_eq!(
            NeighborCondition::parse(".."),
            Err(ConditionSyntax::Malformed)
        );
    }

    #[test]
    fn greater_equals_without_number_is_malformed() {
        assert_eq!(
            NeighborCondition::parse(">="),
            Err(ConditionSyntax::Malformed)
        );
    }

    #[test]
    fn less_equals_without_number_is_malformed() {
        assert_eq!(
            NeighborCondition::parse("<="),
            Err(ConditionSyntax::Malformed)
        );
    }

    #[test]
    fn number_nine_is_out_of_range() {
        assert_eq!(
            NeighborCondition::parse("9"),
            Err(ConditionSyntax::OutOfRange)
        );
    }

    #[test]
    fn at_least_nine_is_out_of_range() {
        assert_eq!(
            NeighborCondition::parse(">=9"),
            Err(ConditionSyntax::OutOfRange)
        );
    }

    #[test]
    fn range_including_nine_is_out_of_range() {
        assert_eq!(
            NeighborCondition::parse("0..9"),
            Err(ConditionSyntax::OutOfRange)
        );
    }

    #[test]
    fn at_most_nine_is_out_of_range() {
        assert_eq!(
            NeighborCondition::parse("<=9"),
            Err(ConditionSyntax::OutOfRange)
        );
    }

    #[test]
    fn inverted_range_is_error() {
        assert_eq!(
            NeighborCondition::parse("3..2"),
            Err(ConditionSyntax::InvertedRange)
        );
    }

    #[test]
    fn single_count_range_equals_exact_condition() {
        let exact = NeighborCondition::parse("3").expect("should parse");
        let single_range = NeighborCondition::parse("3..3").expect("should parse");

        assert_eq!(exact, single_range);
    }
}
