use life_rules::{
    BoardDefinition, Definition, Engine, NeighborRequirement, RuleDefinition, StateDefinition,
    StatisticKind, Transition, When,
};
use proptest::collection::vec;
use proptest::prelude::*;

const DEAD: &str = "dead";
const ALIVE: &str = "alive";

fn conway_definition(width: u32, height: u32, statistics: Vec<StatisticKind>) -> Definition {
    Definition {
        board: BoardDefinition { width, height },
        states: vec![
            StateDefinition {
                name: DEAD.to_owned(),
            },
            StateDefinition {
                name: ALIVE.to_owned(),
            },
        ],
        rules: vec![
            RuleDefinition {
                when: When {
                    state: Some(ALIVE.to_owned()),
                    neighbors: vec![NeighborRequirement {
                        state: ALIVE.to_owned(),
                        condition: "2..3".to_owned(),
                    }],
                },
                then: Transition {
                    state: ALIVE.to_owned(),
                    chance: None,
                },
            },
            RuleDefinition {
                when: When {
                    state: Some(DEAD.to_owned()),
                    neighbors: vec![NeighborRequirement {
                        state: ALIVE.to_owned(),
                        condition: "3".to_owned(),
                    }],
                },
                then: Transition {
                    state: ALIVE.to_owned(),
                    chance: None,
                },
            },
        ],
        default_state: DEAD.to_owned(),
        statistics,
    }
}

fn valid_run() -> impl Strategy<Value = (u32, u32, Vec<u8>, u32, u64)> {
    (1u32..13, 1u32..13).prop_flat_map(|(width, height)| {
        let cells = (width * height) as usize;
        (
            Just(width),
            Just(height),
            vec(0u8..=1, cells),
            1u32..12,
            any::<u64>(),
        )
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    #[test]
    fn the_same_input_always_produces_the_same_history(
        (width, height, initial, generations, seed) in valid_run(),
    ) {
        let definition = conway_definition(width, height, vec![
            StatisticKind::PopulationByState,
            StatisticKind::PopulationSeries,
        ]);
        let engine = Engine::from_definition(&definition).expect("valid definition");

        let first = engine
            .run(&initial, generations, seed)
            .expect("valid run");
        let second = engine
            .run(&initial, generations, seed)
            .expect("valid run");

        prop_assert_eq!(first.history(), second.history());
        prop_assert_eq!(
            first.statistics().clone(),
            second.statistics().clone()
        );
    }

    #[test]
    fn history_length_matches_the_generation_count(
        (width, height, initial, generations, seed) in valid_run(),
    ) {
        let definition = conway_definition(width, height, Vec::new());
        let engine = Engine::from_definition(&definition).expect("valid definition");

        let result = engine
            .run(&initial, generations, seed)
            .expect("valid run");

        let expected_len = ((generations + 1) * width * height) as usize;
        prop_assert_eq!(result.history().len(), expected_len);
    }

    #[test]
    fn every_cell_stays_within_the_declared_states(
        (width, height, initial, generations, seed) in valid_run(),
    ) {
        let definition = conway_definition(width, height, Vec::new());
        let engine = Engine::from_definition(&definition).expect("valid definition");

        let result = engine
            .run(&initial, generations, seed)
            .expect("valid run");

        prop_assert!(result.history().iter().all(|&cell| cell < 2));
    }

    #[test]
    fn generation_cells_covers_exactly_the_history(
        (width, height, initial, generations, seed) in valid_run(),
    ) {
        let definition = conway_definition(width, height, Vec::new());
        let engine = Engine::from_definition(&definition).expect("valid definition");

        let result = engine
            .run(&initial, generations, seed)
            .expect("valid run");

        for g in 0..=generations {
            prop_assert!(
                result.generation_cells(g).is_some(),
                "generation {} should exist",
                g
            );
        }

        prop_assert!(
            result.generation_cells(generations + 1).is_none(),
            "generation {} should not exist",
            generations + 1
        );

        let initial_gen = result
            .generation_cells(0)
            .expect("generation 0 exists");
        prop_assert_eq!(initial_gen, initial.as_slice());
    }

    #[test]
    fn population_series_totals_match_the_board_size(
        (width, height, initial, generations, seed) in valid_run(),
    ) {
        let definition = conway_definition(width, height, vec![StatisticKind::PopulationSeries]);
        let engine = Engine::from_definition(&definition).expect("valid definition");

        let result = engine
            .run(&initial, generations, seed)
            .expect("valid run");

        let series = result
            .statistics()
            .population_series()
            .expect("population series requested");

        prop_assert_eq!(series.state_count(), 2);
        prop_assert_eq!(series.generation_count() as u32, generations + 1);

        let total_cells = width * height;

        for g in 0..=generations {
            let counts = series
                .generation(g as usize)
                .expect("generation exists in series");
            let sum: u32 = counts.iter().sum();
            prop_assert_eq!(sum, total_cells, "generation {} sum mismatch", g);
        }
    }

    #[test]
    fn population_by_state_matches_the_final_generation(
        (width, height, initial, generations, seed) in valid_run(),
    ) {
        let definition = conway_definition(width, height, vec![StatisticKind::PopulationByState]);
        let engine = Engine::from_definition(&definition).expect("valid definition");

        let result = engine
            .run(&initial, generations, seed)
            .expect("valid run");

        let by_state = result
            .statistics()
            .population_by_state()
            .expect("population by state requested");

        let final_gen = result
            .generation_cells(generations)
            .expect("final generation exists");

        let mut manual_count = vec![0u32; 2];
        for &cell in final_gen {
            manual_count[usize::from(cell)] += 1;
        }

        prop_assert_eq!(by_state, manual_count.as_slice());
    }

    #[test]
    fn seeds_do_not_change_a_deterministic_definition(
        (width, height, initial, generations, seed1) in valid_run(),
        seed2 in any::<u64>(),
    ) {
        let definition = conway_definition(width, height, Vec::new());
        let engine = Engine::from_definition(&definition).expect("valid definition");

        let first = engine
            .run(&initial, generations, seed1)
            .expect("valid run");
        let second = engine
            .run(&initial, generations, seed2)
            .expect("valid run");

        prop_assert_eq!(first.history(), second.history());
    }
}
