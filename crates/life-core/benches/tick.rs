use std::hint::black_box;

use criterion::{BatchSize, BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use life_core::Universe;

const BOARD_SIZES: [(u32, u32); 3] = [(40, 25), (160, 100), (320, 200)];

fn seeded_universe(width: u32, height: u32) -> Universe {
    let mut universe = Universe::new(width, height).expect("benchmark dimensions are valid");
    let cells = (0..(width * height))
        .map(|index| u8::from((index.wrapping_mul(17).wrapping_add(11)) % 10 < 4))
        .collect::<Vec<_>>();
    universe
        .replace_cells(&cells)
        .expect("benchmark cells are valid");
    universe
}

fn benchmark_tick(criterion: &mut Criterion) {
    let mut group = criterion.benchmark_group("tick");

    for &(width, height) in &BOARD_SIZES {
        let cell_count = u64::from(width) * u64::from(height);
        group.throughput(Throughput::Elements(cell_count));
        group.bench_with_input(
            BenchmarkId::new("board", format!("{width}x{height}")),
            &(width, height),
            |bencher, &(width, height)| {
                bencher.iter_batched_ref(
                    || seeded_universe(width, height),
                    |universe| {
                        universe.tick();
                        black_box(universe.cells());
                    },
                    BatchSize::SmallInput,
                );
            },
        );
    }

    group.finish();
}

criterion_group!(benches, benchmark_tick);
criterion_main!(benches);
