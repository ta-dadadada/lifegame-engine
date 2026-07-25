#![cfg(target_arch = "wasm32")]

use life_wasm::Universe;
use wasm_bindgen_test::wasm_bindgen_test;

#[wasm_bindgen_test]
fn exposes_the_minimum_universe_api() {
    let mut universe = Universe::new(5, 5).expect("valid dimensions");

    assert_eq!(universe.width(), 5);
    assert_eq!(universe.height(), 5);
    assert_eq!(universe.generation(), 0);
    assert_eq!(universe.population(), 0);
    assert_eq!(universe.cells_len(), 25);
    let _cells_ptr = universe.cells_ptr();

    universe.set_cell(1, 2, true).expect("valid coordinate");
    universe.set_cell(2, 2, true).expect("valid coordinate");
    universe.set_cell(3, 2, true).expect("valid coordinate");
    assert_eq!(universe.population(), 3);

    universe.tick();
    assert_eq!(universe.generation(), 1);
    assert_eq!(universe.population(), 3);

    universe
        .toggle_cell(2, 1)
        .expect("valid coordinate after tick");
    assert_eq!(universe.population(), 2);

    universe.clear();
    assert_eq!(universe.generation(), 0);
    assert_eq!(universe.population(), 0);
}

#[wasm_bindgen_test]
fn converts_core_errors_at_the_wasm_boundary() {
    assert!(Universe::new(0, 5).is_err());

    let mut universe = Universe::new(5, 5).expect("valid dimensions");
    assert!(universe.set_cell(5, 0, true).is_err());
    assert!(universe.toggle_cell(0, 5).is_err());
}

#[wasm_bindgen_test]
fn replaces_the_board_from_a_typed_array() {
    let mut universe = Universe::new(3, 2).expect("valid dimensions");
    universe.tick();

    universe
        .replace_cells(vec![1, 0, 1, 0, 1, 0].into_boxed_slice())
        .expect("valid cells");

    assert_eq!(universe.generation(), 0);
    assert_eq!(universe.population(), 3);
    assert_eq!(universe.cells_len(), 6);
}

#[wasm_bindgen_test]
fn rejects_invalid_replacement_arrays() {
    let mut universe = Universe::new(3, 2).expect("valid dimensions");

    assert!(
        universe
            .replace_cells(vec![0, 1].into_boxed_slice())
            .is_err()
    );
    assert!(
        universe
            .replace_cells(vec![0, 0, 0, 0, 0, 2].into_boxed_slice())
            .is_err()
    );
    assert_eq!(universe.generation(), 0);
    assert_eq!(universe.population(), 0);
}
