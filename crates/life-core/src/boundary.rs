#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Boundary {
    Toroidal,
}

impl Boundary {
    pub(crate) fn neighbor_count(
        self,
        cells: &[u8],
        width: usize,
        height: usize,
        x: usize,
        y: usize,
    ) -> u8 {
        match self {
            Self::Toroidal => toroidal_neighbor_count(cells, width, height, x, y),
        }
    }
}

const NEIGHBOR_OFFSETS: [(isize, isize); 8] = [
    (-1, -1),
    (0, -1),
    (1, -1),
    (-1, 0),
    (1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
];

fn toroidal_neighbor_count(cells: &[u8], width: usize, height: usize, x: usize, y: usize) -> u8 {
    let width = width as isize;
    let height = height as isize;
    let x = x as isize;
    let y = y as isize;

    NEIGHBOR_OFFSETS
        .iter()
        .map(|(offset_x, offset_y)| {
            let neighbor_x = (x + offset_x).rem_euclid(width) as usize;
            let neighbor_y = (y + offset_y).rem_euclid(height) as usize;
            cells[neighbor_y * width as usize + neighbor_x]
        })
        .sum()
}
