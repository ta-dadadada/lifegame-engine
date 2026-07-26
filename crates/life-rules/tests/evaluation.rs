use life_rules::{
    BoardDefinition, Definition, Engine, NeighborRequirement, RuleDefinition, StateDefinition,
    Transition, When,
};

const WIDTH: u32 = 12;
const HEIGHT: u32 = 12;

fn states(names: &[&str]) -> Vec<StateDefinition> {
    names
        .iter()
        .map(|name| StateDefinition {
            name: (*name).to_owned(),
        })
        .collect()
}

fn rule(subject: Option<&str>, become_state: &str, chance: Option<f64>) -> RuleDefinition {
    RuleDefinition {
        when: When {
            state: subject.map(str::to_owned),
            neighbors: Vec::new(),
        },
        then: Transition {
            state: become_state.to_owned(),
            chance,
        },
    }
}

fn definition(state_names: &[&str], rules: Vec<RuleDefinition>) -> Definition {
    Definition {
        board: BoardDefinition {
            width: WIDTH,
            height: HEIGHT,
        },
        states: states(state_names),
        rules,
        default_state: state_names[0].to_owned(),
        statistics: Vec::new(),
    }
}

fn empty_board() -> Vec<u8> {
    vec![0u8; (WIDTH * HEIGHT) as usize]
}

fn engine_for(definition: &Definition) -> Engine {
    Engine::from_definition(definition).expect("valid definition")
}

#[test]
fn rules_are_evaluated_in_declaration_order() {
    let first_wins = definition(
        &["empty", "red", "blue"],
        vec![rule(None, "red", None), rule(None, "blue", None)],
    );
    let second_wins = definition(
        &["empty", "red", "blue"],
        vec![rule(None, "blue", None), rule(None, "red", None)],
    );

    let red = engine_for(&first_wins)
        .run(&empty_board(), 1, 0)
        .expect("valid run");
    let blue = engine_for(&second_wins)
        .run(&empty_board(), 1, 0)
        .expect("valid run");

    assert!(
        red.generation_cells(1)
            .expect("generation")
            .iter()
            .all(|&cell| cell == 1)
    );
    assert!(
        blue.generation_cells(1)
            .expect("generation")
            .iter()
            .all(|&cell| cell == 2)
    );
}

#[test]
fn cells_matching_no_rule_fall_back_to_the_default_state() {
    let definition = definition(
        &["empty", "alive"],
        vec![RuleDefinition {
            when: When {
                state: Some("alive".to_owned()),
                neighbors: vec![NeighborRequirement {
                    state: "alive".to_owned(),
                    condition: "8".to_owned(),
                }],
            },
            then: Transition {
                state: "alive".to_owned(),
                chance: None,
            },
        }],
    );
    let mut initial = empty_board();
    initial[0] = 1;

    let result = engine_for(&definition)
        .run(&initial, 1, 0)
        .expect("valid run");

    assert!(
        result
            .generation_cells(1)
            .expect("generation")
            .iter()
            .all(|&cell| cell == 0)
    );
}

#[test]
fn three_state_rules_run_as_declared() {
    let definition = definition(
        &["ready", "firing", "refractory"],
        vec![
            rule(Some("firing"), "refractory", None),
            rule(Some("refractory"), "ready", None),
            rule(Some("ready"), "firing", None),
        ],
    );
    let mut initial = empty_board();
    initial[0] = 0;
    initial[1] = 1;
    initial[2] = 2;

    let result = engine_for(&definition)
        .run(&initial, 3, 0)
        .expect("valid run");

    let first = result.generation_cells(1).expect("generation 1");
    assert_eq!([first[0], first[1], first[2]], [1, 2, 0]);

    let third = result.generation_cells(3).expect("generation 3");
    assert_eq!([third[0], third[1], third[2]], [0, 1, 2]);
}

#[test]
fn certain_chance_is_always_applied() {
    let definition = definition(&["empty", "alive"], vec![rule(None, "alive", Some(1.0))]);

    let result = engine_for(&definition)
        .run(&empty_board(), 5, 12_345)
        .expect("valid run");

    assert!(
        result
            .generation_cells(5)
            .expect("generation")
            .iter()
            .all(|&cell| cell == 1)
    );
}

#[test]
fn impossible_chance_is_never_applied() {
    let definition = definition(&["empty", "alive"], vec![rule(None, "alive", Some(0.0))]);

    for seed in [0u64, 1, 9_999] {
        let result = engine_for(&definition)
            .run(&empty_board(), 5, seed)
            .expect("valid run");

        assert!(
            result.history().iter().all(|&cell| cell == 0),
            "chance 0.0 was applied (seed: {seed})"
        );
    }
}

#[test]
fn a_failed_chance_falls_through_to_the_next_rule() {
    let definition = definition(
        &["empty", "red", "blue"],
        vec![rule(None, "red", Some(0.0)), rule(None, "blue", None)],
    );

    let result = engine_for(&definition)
        .run(&empty_board(), 1, 4_242)
        .expect("valid run");

    assert!(
        result
            .generation_cells(1)
            .expect("generation")
            .iter()
            .all(|&cell| cell == 2)
    );
}

#[test]
fn certain_chance_consumes_no_randomness() {
    let with_certain_chance = definition(
        &["empty", "red", "blue"],
        vec![
            rule(None, "red", Some(1.0)),
            rule(Some("red"), "blue", Some(0.5)),
        ],
    );
    let without_chance = definition(
        &["empty", "red", "blue"],
        vec![
            rule(None, "red", None),
            rule(Some("red"), "blue", Some(0.5)),
        ],
    );

    let explicit = engine_for(&with_certain_chance)
        .run(&empty_board(), 6, 777)
        .expect("valid run");
    let omitted = engine_for(&without_chance)
        .run(&empty_board(), 6, 777)
        .expect("valid run");

    assert_eq!(explicit.history(), omitted.history());
}

#[test]
fn the_same_seed_reproduces_the_same_history() {
    let definition = definition(&["empty", "alive"], vec![rule(None, "alive", Some(0.35))]);
    let engine = engine_for(&definition);

    let first = engine.run(&empty_board(), 20, 2_026).expect("valid run");
    let second = engine.run(&empty_board(), 20, 2_026).expect("valid run");

    assert_eq!(first.history(), second.history());
}

#[test]
fn different_seeds_diverge_when_a_rule_is_probabilistic() {
    let definition = definition(&["empty", "alive"], vec![rule(None, "alive", Some(0.5))]);
    let engine = engine_for(&definition);

    let first = engine.run(&empty_board(), 4, 1).expect("valid run");
    let second = engine.run(&empty_board(), 4, 2).expect("valid run");

    assert_ne!(first.history(), second.history());
}

#[test]
fn seeds_do_not_matter_without_probabilistic_rules() {
    let definition = definition(&["empty", "alive"], vec![rule(None, "alive", None)]);
    let engine = engine_for(&definition);

    let first = engine.run(&empty_board(), 8, 0).expect("valid run");
    let second = engine.run(&empty_board(), 8, u64::MAX).expect("valid run");

    assert_eq!(first.history(), second.history());
}

#[test]
fn running_twice_leaves_the_engine_unchanged() {
    let definition = definition(&["empty", "alive"], vec![rule(None, "alive", Some(0.4))]);
    let engine = engine_for(&definition);

    let baseline = engine.run(&empty_board(), 10, 55).expect("valid run");
    let _ = engine.run(&empty_board(), 10, 999).expect("valid run");
    let repeated = engine.run(&empty_board(), 10, 55).expect("valid run");

    assert_eq!(baseline.history(), repeated.history());
}

#[test]
fn state_names_resolve_to_declaration_order_ids() {
    let definition = definition(&["empty", "red", "blue"], Vec::new());

    let engine = engine_for(&definition);

    assert_eq!(engine.state_id("empty"), Some(0));
    assert_eq!(engine.state_id("red"), Some(1));
    assert_eq!(engine.state_id("blue"), Some(2));
    assert_eq!(engine.state_id("green"), None);
    assert_eq!(engine.state_name(2), Some("blue"));
    assert_eq!(engine.state_name(3), None);
    assert_eq!(engine.state_count(), 3);
    assert_eq!(engine.width(), WIDTH);
    assert_eq!(engine.height(), HEIGHT);
}

#[test]
fn run_rejects_invalid_input() {
    let definition = definition(&["empty", "alive"], vec![rule(None, "alive", None)]);
    let engine = engine_for(&definition);

    assert!(engine.run(&[0, 1], 5, 0).is_err());
    assert!(engine.run(&empty_board(), 0, 0).is_err());

    let mut out_of_range = empty_board();
    out_of_range[3] = 7;
    assert!(engine.run(&out_of_range, 5, 0).is_err());
}
