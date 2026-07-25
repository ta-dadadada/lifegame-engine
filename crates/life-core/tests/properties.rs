use life_core::Universe;
use proptest::collection::vec;
use proptest::prelude::*;

fn valid_board() -> impl Strategy<Value = (u32, u32, Vec<u8>)> {
    (1u32..33, 1u32..33).prop_flat_map(|(width, height)| {
        let cell_count = (width * height) as usize;
        vec(0u8..=1, cell_count).prop_map(move |cells| (width, height, cells))
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    #[test]
    fn clear_restores_the_initial_empty_state(
        (width, height, cells) in valid_board(),
    ) {
        let mut universe = Universe::new(width, height).expect("generated dimensions are valid");
        universe
            .replace_cells(&cells)
            .expect("generated cells are valid");
        universe.tick();

        universe.clear();

        prop_assert_eq!(universe.width(), width);
        prop_assert_eq!(universe.height(), height);
        prop_assert_eq!(universe.generation(), 0);
        prop_assert_eq!(universe.population(), 0);
        prop_assert!(universe.cells().iter().all(|&cell| cell == 0));
    }

    #[test]
    fn replace_cells_roundtrips_valid_cell_arrays(
        (width, height, cells) in valid_board(),
    ) {
        let mut universe = Universe::new(width, height).expect("generated dimensions are valid");

        universe
            .replace_cells(&cells)
            .expect("generated cells are valid");

        prop_assert_eq!(universe.cells(), cells.as_slice());
        prop_assert_eq!(
            universe.population(),
            cells.iter().filter(|&&cell| cell == 1).count(),
        );
        prop_assert_eq!(universe.generation(), 0);
    }

    #[test]
    fn tick_preserves_board_invariants(
        (width, height, cells) in valid_board(),
    ) {
        let mut universe = Universe::new(width, height).expect("generated dimensions are valid");
        universe
            .replace_cells(&cells)
            .expect("generated cells are valid");

        universe.tick();

        prop_assert_eq!(universe.width(), width);
        prop_assert_eq!(universe.height(), height);
        prop_assert_eq!(universe.cells().len(), cells.len());
        prop_assert!(universe.cells().iter().all(|&cell| cell <= 1));
        prop_assert_eq!(universe.generation(), 1);
    }
}
