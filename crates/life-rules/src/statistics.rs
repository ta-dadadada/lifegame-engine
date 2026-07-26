//! ランの結果として算出する統計を定義する。
//!
//! 統計はゲーム側がクリア判断や報酬決定に用いる材料である。
//! 本クレートは数値を算出するところまでを担い、その解釈は行わない。
//!
//! 算出はセル走査のループの内側では行わず、世代の切り替わりごとにまとめて行う。

use crate::compiled::CompiledDefinition;

/// 空とみなす状態のID。誕生数と死亡数はこの状態との出入りで数える。
const EMPTY_STATE: u8 = 0;

/// 振動周期を探索する最大の世代差。
const MAX_CYCLE_LENGTH: usize = 8;

/// 算出できる統計項目。
///
/// 定義で指定された項目だけを算出する。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StatisticKind {
    /// 最終世代の状態別セル数。
    PopulationByState,
    /// 世代ごとの状態別セル数。
    PopulationSeries,
    /// 最大セル数とその世代。
    PeakPopulation,
    /// 総誕生数。
    BirthsTotal,
    /// 総死亡数。
    DeathsTotal,
    /// 固定点に到達した世代。
    StabilizedAt,
    /// 検出した振動周期。
    CycleLength,
    /// 最大連結成分のサイズ。
    LargestCluster,
}

impl StatisticKind {
    /// ビットセット上での位置を返す。
    const fn bit(self) -> u16 {
        1 << (self as u16)
    }
}

/// 算出対象の統計項目の集合。
///
/// ホットループから項目の指定を線形探索しないよう、ビットセットで保持する。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct StatisticSet {
    bits: u16,
}

impl StatisticSet {
    /// 指定された項目だけを含む集合を作る。
    ///
    /// 同じ項目が複数回指定された場合は1つとして扱う。
    pub(crate) fn from_kinds(kinds: &[StatisticKind]) -> Self {
        let mut bits = 0;
        for kind in kinds {
            bits |= kind.bit();
        }

        Self { bits }
    }

    /// 指定された項目が算出対象かを返す。
    pub(crate) const fn contains(self, kind: StatisticKind) -> bool {
        self.bits & kind.bit() != 0
    }
}

/// 最大セル数とその世代。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PeakPopulation {
    /// 最大となったセル数。
    pub population: u32,
    /// 最大に到達した世代。
    pub generation: u32,
}

/// 世代ごとの状態別セル数。
///
/// 世代`g`の状態`s`のセル数は`g * 状態数 + s`の位置に格納される。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PopulationSeries {
    counts: Vec<u32>,
    state_count: usize,
}

impl PopulationSeries {
    /// 格納済みのカウント列から系列を作る。
    pub(crate) const fn new(counts: Vec<u32>, state_count: usize) -> Self {
        Self {
            counts,
            state_count,
        }
    }

    /// 状態数を返す。
    #[must_use]
    pub const fn state_count(&self) -> usize {
        self.state_count
    }

    /// 世代数を返す。初期世代を含むため、実行した世代数に1を加えた値になる。
    #[must_use]
    pub const fn generation_count(&self) -> usize {
        match self.counts.len().checked_div(self.state_count) {
            Some(count) => count,
            None => 0,
        }
    }

    /// 全世代のカウントを平坦な列として返す。
    #[must_use]
    pub fn counts(&self) -> &[u32] {
        &self.counts
    }

    /// 指定世代の状態別セル数を返す。
    #[must_use]
    pub fn generation(&self, generation: usize) -> Option<&[u32]> {
        let start = generation.checked_mul(self.state_count)?;
        let end = start.checked_add(self.state_count)?;

        self.counts.get(start..end)
    }
}

/// ランの結果として算出された統計。
///
/// 各アクセサの外側の`None`は、その項目が算出対象でなかったことを表す。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Statistics {
    pub(crate) population_by_state: Option<Vec<u32>>,
    pub(crate) population_series: Option<PopulationSeries>,
    pub(crate) peak_population: Option<PeakPopulation>,
    pub(crate) births_total: Option<u64>,
    pub(crate) deaths_total: Option<u64>,
    pub(crate) stabilized_at: Option<Option<u32>>,
    pub(crate) cycle_length: Option<Option<u32>>,
    pub(crate) largest_cluster: Option<u32>,
}

impl Statistics {
    /// 最終世代の状態別セル数を返す。
    #[must_use]
    pub fn population_by_state(&self) -> Option<&[u32]> {
        self.population_by_state.as_deref()
    }

    /// 世代ごとの状態別セル数を返す。
    #[must_use]
    pub const fn population_series(&self) -> Option<&PopulationSeries> {
        self.population_series.as_ref()
    }

    /// 最大セル数とその世代を返す。
    #[must_use]
    pub const fn peak_population(&self) -> Option<PeakPopulation> {
        self.peak_population
    }

    /// 総誕生数を返す。状態IDが0のセルから0以外へ変化した回数を数える。
    #[must_use]
    pub const fn births_total(&self) -> Option<u64> {
        self.births_total
    }

    /// 総死亡数を返す。状態IDが0以外のセルから0へ変化した回数を数える。
    #[must_use]
    pub const fn deaths_total(&self) -> Option<u64> {
        self.deaths_total
    }

    /// 固定点に到達した世代を返す。
    ///
    /// 外側の`None`は算出対象でなかったことを、内側の`None`は
    /// 固定点へ到達しなかったことを表す。
    #[must_use]
    pub const fn stabilized_at(&self) -> Option<Option<u32>> {
        self.stabilized_at
    }

    /// 検出した振動周期を返す。
    ///
    /// 外側の`None`は算出対象でなかったことを、内側の`None`は
    /// 周期を検出しなかったことを表す。
    #[must_use]
    pub const fn cycle_length(&self) -> Option<Option<u32>> {
        self.cycle_length
    }

    /// 最終世代における最大連結成分のサイズを返す。
    #[must_use]
    pub const fn largest_cluster(&self) -> Option<u32> {
        self.largest_cluster
    }
}

/// 指定された統計項目だけを算出するコレクタ。
///
/// セル走査のループからは呼ばず、世代ごとに1回だけ観測する。
pub(crate) struct StatisticsCollector {
    wanted: StatisticSet,
    state_count: usize,
    width: usize,
    height: usize,
    series: Vec<u32>,
    counts: Vec<u32>,
    peak: Option<PeakPopulation>,
    births: u64,
    deaths: u64,
    stabilized_at: Option<u32>,
    cycle_length: Option<u32>,
    generation: u32,
}

impl StatisticsCollector {
    /// 定義に指定された項目だけを算出するコレクタを作る。
    pub(crate) fn new(definition: &CompiledDefinition, generations: u32) -> Self {
        let state_count = definition.state_count;
        let wanted = definition.statistics;
        let series = if wanted.contains(StatisticKind::PopulationSeries) {
            Vec::with_capacity((generations as usize + 1) * state_count)
        } else {
            Vec::new()
        };

        Self {
            wanted,
            state_count,
            width: definition.width,
            height: definition.height,
            series,
            counts: vec![0; state_count],
            peak: None,
            births: 0,
            deaths: 0,
            stabilized_at: None,
            cycle_length: None,
            generation: 0,
        }
    }

    /// 初期世代を観測する。
    pub(crate) fn observe_initial(&mut self, cells: &[u8]) {
        if self.needs_counts() {
            self.tally(cells);
        }
    }

    /// 1世代の遷移を観測する。
    pub(crate) fn observe_generation(&mut self, previous: &[u8], next: &[u8]) {
        self.generation += 1;

        if self.needs_counts() {
            self.tally(next);
        }

        if self.wanted.contains(StatisticKind::BirthsTotal)
            || self.wanted.contains(StatisticKind::DeathsTotal)
        {
            self.tally_transitions(previous, next);
        }

        if self.stabilized_at.is_none()
            && self.wanted.contains(StatisticKind::StabilizedAt)
            && previous == next
        {
            self.stabilized_at = Some(self.generation);
        }
    }

    /// 観測結果をまとめ、指定された項目だけを持つ統計を返す。
    pub(crate) fn finish(mut self, history: &[u8], cells: usize) -> Statistics {
        if self.wanted.contains(StatisticKind::CycleLength) {
            self.cycle_length = detect_cycle(history, cells, self.generation);
        }

        let final_cells = final_generation(history, cells, self.generation);

        Statistics {
            population_by_state: self
                .wanted
                .contains(StatisticKind::PopulationByState)
                .then(|| self.counts.clone()),
            population_series: self
                .wanted
                .contains(StatisticKind::PopulationSeries)
                .then(|| PopulationSeries::new(self.series, self.state_count)),
            peak_population: self
                .wanted
                .contains(StatisticKind::PeakPopulation)
                .then_some(self.peak)
                .flatten(),
            births_total: self
                .wanted
                .contains(StatisticKind::BirthsTotal)
                .then_some(self.births),
            deaths_total: self
                .wanted
                .contains(StatisticKind::DeathsTotal)
                .then_some(self.deaths),
            stabilized_at: self
                .wanted
                .contains(StatisticKind::StabilizedAt)
                .then_some(self.stabilized_at),
            cycle_length: self
                .wanted
                .contains(StatisticKind::CycleLength)
                .then_some(self.cycle_length),
            largest_cluster: self
                .wanted
                .contains(StatisticKind::LargestCluster)
                .then(|| largest_cluster(final_cells, self.width, self.height)),
        }
    }

    /// 状態別カウントを必要とする項目が指定されているかを返す。
    const fn needs_counts(&self) -> bool {
        self.wanted.contains(StatisticKind::PopulationByState)
            || self.wanted.contains(StatisticKind::PopulationSeries)
            || self.wanted.contains(StatisticKind::PeakPopulation)
    }

    /// 1世代分の状態別カウントを数え、系列と最大値へ反映する。
    fn tally(&mut self, cells: &[u8]) {
        self.counts.fill(0);
        for &cell in cells {
            self.counts[usize::from(cell)] += 1;
        }

        if self.wanted.contains(StatisticKind::PopulationSeries) {
            self.series.extend_from_slice(&self.counts);
        }

        if self.wanted.contains(StatisticKind::PeakPopulation) {
            let population = self.counts[1..].iter().sum();
            let improved = self.peak.is_none_or(|peak| population > peak.population);
            if improved {
                self.peak = Some(PeakPopulation {
                    population,
                    generation: self.generation,
                });
            }
        }
    }

    /// 空状態との出入りを数える。
    fn tally_transitions(&mut self, previous: &[u8], next: &[u8]) {
        for (&before, &after) in previous.iter().zip(next) {
            if before == EMPTY_STATE && after != EMPTY_STATE {
                self.births += 1;
            } else if before != EMPTY_STATE && after == EMPTY_STATE {
                self.deaths += 1;
            }
        }
    }
}

/// 最終世代の盤面を取り出す。
fn final_generation(history: &[u8], cells: usize, generations: u32) -> &[u8] {
    let start = generations as usize * cells;

    history.get(start..start + cells).unwrap_or(history)
}

/// 最終世代と一致する直近の世代を探し、その世代差を返す。
fn detect_cycle(history: &[u8], cells: usize, generations: u32) -> Option<u32> {
    let generations = generations as usize;
    let last = final_generation(history, cells, generations as u32);

    for length in 1..=MAX_CYCLE_LENGTH.min(generations) {
        let start = (generations - length) * cells;
        let candidate = history.get(start..start + cells)?;

        if candidate == last {
            return u32::try_from(length).ok();
        }
    }

    None
}

/// 最終世代における最大の連結成分の大きさを返す。
///
/// 同じ状態のセルが8近傍で隣接している場合に連結とみなし、
/// 空状態のセルは対象から除く。盤面はトーラスとして扱う。
fn largest_cluster(cells: &[u8], width: usize, height: usize) -> u32 {
    let mut visited = vec![false; cells.len()];
    let mut largest = 0;
    let mut stack = Vec::new();

    for start in 0..cells.len() {
        if visited[start] || cells[start] == EMPTY_STATE {
            continue;
        }

        let state = cells[start];
        let mut size = 0;
        visited[start] = true;
        stack.push(start);

        while let Some(index) = stack.pop() {
            size += 1;
            let x = index % width;
            let y = index / width;

            for (offset_x, offset_y) in CLUSTER_OFFSETS {
                let neighbor_x = (x as isize + offset_x).rem_euclid(width as isize) as usize;
                let neighbor_y = (y as isize + offset_y).rem_euclid(height as isize) as usize;
                let neighbor = neighbor_y * width + neighbor_x;

                if !visited[neighbor] && cells[neighbor] == state {
                    visited[neighbor] = true;
                    stack.push(neighbor);
                }
            }
        }

        largest = largest.max(size);
    }

    largest
}

const CLUSTER_OFFSETS: [(isize, isize); 8] = [
    (-1, -1),
    (0, -1),
    (1, -1),
    (-1, 0),
    (1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
];

#[cfg(test)]
mod tests {
    use super::{StatisticKind, StatisticSet};

    #[test]
    fn empty_set_contains_nothing() {
        let set = StatisticSet::from_kinds(&[]);

        assert!(!set.contains(StatisticKind::PopulationByState));
        assert!(!set.contains(StatisticKind::LargestCluster));
    }

    #[test]
    fn set_contains_only_the_specified_kinds() {
        let set = StatisticSet::from_kinds(&[
            StatisticKind::PopulationByState,
            StatisticKind::LargestCluster,
        ]);

        assert!(set.contains(StatisticKind::PopulationByState));
        assert!(set.contains(StatisticKind::LargestCluster));
        assert!(!set.contains(StatisticKind::PopulationSeries));
        assert!(!set.contains(StatisticKind::CycleLength));
    }

    #[test]
    fn repeated_kinds_are_collapsed() {
        let repeated = StatisticSet::from_kinds(&[
            StatisticKind::BirthsTotal,
            StatisticKind::BirthsTotal,
            StatisticKind::BirthsTotal,
        ]);
        let single = StatisticSet::from_kinds(&[StatisticKind::BirthsTotal]);

        assert_eq!(repeated, single);
    }

    #[test]
    fn every_kind_occupies_a_distinct_bit() {
        let kinds = [
            StatisticKind::PopulationByState,
            StatisticKind::PopulationSeries,
            StatisticKind::PeakPopulation,
            StatisticKind::BirthsTotal,
            StatisticKind::DeathsTotal,
            StatisticKind::StabilizedAt,
            StatisticKind::CycleLength,
            StatisticKind::LargestCluster,
        ];

        for (index, kind) in kinds.iter().enumerate() {
            let set = StatisticSet::from_kinds(&[*kind]);
            let others = kinds
                .iter()
                .enumerate()
                .filter(|(other, _)| *other != index);

            assert!(set.contains(*kind));
            for (_, other) in others {
                assert!(!set.contains(*other), "{kind:?} collides with {other:?}");
            }
        }
    }
}
