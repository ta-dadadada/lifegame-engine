//! ルール定義を検証し、ランを実行する。

use crate::compiled::{CompiledDefinition, CompiledNeighbor, CompiledRule};
use crate::condition::{ConditionSyntax, NeighborCondition};
use crate::definition::{Definition, RuleDefinition};
use crate::error::{DefinitionError, RunError, StateReference};
use crate::neighborhood::MAX_STATES;
use crate::rng::Chance;
use crate::run::{self, RunResult};
use crate::statistics::StatisticSet;

const MAX_CELLS: usize = 16_777_216;

/// 検証済みのルール定義を保持し、ランを実行するエンジン。
///
/// 状態名は構築時に`u8`のIDへ解決するため、実行中に文字列を扱わない。
pub struct Engine {
    definition: CompiledDefinition,
    state_names: Vec<String>,
}

impl Engine {
    /// 定義を検証し、実行可能なエンジンを構築する。
    ///
    /// 状態名をIDへ解決し、近傍条件と適用確率を事前にコンパイルする。
    ///
    /// # Errors
    ///
    /// 状態が未定義または上限を超える場合、状態名が重複する場合、
    /// 未定義の状態名を参照する場合、近傍条件の構文が誤っているか
    /// 範囲外の場合、適用確率が0.0以上1.0以下の外の場合、
    /// 盤面サイズが0または上限を超える場合に[`DefinitionError`]を返す。
    pub fn from_definition(definition: &Definition) -> Result<Self, DefinitionError> {
        let state_names = resolve_state_names(definition)?;
        let (width, height) = validate_board(definition)?;
        let default_state = lookup_state(
            &state_names,
            &definition.default_state,
            StateReference::Default,
        )?;

        let mut rules = Vec::with_capacity(definition.rules.len());
        for (rule_index, rule) in definition.rules.iter().enumerate() {
            rules.push(compile_rule(&state_names, rule_index, rule)?);
        }

        let has_chance = rules.iter().any(|rule| rule.chance.is_some());

        Ok(Self {
            definition: CompiledDefinition {
                width,
                height,
                state_count: state_names.len(),
                rules,
                default_state,
                has_chance,
                statistics: StatisticSet::from_kinds(&definition.statistics),
            },
            state_names,
        })
    }

    /// 初期配置からN世代を一括で実行し、盤面履歴と統計を返す。
    ///
    /// エンジン自身は変更しない。同じ定義、初期配置、世代数、シードからは
    /// 常に同じ履歴と統計を得る。
    ///
    /// # Errors
    ///
    /// 初期配置の長さが盤面サイズと一致しない場合、初期配置に未定義の
    /// 状態IDが含まれる場合、世代数が0の場合、または盤面履歴が
    /// 実行環境で表現できない場合に[`RunError`]を返す。
    pub fn run(&self, initial: &[u8], generations: u32, seed: u64) -> Result<RunResult, RunError> {
        let cells = self.definition.width * self.definition.height;

        if initial.len() != cells {
            return Err(RunError::LengthMismatch {
                expected: cells,
                actual: initial.len(),
            });
        }

        if generations == 0 {
            return Err(RunError::ZeroGenerations);
        }

        let state_count = self.definition.state_count;
        if let Some((index, &value)) = initial
            .iter()
            .enumerate()
            .find(|(_, value)| usize::from(**value) >= state_count)
        {
            return Err(RunError::UnknownStateId {
                index,
                value,
                state_count,
            });
        }

        let history_len = usize::try_from(generations)
            .ok()
            .and_then(|generations| generations.checked_add(1))
            .and_then(|frames| frames.checked_mul(cells))
            .ok_or(RunError::HistoryOverflow { cells, generations })?;

        Ok(run::execute(
            &self.definition,
            initial,
            generations,
            seed,
            history_len,
        ))
    }

    /// 盤面の幅を返す。
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.definition.width as u32
    }

    /// 盤面の高さを返す。
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.definition.height as u32
    }

    /// 状態数を返す。
    #[must_use]
    pub const fn state_count(&self) -> usize {
        self.definition.state_count
    }

    /// 状態名に対応する内部IDを返す。
    ///
    /// 利用側が初期配置を組み立てる際に用いる。
    #[must_use]
    pub fn state_id(&self, name: &str) -> Option<u8> {
        let index = self.state_names.iter().position(|state| state == name)?;

        u8::try_from(index).ok()
    }

    /// 内部IDに対応する状態名を返す。
    #[must_use]
    pub fn state_name(&self, id: u8) -> Option<&str> {
        self.state_names.get(usize::from(id)).map(String::as_str)
    }
}

/// 状態定義を検証し、宣言順の状態名一覧を返す。
fn resolve_state_names(definition: &Definition) -> Result<Vec<String>, DefinitionError> {
    if definition.states.is_empty() {
        return Err(DefinitionError::NoStates);
    }

    if definition.states.len() > MAX_STATES {
        return Err(DefinitionError::TooManyStates {
            requested: definition.states.len(),
            maximum: MAX_STATES,
        });
    }

    let mut names: Vec<String> = Vec::with_capacity(definition.states.len());
    for (index, state) in definition.states.iter().enumerate() {
        if let Some(first_index) = names.iter().position(|name| name == &state.name) {
            return Err(DefinitionError::DuplicateState {
                name: state.name.clone(),
                first_index,
                duplicate_index: index,
            });
        }

        names.push(state.name.clone());
    }

    Ok(names)
}

/// 盤面サイズを検証し、幅と高さを返す。
fn validate_board(definition: &Definition) -> Result<(usize, usize), DefinitionError> {
    let width = definition.board.width;
    let height = definition.board.height;

    if width == 0 || height == 0 {
        return Err(DefinitionError::ZeroDimension { width, height });
    }

    let cells = u64::from(width) * u64::from(height);
    if cells > MAX_CELLS as u64 {
        return Err(DefinitionError::TooManyCells {
            requested: cells,
            maximum: MAX_CELLS as u64,
        });
    }

    Ok((width as usize, height as usize))
}

/// 状態名を内部IDへ解決する。
fn lookup_state(
    names: &[String],
    name: &str,
    reference: StateReference,
) -> Result<u8, DefinitionError> {
    let index = names
        .iter()
        .position(|state| state == name)
        .ok_or_else(|| DefinitionError::UnknownState {
            name: name.to_owned(),
            reference,
        })?;

    u8::try_from(index).map_err(|_| DefinitionError::TooManyStates {
        requested: names.len(),
        maximum: MAX_STATES,
    })
}

/// 1件のルールを実行用の表現へコンパイルする。
fn compile_rule(
    names: &[String],
    rule_index: usize,
    rule: &RuleDefinition,
) -> Result<CompiledRule, DefinitionError> {
    let state = rule
        .when
        .state
        .as_deref()
        .map(|name| lookup_state(names, name, StateReference::RuleSubject { rule_index }))
        .transpose()?;

    let mut neighbors = Vec::with_capacity(rule.when.neighbors.len());
    for requirement in &rule.when.neighbors {
        let neighbor_state = lookup_state(
            names,
            &requirement.state,
            StateReference::RuleNeighbor { rule_index },
        )?;
        let condition = NeighborCondition::parse(&requirement.condition).map_err(|syntax| {
            condition_error(
                rule_index,
                &requirement.state,
                &requirement.condition,
                syntax,
            )
        })?;

        neighbors.push(CompiledNeighbor {
            state: neighbor_state,
            condition,
        });
    }

    let become_state = lookup_state(
        names,
        &rule.then.state,
        StateReference::RuleTransition { rule_index },
    )?;
    let chance = compile_chance(rule_index, rule.then.chance)?;

    Ok(CompiledRule {
        state,
        neighbors,
        become_state,
        chance,
    })
}

/// 適用確率を検証し、実行用の表現へ変換する。
///
/// 確率1.0は確率なしへ正規化する。これにより、常に適用されるルールは
/// 乱数を消費せず、確率の書き方によって乱数の消費列が変わらない。
fn compile_chance(
    rule_index: usize,
    chance: Option<f64>,
) -> Result<Option<Chance>, DefinitionError> {
    let Some(chance) = chance else {
        return Ok(None);
    };

    if !(0.0..=1.0).contains(&chance) {
        return Err(DefinitionError::ChanceOutOfRange { rule_index, chance });
    }

    if chance == 1.0 {
        return Ok(None);
    }

    Ok(Some(Chance::from_probability(chance)))
}

/// 近傍条件の構文エラーを、文脈を添えた定義エラーへ変換する。
fn condition_error(
    rule_index: usize,
    state: &str,
    condition: &str,
    syntax: ConditionSyntax,
) -> DefinitionError {
    let state = state.to_owned();
    let condition = condition.to_owned();

    match syntax {
        ConditionSyntax::Malformed => DefinitionError::MalformedCondition {
            rule_index,
            state,
            condition,
        },
        ConditionSyntax::OutOfRange => DefinitionError::ConditionOutOfRange {
            rule_index,
            state,
            condition,
        },
        ConditionSyntax::InvertedRange => DefinitionError::InvertedConditionRange {
            rule_index,
            state,
            condition,
        },
    }
}
