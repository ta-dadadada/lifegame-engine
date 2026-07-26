use life_core::Universe;
use life_rules::{
    BoardDefinition, Definition, Engine, NeighborRequirement, RuleDefinition, StateDefinition,
    Transition, When,
};

const DEAD: &str = "dead";
const ALIVE: &str = "alive";

fn conway_definition(width: u32, height: u32) -> Definition {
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
        statistics: Vec::new(),
    }
}

fn seeded_board(width: u32, height: u32, seed: u32) -> Vec<u8> {
    (0..(width * height))
        .map(|index| {
            let mixed = index.wrapping_mul(2_654_435_761).wrapping_add(seed);
            u8::from((mixed >> 13) % 10 < 4)
        })
        .collect()
}

fn engine_for(width: u32, height: u32) -> Engine {
    Engine::from_definition(&conway_definition(width, height)).expect("valid conway definition")
}

fn board_with(width: u32, height: u32, alive: &[(u32, u32)]) -> Vec<u8> {
    let mut cells = vec![0u8; (width * height) as usize];
    for &(x, y) in alive {
        cells[(y * width + x) as usize] = 1;
    }

    cells
}

fn alive_coordinates(cells: &[u8], width: u32) -> Vec<(u32, u32)> {
    cells
        .iter()
        .enumerate()
        .filter(|&(_, &cell)| cell == 1)
        .map(|(index, _)| {
            let index = index as u32;
            (index % width, index / width)
        })
        .collect()
}

#[test]
fn conway_definition_matches_life_core_for_every_generation() {
    const GENERATIONS: u32 = 100;
    let (width, height) = (37, 23);

    for seed in [1u32, 7, 42, 1_000, 65_535] {
        let initial = seeded_board(width, height, seed);
        let engine = engine_for(width, height);
        let result = engine.run(&initial, GENERATIONS, 0).expect("valid run");

        let mut universe = Universe::new(width, height).expect("valid universe");
        universe.replace_cells(&initial).expect("valid cells");

        for generation in 0..=GENERATIONS {
            let actual = result
                .generation_cells(generation)
                .expect("generation within the history");

            assert_eq!(
                actual,
                universe.cells(),
                "generation {generation} differs (seed: {seed})"
            );

            if generation < GENERATIONS {
                universe.tick();
            }
        }
    }
}

#[test]
fn history_holds_one_more_generation_than_requested() {
    let engine = engine_for(8, 8);
    let initial = seeded_board(8, 8, 3);

    let result = engine.run(&initial, 10, 0).expect("valid run");

    assert_eq!(result.generations(), 10);
    assert_eq!(result.history().len(), 8 * 8 * 11);
    assert_eq!(
        result.generation_cells(0).expect("initial generation"),
        initial.as_slice()
    );
    assert!(result.generation_cells(11).is_none());
}

#[test]
fn block_is_stable() {
    let (width, height) = (6, 6);
    let engine = engine_for(width, height);
    let block = board_with(width, height, &[(2, 2), (3, 2), (2, 3), (3, 3)]);

    let result = engine.run(&block, 8, 0).expect("valid run");

    for generation in 0..=8 {
        assert_eq!(
            result.generation_cells(generation).expect("generation"),
            block.as_slice(),
            "block changed at generation {generation}"
        );
    }
}

#[test]
fn blinker_has_a_two_generation_period() {
    let (width, height) = (7, 7);
    let engine = engine_for(width, height);
    let horizontal = board_with(width, height, &[(2, 3), (3, 3), (4, 3)]);
    let vertical = board_with(width, height, &[(3, 2), (3, 3), (3, 4)]);

    let result = engine.run(&horizontal, 4, 0).expect("valid run");

    assert_eq!(
        result.generation_cells(1).expect("generation 1"),
        vertical.as_slice()
    );
    assert_eq!(
        result.generation_cells(2).expect("generation 2"),
        horizontal.as_slice()
    );
    assert_eq!(
        result.generation_cells(3).expect("generation 3"),
        vertical.as_slice()
    );
    assert_eq!(
        result.generation_cells(4).expect("generation 4"),
        horizontal.as_slice()
    );
}

#[test]
fn glider_moves_one_cell_diagonally_every_four_generations() {
    let (width, height) = (16, 16);
    let engine = engine_for(width, height);
    let glider = [(1, 0), (2, 1), (0, 2), (1, 2), (2, 2)];
    let initial = board_with(width, height, &glider);

    let result = engine.run(&initial, 4, 0).expect("valid run");

    let expected = glider
        .iter()
        .map(|&(x, y)| (x + 1, y + 1))
        .collect::<Vec<_>>();
    let actual = alive_coordinates(result.generation_cells(4).expect("generation 4"), width);

    assert_eq!(actual, expected);
}

#[test]
fn toroidal_boundary_wraps_like_life_core() {
    let (width, height) = (5, 5);
    let engine = engine_for(width, height);
    let corner = board_with(width, height, &[(0, 0), (4, 0), (0, 4)]);

    let result = engine.run(&corner, 6, 0).expect("valid run");

    let mut universe = Universe::new(width, height).expect("valid universe");
    universe.replace_cells(&corner).expect("valid cells");

    for generation in 1..=6 {
        universe.tick();
        assert_eq!(
            result.generation_cells(generation).expect("generation"),
            universe.cells(),
            "wrapped generation {generation} differs"
        );
    }
}
