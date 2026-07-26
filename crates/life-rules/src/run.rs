//! 世代を一括で進め、盤面履歴と統計を返す。
//!
//! # 乱数の消費順序
//!
//! 乱数はセルを行優先で走査する順にのみ消費する。あるセルが乱数を消費するかは、
//! 前世代の盤面とルール定義だけで決まり、同一世代内の更新結果には依存しない。
//! ルールは`state`、`neighbors`、`chance`の順に判定するため、
//! 条件に一致しなかったルールは乱数を消費しない。
//! したがって同じ入力からは同じ消費列となり、履歴が再現する。

use rand::SeedableRng;

use crate::compiled::CompiledDefinition;
use crate::neighborhood::{MAX_STATES, count_neighbors};
use crate::rng::RunRng;
use crate::statistics::{Statistics, StatisticsCollector};

/// ラン1回分の結果。
pub struct RunResult {
    history: Vec<u8>,
    width: usize,
    height: usize,
    generations: u32,
    statistics: Statistics,
}

impl RunResult {
    /// 盤面履歴を返す。
    ///
    /// 長さは`(世代数 + 1) * 幅 * 高さ`で、世代`g`の盤面は
    /// `g * 幅 * 高さ`から始まる範囲に格納される。
    #[must_use]
    pub fn history(&self) -> &[u8] {
        &self.history
    }

    /// 実行した世代数を返す。履歴は初期世代を含むため1世代分多い。
    #[must_use]
    pub const fn generations(&self) -> u32 {
        self.generations
    }

    /// 算出された統計を返す。
    #[must_use]
    pub const fn statistics(&self) -> &Statistics {
        &self.statistics
    }

    /// 指定世代の盤面を返す。
    #[must_use]
    pub fn generation_cells(&self, generation: u32) -> Option<&[u8]> {
        let cells = self.width * self.height;
        let start = usize::try_from(generation).ok()?.checked_mul(cells)?;
        let end = start.checked_add(cells)?;

        self.history.get(start..end)
    }
}

/// N世代を一括で実行する。
///
/// 履歴そのものをダブルバッファとして用い、前世代を読みながら次世代を書く。
/// 毎世代の確保と履歴へのコピーがいずれも発生しない。
pub(crate) fn execute(
    definition: &CompiledDefinition,
    initial: &[u8],
    generations: u32,
    seed: u64,
    history_len: usize,
) -> RunResult {
    let width = definition.width;
    let height = definition.height;
    let cells = width * height;

    let mut history = vec![0u8; history_len];
    history[..cells].copy_from_slice(initial);

    let mut rng = definition.has_chance.then(|| RunRng::seed_from_u64(seed));
    let mut counts = [0u32; MAX_STATES];
    let mut collector = StatisticsCollector::new(definition, generations);

    collector.observe_initial(&history[..cells]);

    for generation in 0..generations as usize {
        let (head, tail) = history.split_at_mut((generation + 1) * cells);
        let previous = &head[generation * cells..];
        let next = &mut tail[..cells];

        for y in 0..height {
            for x in 0..width {
                let index = y * width + x;
                count_neighbors(previous, width, height, x, y, &mut counts);
                next[index] = next_state(definition, previous[index], &counts, rng.as_mut());
            }
        }

        collector.observe_generation(previous, next);
    }

    let statistics = collector.finish(&history, cells);

    RunResult {
        history,
        width,
        height,
        generations,
        statistics,
    }
}

/// 1セルの次状態を決定する。
///
/// ルールを宣言順に評価し、最初に一致したものを適用する。
/// どのルールにも一致しない場合は既定の状態を返す。
/// 適用確率を満たさなかったルールは不成立として次のルールへ進む。
fn next_state(
    definition: &CompiledDefinition,
    current: u8,
    counts: &[u32; MAX_STATES],
    mut rng: Option<&mut RunRng>,
) -> u8 {
    for rule in &definition.rules {
        if let Some(subject) = rule.state
            && subject != current
        {
            continue;
        }

        let matched = rule.neighbors.iter().all(|neighbor| {
            let count = counts[usize::from(neighbor.state)];
            let count = u8::try_from(count).unwrap_or(u8::MAX);

            neighbor.condition.matches(count)
        });

        if !matched {
            continue;
        }

        if let Some(chance) = rule.chance {
            let rng = rng
                .as_deref_mut()
                .expect("has_chance guarantees a generator when a rule carries a chance");

            if !chance.rolls(rng) {
                continue;
            }
        }

        return rule.become_state;
    }

    definition.default_state
}
