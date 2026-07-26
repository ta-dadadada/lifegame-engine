use life_rules::{
    BoardDefinition, Definition, Engine, NeighborRequirement, RuleDefinition, StateDefinition,
    StatisticKind, Transition, When,
};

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

fn board_with(width: u32, height: u32, alive: &[(u32, u32)]) -> Vec<u8> {
    let mut cells = vec![0u8; (width * height) as usize];
    for &(x, y) in alive {
        cells[(y * width + x) as usize] = 1;
    }

    cells
}

const ALL_STATISTICS: [StatisticKind; 8] = [
    StatisticKind::PopulationByState,
    StatisticKind::PopulationSeries,
    StatisticKind::PeakPopulation,
    StatisticKind::BirthsTotal,
    StatisticKind::DeathsTotal,
    StatisticKind::StabilizedAt,
    StatisticKind::CycleLength,
    StatisticKind::LargestCluster,
];

#[test]
fn unrequested_statistics_are_absent() {
    let definition = conway_definition(8, 8, Vec::new());
    let engine = Engine::from_definition(&definition).expect("valid definition");

    let statistics = engine
        .run(&board_with(8, 8, &[(1, 1)]), 3, 0)
        .expect("valid run")
        .statistics()
        .clone();

    assert!(statistics.population_by_state().is_none());
    assert!(statistics.population_series().is_none());
    assert!(statistics.peak_population().is_none());
    assert!(statistics.births_total().is_none());
    assert!(statistics.deaths_total().is_none());
    assert!(statistics.stabilized_at().is_none());
    assert!(statistics.cycle_length().is_none());
    assert!(statistics.largest_cluster().is_none());
}

#[test]
fn requested_statistics_are_present() {
    let definition = conway_definition(8, 8, ALL_STATISTICS.to_vec());
    let engine = Engine::from_definition(&definition).expect("valid definition");

    let result = engine
        .run(&board_with(8, 8, &[(1, 1), (2, 1), (3, 1)]), 4, 0)
        .expect("valid run");
    let statistics = result.statistics();

    assert!(statistics.population_by_state().is_some());
    assert!(statistics.population_series().is_some());
    assert!(statistics.peak_population().is_some());
    assert!(statistics.births_total().is_some());
    assert!(statistics.deaths_total().is_some());
    assert!(statistics.stabilized_at().is_some());
    assert!(statistics.cycle_length().is_some());
    assert!(statistics.largest_cluster().is_some());
}

#[test]
fn population_by_state_sums_to_the_cell_count() {
    let definition = conway_definition(9, 7, vec![StatisticKind::PopulationByState]);
    let engine = Engine::from_definition(&definition).expect("valid definition");

    let result = engine
        .run(&board_with(9, 7, &[(1, 1), (2, 1), (3, 1)]), 5, 0)
        .expect("valid run");

    let counts = result
        .statistics()
        .population_by_state()
        .expect("population by state");
    assert_eq!(counts.iter().sum::<u32>(), 9 * 7);
}

#[test]
fn population_series_covers_every_generation() {
    let definition = conway_definition(6, 6, vec![StatisticKind::PopulationSeries]);
    let engine = Engine::from_definition(&definition).expect("valid definition");

    let result = engine
        .run(&board_with(6, 6, &[(1, 1), (2, 1), (3, 1)]), 7, 0)
        .expect("valid run");

    let series = result
        .statistics()
        .population_series()
        .expect("population series");
    assert_eq!(series.state_count(), 2);
    assert_eq!(series.generation_count(), 8);
    assert_eq!(series.counts().len(), 8 * 2);

    for generation in 0..8 {
        let counts = series.generation(generation).expect("generation counts");
        assert_eq!(counts.iter().sum::<u32>(), 6 * 6);
    }

    assert_eq!(series.generation(0).expect("initial")[1], 3);
    assert!(series.generation(8).is_none());
}

#[test]
fn peak_population_reports_the_largest_generation() {
    let definition = conway_definition(10, 10, vec![StatisticKind::PeakPopulation]);
    let engine = Engine::from_definition(&definition).expect("valid definition");
    let block = board_with(10, 10, &[(2, 2), (3, 2), (2, 3), (3, 3)]);

    let result = engine.run(&block, 5, 0).expect("valid run");

    let peak = result
        .statistics()
        .peak_population()
        .expect("peak population");
    assert_eq!(peak.population, 4);
    assert_eq!(peak.generation, 0);
}

#[test]
fn births_and_deaths_count_transitions_with_the_empty_state() {
    let definition = conway_definition(
        7,
        7,
        vec![StatisticKind::BirthsTotal, StatisticKind::DeathsTotal],
    );
    let engine = Engine::from_definition(&definition).expect("valid definition");
    let blinker = board_with(7, 7, &[(2, 3), (3, 3), (4, 3)]);

    let result = engine.run(&blinker, 4, 0).expect("valid run");
    let statistics = result.statistics();

    assert_eq!(statistics.births_total(), Some(8));
    assert_eq!(statistics.deaths_total(), Some(8));
}

#[test]
fn a_still_life_never_changes_and_records_no_transitions() {
    let definition = conway_definition(
        8,
        8,
        vec![StatisticKind::BirthsTotal, StatisticKind::DeathsTotal],
    );
    let engine = Engine::from_definition(&definition).expect("valid definition");
    let block = board_with(8, 8, &[(2, 2), (3, 2), (2, 3), (3, 3)]);

    let result = engine.run(&block, 10, 0).expect("valid run");
    let statistics = result.statistics();

    assert_eq!(statistics.births_total(), Some(0));
    assert_eq!(statistics.deaths_total(), Some(0));
}

#[test]
fn a_still_life_stabilizes_at_the_first_generation() {
    let definition = conway_definition(8, 8, vec![StatisticKind::StabilizedAt]);
    let engine = Engine::from_definition(&definition).expect("valid definition");
    let block = board_with(8, 8, &[(2, 2), (3, 2), (2, 3), (3, 3)]);

    let result = engine.run(&block, 6, 0).expect("valid run");

    assert_eq!(result.statistics().stabilized_at(), Some(Some(1)));
}

#[test]
fn an_oscillator_never_stabilizes() {
    let definition = conway_definition(7, 7, vec![StatisticKind::StabilizedAt]);
    let engine = Engine::from_definition(&definition).expect("valid definition");
    let blinker = board_with(7, 7, &[(2, 3), (3, 3), (4, 3)]);

    let result = engine.run(&blinker, 9, 0).expect("valid run");

    assert_eq!(result.statistics().stabilized_at(), Some(None));
}

#[test]
fn a_blinker_has_a_cycle_length_of_two() {
    let definition = conway_definition(7, 7, vec![StatisticKind::CycleLength]);
    let engine = Engine::from_definition(&definition).expect("valid definition");
    let blinker = board_with(7, 7, &[(2, 3), (3, 3), (4, 3)]);

    let result = engine.run(&blinker, 9, 0).expect("valid run");

    assert_eq!(result.statistics().cycle_length(), Some(Some(2)));
}

#[test]
fn a_still_life_has_a_cycle_length_of_one() {
    let definition = conway_definition(8, 8, vec![StatisticKind::CycleLength]);
    let engine = Engine::from_definition(&definition).expect("valid definition");
    let block = board_with(8, 8, &[(2, 2), (3, 2), (2, 3), (3, 3)]);

    let result = engine.run(&block, 6, 0).expect("valid run");

    assert_eq!(result.statistics().cycle_length(), Some(Some(1)));
}

#[test]
fn largest_cluster_measures_the_biggest_connected_group() {
    let definition = conway_definition(12, 12, vec![StatisticKind::LargestCluster]);
    let engine = Engine::from_definition(&definition).expect("valid definition");
    let block = board_with(12, 12, &[(2, 2), (3, 2), (2, 3), (3, 3)]);

    let result = engine.run(&block, 3, 0).expect("valid run");

    assert_eq!(result.statistics().largest_cluster(), Some(4));
}

#[test]
fn largest_cluster_is_zero_on_an_empty_board() {
    let definition = conway_definition(8, 8, vec![StatisticKind::LargestCluster]);
    let engine = Engine::from_definition(&definition).expect("valid definition");

    let result = engine
        .run(&board_with(8, 8, &[(1, 1)]), 2, 0)
        .expect("valid run");

    assert_eq!(result.statistics().largest_cluster(), Some(0));
}
