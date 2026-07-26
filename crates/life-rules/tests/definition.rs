use life_rules::{
    BoardDefinition, Definition, DefinitionError, Engine, NeighborRequirement, RuleDefinition,
    RunError, StateDefinition, StateReference, Transition, When,
};
use std::error::Error;

fn minimal_valid_definition() -> Definition {
    Definition {
        board: BoardDefinition {
            width: 8,
            height: 8,
        },
        states: vec![
            StateDefinition {
                name: "dead".to_owned(),
            },
            StateDefinition {
                name: "alive".to_owned(),
            },
        ],
        rules: vec![RuleDefinition {
            when: When {
                state: Some("alive".to_owned()),
                neighbors: vec![NeighborRequirement {
                    state: "alive".to_owned(),
                    condition: "2..3".to_owned(),
                }],
            },
            then: Transition {
                state: "alive".to_owned(),
                chance: None,
            },
        }],
        default_state: "dead".to_owned(),
        statistics: Vec::new(),
    }
}

fn definition_error(definition: &Definition) -> DefinitionError {
    Engine::from_definition(definition)
        .err()
        .expect("expected definition to be rejected")
}

#[test]
fn rejects_no_states() {
    let mut definition = minimal_valid_definition();
    definition.states.clear();

    let error = definition_error(&definition);

    assert_eq!(error, DefinitionError::NoStates);
}

#[test]
fn rejects_too_many_states() {
    let mut definition = minimal_valid_definition();
    definition.states.clear();
    for i in 0..17 {
        definition.states.push(StateDefinition {
            name: format!("state_{i}"),
        });
    }

    let error = definition_error(&definition);

    assert_eq!(
        error,
        DefinitionError::TooManyStates {
            requested: 17,
            maximum: 16,
        }
    );
}

#[test]
fn rejects_duplicate_state_names() {
    let mut definition = minimal_valid_definition();
    definition.states.push(StateDefinition {
        name: "alive".to_owned(),
    });

    let error = definition_error(&definition);

    assert_eq!(
        error,
        DefinitionError::DuplicateState {
            name: "alive".to_owned(),
            first_index: 1,
            duplicate_index: 2,
        }
    );
}

#[test]
fn rejects_unknown_state_in_rule_subject() {
    let mut definition = minimal_valid_definition();
    definition.rules[0].when.state = Some("undefined".to_owned());

    let error = definition_error(&definition);

    assert_eq!(
        error,
        DefinitionError::UnknownState {
            name: "undefined".to_owned(),
            reference: StateReference::RuleSubject { rule_index: 0 },
        }
    );
}

#[test]
fn rejects_unknown_state_in_rule_neighbor() {
    let mut definition = minimal_valid_definition();
    definition.rules[0].when.neighbors[0].state = "undefined".to_owned();

    let error = definition_error(&definition);

    assert_eq!(
        error,
        DefinitionError::UnknownState {
            name: "undefined".to_owned(),
            reference: StateReference::RuleNeighbor { rule_index: 0 },
        }
    );
}

#[test]
fn rejects_unknown_state_in_rule_transition_with_correct_rule_index() {
    let mut definition = minimal_valid_definition();
    definition.rules.push(RuleDefinition {
        when: When {
            state: Some("dead".to_owned()),
            neighbors: vec![],
        },
        then: Transition {
            state: "undefined".to_owned(),
            chance: None,
        },
    });

    let error = definition_error(&definition);

    assert_eq!(
        error,
        DefinitionError::UnknownState {
            name: "undefined".to_owned(),
            reference: StateReference::RuleTransition { rule_index: 1 },
        }
    );
}

#[test]
fn rejects_unknown_state_in_default_state() {
    let mut definition = minimal_valid_definition();
    definition.default_state = "undefined".to_owned();

    let error = definition_error(&definition);

    assert_eq!(
        error,
        DefinitionError::UnknownState {
            name: "undefined".to_owned(),
            reference: StateReference::Default,
        }
    );
}

#[test]
fn rejects_malformed_condition_hyphen_syntax() {
    let mut definition = minimal_valid_definition();
    definition.rules[0].when.neighbors[0].condition = "2-3".to_owned();

    let error = definition_error(&definition);

    assert_eq!(
        error,
        DefinitionError::MalformedCondition {
            rule_index: 0,
            state: "alive".to_owned(),
            condition: "2-3".to_owned(),
        }
    );
}

#[test]
fn rejects_malformed_condition_non_numeric() {
    let mut definition = minimal_valid_definition();
    definition.rules[0].when.neighbors[0].condition = "abc".to_owned();

    let error = definition_error(&definition);

    assert_eq!(
        error,
        DefinitionError::MalformedCondition {
            rule_index: 0,
            state: "alive".to_owned(),
            condition: "abc".to_owned(),
        }
    );
}

#[test]
fn rejects_condition_out_of_range_nine() {
    let mut definition = minimal_valid_definition();
    definition.rules[0].when.neighbors[0].condition = "9".to_owned();

    let error = definition_error(&definition);

    assert_eq!(
        error,
        DefinitionError::ConditionOutOfRange {
            rule_index: 0,
            state: "alive".to_owned(),
            condition: "9".to_owned(),
        }
    );
}

#[test]
fn rejects_condition_out_of_range_greater_equals_nine() {
    let mut definition = minimal_valid_definition();
    definition.rules[0].when.neighbors[0].condition = ">=9".to_owned();

    let error = definition_error(&definition);

    assert_eq!(
        error,
        DefinitionError::ConditionOutOfRange {
            rule_index: 0,
            state: "alive".to_owned(),
            condition: ">=9".to_owned(),
        }
    );
}

#[test]
fn rejects_condition_out_of_range_through_nine() {
    let mut definition = minimal_valid_definition();
    definition.rules[0].when.neighbors[0].condition = "0..9".to_owned();

    let error = definition_error(&definition);

    assert_eq!(
        error,
        DefinitionError::ConditionOutOfRange {
            rule_index: 0,
            state: "alive".to_owned(),
            condition: "0..9".to_owned(),
        }
    );
}

#[test]
fn rejects_inverted_condition_range() {
    let mut definition = minimal_valid_definition();
    definition.rules[0].when.neighbors[0].condition = "3..2".to_owned();

    let error = definition_error(&definition);

    assert_eq!(
        error,
        DefinitionError::InvertedConditionRange {
            rule_index: 0,
            state: "alive".to_owned(),
            condition: "3..2".to_owned(),
        }
    );
}

#[test]
fn rejects_chance_negative() {
    let mut definition = minimal_valid_definition();
    definition.rules[0].then.chance = Some(-0.1);

    let error = definition_error(&definition);

    assert_eq!(
        error,
        DefinitionError::ChanceOutOfRange {
            rule_index: 0,
            chance: -0.1,
        }
    );
}

#[test]
fn rejects_chance_above_one() {
    let mut definition = minimal_valid_definition();
    definition.rules[0].then.chance = Some(1.5);

    let error = definition_error(&definition);

    assert_eq!(
        error,
        DefinitionError::ChanceOutOfRange {
            rule_index: 0,
            chance: 1.5,
        }
    );
}

#[test]
fn rejects_chance_nan() {
    let mut definition = minimal_valid_definition();
    definition.rules[0].then.chance = Some(f64::NAN);

    let error = definition_error(&definition);

    if let DefinitionError::ChanceOutOfRange { rule_index, chance } = error {
        assert_eq!(rule_index, 0);
        assert!(chance.is_nan(), "expected NaN to be rejected");
    } else {
        panic!("expected ChanceOutOfRange error, got {error:?}");
    }
}

#[test]
fn rejects_zero_width() {
    let mut definition = minimal_valid_definition();
    definition.board.width = 0;

    let error = definition_error(&definition);

    assert_eq!(
        error,
        DefinitionError::ZeroDimension {
            width: 0,
            height: 8,
        }
    );
}

#[test]
fn rejects_zero_height() {
    let mut definition = minimal_valid_definition();
    definition.board.height = 0;

    let error = definition_error(&definition);

    assert_eq!(
        error,
        DefinitionError::ZeroDimension {
            width: 8,
            height: 0,
        }
    );
}

#[test]
fn rejects_board_exceeding_max_cells() {
    let mut definition = minimal_valid_definition();
    definition.board.width = 5000;
    definition.board.height = 5000;

    let error = definition_error(&definition);

    if let DefinitionError::TooManyCells { requested, maximum } = error {
        assert_eq!(requested, 25_000_000);
        assert_eq!(maximum, 16_777_216);
    } else {
        panic!("expected TooManyCells error, got {error:?}");
    }
}

#[test]
fn accepts_valid_definition_with_chance_one() {
    let mut definition = minimal_valid_definition();
    definition.rules[0].then.chance = Some(1.0);

    let result = Engine::from_definition(&definition);

    assert!(result.is_ok(), "expected definition to be valid");
}

#[test]
fn accepts_valid_definition_with_chance_zero() {
    let mut definition = minimal_valid_definition();
    definition.rules[0].then.chance = Some(0.0);

    let result = Engine::from_definition(&definition);

    assert!(result.is_ok(), "expected definition to be valid");
}

#[test]
fn accepts_exactly_sixteen_states() {
    let mut definition = minimal_valid_definition();
    definition.states.clear();
    for i in 0..16 {
        definition.states.push(StateDefinition {
            name: format!("state_{i}"),
        });
    }
    definition.default_state = "state_0".to_owned();
    definition.rules[0].when.state = Some("state_0".to_owned());
    definition.rules[0].when.neighbors[0].state = "state_0".to_owned();
    definition.rules[0].then.state = "state_0".to_owned();

    let result = Engine::from_definition(&definition);

    assert!(result.is_ok(), "expected 16 states to be accepted");
}

#[test]
fn accepts_rule_with_any_state_subject() {
    let mut definition = minimal_valid_definition();
    definition.rules[0].when.state = None;

    let result = Engine::from_definition(&definition);

    assert!(result.is_ok(), "expected None state to be accepted");
}

#[test]
fn public_errors_implement_standard_error_traits_definition() {
    fn assert_definition_error<T: Error + Clone + PartialEq>() {}

    assert_definition_error::<DefinitionError>();
}

#[test]
fn public_errors_implement_standard_error_traits_run() {
    fn assert_run_error<T: Error + Clone + PartialEq + Eq>() {}

    assert_run_error::<RunError>();
}
