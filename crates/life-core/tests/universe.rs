use life_core::{CoordinateError, InvalidCellsError, Universe, UniverseError};
use std::error::Error;

fn cell(universe: &Universe, x: u32, y: u32) -> u8 {
    universe.cells()[(y * universe.width() + x) as usize]
}

fn set_alive(universe: &mut Universe, coordinates: &[(u32, u32)]) {
    for &(x, y) in coordinates {
        universe.set_cell(x, y, true).expect("in-bounds cell");
    }
}

fn snapshot(universe: &Universe) -> (u32, u32, u64, usize, Vec<u8>) {
    (
        universe.width(),
        universe.height(),
        universe.generation(),
        universe.population(),
        universe.cells().to_vec(),
    )
}

fn new_error(width: u32, height: u32) -> UniverseError {
    match Universe::new(width, height) {
        Ok(_) => panic!("expected universe creation to fail"),
        Err(error) => error,
    }
}

#[test]
fn public_errors_implement_standard_error_traits() {
    fn assert_error<T: Error + Clone + PartialEq + Eq>() {}

    assert_error::<UniverseError>();
    assert_error::<CoordinateError>();
    assert_error::<InvalidCellsError>();
}

#[test]
fn new_universe_is_empty_at_generation_zero() {
    let universe = Universe::new(4, 3).expect("valid universe");

    assert_eq!(universe.width(), 4);
    assert_eq!(universe.height(), 3);
    assert_eq!(universe.generation(), 0);
    assert_eq!(universe.population(), 0);
    assert_eq!(universe.cells(), &[0; 12]);
}

#[test]
fn empty_universe_stays_empty() {
    let mut universe = Universe::new(4, 4).expect("valid universe");

    universe.tick();

    assert_eq!(universe.population(), 0);
    assert_eq!(universe.generation(), 1);
}

#[test]
fn rejects_zero_dimensions() {
    assert_eq!(
        new_error(0, 3),
        UniverseError::ZeroDimension {
            width: 0,
            height: 3
        }
    );
    assert_eq!(
        new_error(3, 0),
        UniverseError::ZeroDimension {
            width: 3,
            height: 0
        }
    );
}

#[test]
fn rejects_universe_above_the_cell_limit() {
    assert_eq!(
        new_error(4_097, 4_096),
        UniverseError::TooManyCells {
            requested: 16_781_312,
            maximum: 16_777_216,
        }
    );
}

#[test]
fn isolated_cell_dies() {
    let mut universe = Universe::new(5, 5).expect("valid universe");
    set_alive(&mut universe, &[(2, 2)]);

    universe.tick();

    assert_eq!(cell(&universe, 2, 2), 0);
}

#[test]
fn overcrowded_cell_dies() {
    let mut universe = Universe::new(5, 5).expect("valid universe");
    set_alive(&mut universe, &[(2, 2), (1, 1), (2, 1), (3, 1), (1, 2)]);

    universe.tick();

    assert_eq!(cell(&universe, 2, 2), 0);
}

#[test]
fn live_cell_survives_with_two_or_three_neighbors() {
    let mut with_two = Universe::new(5, 5).expect("valid universe");
    set_alive(&mut with_two, &[(2, 2), (1, 2), (3, 2)]);

    let mut with_three = Universe::new(5, 5).expect("valid universe");
    set_alive(&mut with_three, &[(2, 2), (1, 2), (3, 2), (2, 1)]);

    with_two.tick();
    with_three.tick();

    assert_eq!(cell(&with_two, 2, 2), 1);
    assert_eq!(cell(&with_three, 2, 2), 1);
}

#[test]
fn dead_cell_is_born_with_three_neighbors() {
    let mut universe = Universe::new(5, 5).expect("valid universe");
    set_alive(&mut universe, &[(1, 2), (2, 1), (3, 2)]);

    universe.tick();

    assert_eq!(cell(&universe, 2, 2), 1);
}

#[test]
fn block_is_stable() {
    let mut universe = Universe::new(6, 6).expect("valid universe");
    let block = [(2, 2), (3, 2), (2, 3), (3, 3)];
    set_alive(&mut universe, &block);
    let before = universe.cells().to_vec();

    universe.tick();

    assert_eq!(universe.cells(), before);
}

#[test]
fn blinker_has_a_two_generation_period() {
    let mut universe = Universe::new(5, 5).expect("valid universe");
    set_alive(&mut universe, &[(1, 2), (2, 2), (3, 2)]);
    let initial = universe.cells().to_vec();

    universe.tick();
    assert_eq!(cell(&universe, 2, 1), 1);
    assert_eq!(cell(&universe, 2, 2), 1);
    assert_eq!(cell(&universe, 2, 3), 1);

    universe.tick();
    assert_eq!(universe.cells(), initial);
}

#[test]
fn toroidal_boundary_wraps_across_each_edge_and_corner() {
    let mut horizontal = Universe::new(5, 5).expect("valid universe");
    set_alive(&mut horizontal, &[(4, 1), (4, 2), (4, 3)]);

    let mut vertical = Universe::new(5, 5).expect("valid universe");
    set_alive(&mut vertical, &[(1, 4), (2, 4), (3, 4)]);

    let mut corner = Universe::new(5, 5).expect("valid universe");
    set_alive(&mut corner, &[(4, 4), (0, 4), (4, 0)]);

    horizontal.tick();
    vertical.tick();
    corner.tick();

    assert_eq!(cell(&horizontal, 0, 2), 1);
    assert_eq!(cell(&vertical, 2, 0), 1);
    assert_eq!(cell(&corner, 0, 0), 1);
}

#[test]
fn small_torus_counts_each_relative_neighbor_position() {
    let mut universe = Universe::new(1, 1).expect("valid universe");
    universe.set_cell(0, 0, true).expect("in-bounds cell");

    universe.tick();

    assert_eq!(universe.cells(), &[0]);
}

#[test]
fn set_and_toggle_cell_preserve_generation() {
    let mut universe = Universe::new(3, 3).expect("valid universe");
    universe.tick();

    universe.set_cell(1, 1, true).expect("in-bounds cell");
    assert_eq!(cell(&universe, 1, 1), 1);
    universe.toggle_cell(1, 1).expect("in-bounds cell");

    assert_eq!(cell(&universe, 1, 1), 0);
    assert_eq!(universe.generation(), 1);
}

#[test]
fn coordinate_error_does_not_change_the_universe() {
    let mut universe = Universe::new(3, 2).expect("valid universe");
    set_alive(&mut universe, &[(1, 1)]);
    let before = snapshot(&universe);

    assert_eq!(
        universe.set_cell(3, 1, true),
        Err(CoordinateError::OutOfBounds {
            x: 3,
            y: 1,
            width: 3,
            height: 2,
        })
    );
    assert_eq!(snapshot(&universe), before);

    assert_eq!(
        universe.toggle_cell(1, 2),
        Err(CoordinateError::OutOfBounds {
            x: 1,
            y: 2,
            width: 3,
            height: 2,
        })
    );
    assert_eq!(snapshot(&universe), before);
}

#[test]
fn clear_empties_both_buffers_and_resets_generation() {
    let mut universe = Universe::new(5, 5).expect("valid universe");
    set_alive(&mut universe, &[(1, 2), (2, 2), (3, 2)]);
    universe.tick();

    universe.clear();

    assert_eq!(universe.population(), 0);
    assert_eq!(universe.generation(), 0);
    universe.tick();
    assert_eq!(universe.population(), 0);
}

#[test]
fn replace_cells_replaces_the_board_and_resets_generation() {
    let mut universe = Universe::new(3, 2).expect("valid universe");
    universe.tick();
    let replacement = [1, 0, 1, 0, 1, 0];

    universe
        .replace_cells(&replacement)
        .expect("valid replacement");

    assert_eq!(universe.cells(), replacement);
    assert_eq!(universe.population(), 3);
    assert_eq!(universe.generation(), 0);
}

#[test]
fn invalid_replacement_does_not_change_the_universe() {
    let mut universe = Universe::new(3, 2).expect("valid universe");
    set_alive(&mut universe, &[(1, 1)]);
    let before = snapshot(&universe);

    assert_eq!(
        universe.replace_cells(&[0, 1]),
        Err(InvalidCellsError::LengthMismatch {
            expected: 6,
            actual: 2,
        })
    );
    assert_eq!(snapshot(&universe), before);

    assert_eq!(
        universe.replace_cells(&[0, 1, 0, 0, 2, 0]),
        Err(InvalidCellsError::InvalidValue { index: 4, value: 2 })
    );
    assert_eq!(snapshot(&universe), before);
}
