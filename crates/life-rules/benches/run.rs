use std::hint::black_box;

use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use life_rules::{
    BoardDefinition, Definition, Engine, NeighborRequirement, RuleDefinition, StateDefinition,
    StatisticKind, Transition, When,
};

const BOARD_SIZES: [(u32, u32); 3] = [(40, 25), (160, 100), (320, 200)];
const GENERATIONS: u32 = 100;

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

fn seeded_board(width: u32, height: u32) -> Vec<u8> {
    (0..(width * height))
        .map(|index| u8::from((index.wrapping_mul(17).wrapping_add(11)) % 10 < 4))
        .collect()
}

fn benchmark_run(criterion: &mut Criterion) {
    let mut group = criterion.benchmark_group("run");

    for &(width, height) in &BOARD_SIZES {
        let cell_count = u64::from(width) * u64::from(height);
        group.throughput(Throughput::Elements(cell_count * GENERATIONS as u64));
        group.bench_with_input(
            BenchmarkId::new("board", format!("{width}x{height}")),
            &(width, height),
            |bencher, &(width, height)| {
                let definition = conway_definition(width, height, Vec::new());
                let engine = Engine::from_definition(&definition).expect("valid definition");
                let initial = seeded_board(width, height);

                bencher.iter(|| {
                    let result = engine.run(&initial, GENERATIONS, 0).expect("valid run");
                    black_box(result);
                });
            },
        );
    }

    group.finish();
}

fn benchmark_run_with_chance(criterion: &mut Criterion) {
    let mut group = criterion.benchmark_group("run_with_chance");
    let width = 160;
    let height = 100;

    let cell_count = u64::from(width) * u64::from(height);
    group.throughput(Throughput::Elements(cell_count * GENERATIONS as u64));

    group.bench_function("probabilistic", |bencher| {
        let mut definition = conway_definition(width, height, Vec::new());
        definition.rules.push(RuleDefinition {
            when: When {
                state: Some(ALIVE.to_owned()),
                neighbors: vec![],
            },
            then: Transition {
                state: DEAD.to_owned(),
                chance: Some(0.5),
            },
        });

        let engine = Engine::from_definition(&definition).expect("valid definition");
        let initial = seeded_board(width, height);

        bencher.iter(|| {
            let result = engine.run(&initial, GENERATIONS, 0).expect("valid run");
            black_box(result);
        });
    });

    group.finish();
}

fn benchmark_run_with_statistics(criterion: &mut Criterion) {
    let mut group = criterion.benchmark_group("run_with_statistics");
    let width = 160;
    let height = 100;

    let cell_count = u64::from(width) * u64::from(height);
    group.throughput(Throughput::Elements(cell_count * GENERATIONS as u64));

    group.bench_function("none", |bencher| {
        let definition = conway_definition(width, height, Vec::new());
        let engine = Engine::from_definition(&definition).expect("valid definition");
        let initial = seeded_board(width, height);

        bencher.iter(|| {
            let result = engine.run(&initial, GENERATIONS, 0).expect("valid run");
            black_box(result);
        });
    });

    group.bench_function("all", |bencher| {
        let all_statistics = vec![
            StatisticKind::PopulationByState,
            StatisticKind::PopulationSeries,
            StatisticKind::PeakPopulation,
            StatisticKind::BirthsTotal,
            StatisticKind::DeathsTotal,
            StatisticKind::StabilizedAt,
            StatisticKind::CycleLength,
            StatisticKind::LargestCluster,
        ];
        let definition = conway_definition(width, height, all_statistics);
        let engine = Engine::from_definition(&definition).expect("valid definition");
        let initial = seeded_board(width, height);

        bencher.iter(|| {
            let result = engine.run(&initial, GENERATIONS, 0).expect("valid run");
            black_box(result);
        });
    });

    group.finish();
}

criterion_group!(
    benches,
    benchmark_run,
    benchmark_run_with_chance,
    benchmark_run_with_statistics
);
criterion_main!(benches);
