//! ラン内部で用いる決定的な擬似乱数生成器を提供する。
//!
//! `rand`の`SmallRng`はポインタ幅によって内部アルゴリズムが切り替わり、
//! 32bitと64bitで同じシードから異なる系列を返す。WebAssemblyは32bitであるため、
//! ネイティブでの検証結果がブラウザでの実行と一致しなくなる。
//! シードの再現性を保証するため、プラットフォームによらず同一の系列を返す
//! SplitMix64を自前で実装する。

use rand::rand_core::impls;
use rand::{RngCore, SeedableRng};

/// SplitMix64による決定的な擬似乱数生成器。
///
/// 64bit整数の加算、乗算、シフトだけで構成されるため、32bit環境でも
/// 同一のビット列を生成する。
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RunRng {
    state: u64,
}

impl RngCore for RunRng {
    fn next_u32(&mut self) -> u32 {
        (self.next_u64() >> 32) as u32
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut value = self.state;
        value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        value ^ (value >> 31)
    }

    fn fill_bytes(&mut self, destination: &mut [u8]) {
        impls::fill_bytes_via_next(self, destination);
    }
}

impl SeedableRng for RunRng {
    type Seed = [u8; 8];

    fn from_seed(seed: Self::Seed) -> Self {
        Self {
            state: u64::from_le_bytes(seed),
        }
    }

    fn seed_from_u64(seed: u64) -> Self {
        Self { state: seed }
    }
}

/// 確率を`u64`の閾値へ事前変換した値。
///
/// 判定のたびに浮動小数点を扱わず、`next_u64`との比較だけで済ませる。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Chance {
    threshold: u64,
}

impl Chance {
    /// 0.0以上1.0以下の確率を閾値へ変換する。
    ///
    /// 範囲外の値が渡されないことは定義の検証時に保証する。
    /// 確率1.0はルールのコンパイル時に確率なしへ正規化するため、
    /// この関数へ渡されるのは1.0未満の値だけである。
    pub(crate) fn from_probability(probability: f64) -> Self {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "probabilityは0.0以上1.0未満に検証済みで、積は0以上2^64未満に収まる"
        )]
        let threshold = (probability * 18_446_744_073_709_551_616.0) as u64;

        Self { threshold }
    }

    /// 乱数を1つ消費し、確率を満たすかを返す。
    pub(crate) fn rolls(self, rng: &mut RunRng) -> bool {
        rng.next_u64() < self.threshold
    }
}

#[cfg(test)]
mod tests {
    use super::{Chance, RunRng};
    use rand::{RngCore, SeedableRng};

    #[test]
    fn split_mix_64_matches_the_reference_sequence() {
        let mut rng = RunRng::seed_from_u64(0);

        let actual = [
            rng.next_u64(),
            rng.next_u64(),
            rng.next_u64(),
            rng.next_u64(),
        ];

        assert_eq!(
            actual,
            [
                0xE220_A839_7B1D_CDAF,
                0x6E78_9E6A_A1B9_65F4,
                0x06C4_5D18_8009_454F,
                0xF88B_B8A8_724C_81EC,
            ]
        );
    }

    #[test]
    fn next_u32_returns_the_high_half_of_next_u64() {
        let mut halves = RunRng::seed_from_u64(3);
        let mut full = RunRng::seed_from_u64(3);

        let actual = halves.next_u32();

        let expected = (full.next_u64() >> 32) as u32;
        assert_eq!(actual, expected);
    }

    #[test]
    fn from_seed_reads_the_seed_as_little_endian() {
        let from_bytes = RunRng::from_seed(1u64.to_le_bytes());
        let from_value = RunRng::seed_from_u64(1);

        assert_eq!(from_bytes, from_value);
    }

    #[test]
    fn different_seeds_produce_different_sequences() {
        let mut first = RunRng::seed_from_u64(1);
        let mut second = RunRng::seed_from_u64(2);

        assert_ne!(first.next_u64(), second.next_u64());
    }

    #[test]
    fn impossible_chance_never_rolls() {
        let mut rng = RunRng::seed_from_u64(7);
        let chance = Chance::from_probability(0.0);

        for _ in 0..64 {
            assert!(!chance.rolls(&mut rng));
        }
    }

    #[test]
    fn chance_consumes_exactly_one_value_per_roll() {
        let chance = Chance::from_probability(0.5);
        let mut rolled = RunRng::seed_from_u64(11);
        let mut counted = RunRng::seed_from_u64(11);

        chance.rolls(&mut rolled);
        counted.next_u64();

        assert_eq!(rolled, counted);
    }

    #[test]
    fn chance_approximates_the_requested_probability() {
        let mut rng = RunRng::seed_from_u64(20_260_726);
        let chance = Chance::from_probability(0.25);

        let hits = (0..10_000).filter(|_| chance.rolls(&mut rng)).count();

        assert!((2_300..2_700).contains(&hits), "hits: {hits}");
    }
}
