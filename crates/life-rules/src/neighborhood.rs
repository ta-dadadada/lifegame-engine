//! 近傍セルの状態別カウントを計算する。

/// 状態数の上限。近傍カウント配列の大きさを抑えるために設ける。
pub(crate) const MAX_STATES: usize = 16;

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

/// 近傍8セルの状態別カウントを`counts`へ書き込む。
///
/// 盤面はトーラスとして扱い、端を越えた参照は反対側へ回り込む。
/// `counts`は呼び出し側が確保した固定長配列で、毎回0で埋めてから加算する。
pub(crate) fn count_neighbors(
    cells: &[u8],
    width: usize,
    height: usize,
    x: usize,
    y: usize,
    counts: &mut [u32; MAX_STATES],
) {
    let width = width as isize;
    let height = height as isize;
    let x = x as isize;
    let y = y as isize;

    counts.fill(0);

    for (offset_x, offset_y) in NEIGHBOR_OFFSETS {
        let neighbor_x = (x + offset_x).rem_euclid(width) as usize;
        let neighbor_y = (y + offset_y).rem_euclid(height) as usize;
        let state = cells[neighbor_y * width as usize + neighbor_x];
        counts[state as usize] += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::{MAX_STATES, count_neighbors};

    #[test]
    fn center_cell_of_3x3_mixed_state_board() {
        let cells = [1, 0, 1, 0, 2, 1, 1, 1, 0];
        let width = 3;
        let height = 3;
        let mut counts = [0u32; MAX_STATES];

        count_neighbors(&cells, width, height, 1, 1, &mut counts);

        assert_eq!(counts[0], 3);
        assert_eq!(counts[1], 5);
        assert_eq!(counts[2], 0);
    }

    #[test]
    fn corner_cell_wraps_on_3x3_board() {
        let cells = [0, 1, 2, 1, 0, 1, 2, 1, 0];
        let width = 3;
        let height = 3;
        let mut counts = [0u32; MAX_STATES];

        count_neighbors(&cells, width, height, 0, 0, &mut counts);

        assert_eq!(counts[0], 2);
        assert_eq!(counts[1], 4);
        assert_eq!(counts[2], 2);
    }

    #[test]
    fn counts_always_sum_to_eight_on_1x1_board() {
        let cells = [1];
        let width = 1;
        let height = 1;
        let mut counts = [0u32; MAX_STATES];

        count_neighbors(&cells, width, height, 0, 0, &mut counts);

        let sum: u32 = counts.iter().sum();
        assert_eq!(sum, 8);
    }

    #[test]
    fn counts_always_sum_to_eight_on_1x5_board() {
        let cells = [0, 1, 0, 1, 0];
        let width = 1;
        let height = 5;
        let mut counts = [0u32; MAX_STATES];

        count_neighbors(&cells, width, height, 0, 0, &mut counts);

        let sum: u32 = counts.iter().sum();
        assert_eq!(sum, 8);
    }

    #[test]
    fn counts_always_sum_to_eight_on_2x2_board() {
        let cells = [0, 1, 1, 0];
        let width = 2;
        let height = 2;
        let mut counts = [0u32; MAX_STATES];

        count_neighbors(&cells, width, height, 0, 0, &mut counts);

        let sum: u32 = counts.iter().sum();
        assert_eq!(sum, 8);
    }

    #[test]
    fn counts_always_sum_to_eight_on_3x3_board() {
        let cells = [1, 0, 1, 0, 2, 1, 1, 1, 0];
        let width = 3;
        let height = 3;
        let mut counts = [0u32; MAX_STATES];

        count_neighbors(&cells, width, height, 1, 1, &mut counts);

        let sum: u32 = counts.iter().sum();
        assert_eq!(sum, 8);
    }

    #[test]
    fn uniform_state_board_all_cells_are_state_zero() {
        let cells = [0, 0, 0, 0, 0, 0, 0, 0, 0];
        let width = 3;
        let height = 3;
        let mut counts = [0u32; MAX_STATES];

        count_neighbors(&cells, width, height, 1, 1, &mut counts);

        assert_eq!(counts[0], 8);
        assert!(counts[1..].iter().all(|&count| count == 0));
    }

    #[test]
    fn multi_state_board_verifies_each_bucket_independently() {
        let cells = [0, 1, 2, 1, 0, 2, 2, 2, 1];
        let width = 3;
        let height = 3;
        let mut counts = [0u32; MAX_STATES];

        count_neighbors(&cells, width, height, 1, 1, &mut counts);

        assert_eq!(counts[0], 1);
        assert_eq!(counts[1], 3);
        assert_eq!(counts[2], 4);
        assert!(counts[3..].iter().all(|&count| count == 0));
    }

    #[test]
    fn array_is_properly_zeroed_between_calls() {
        let cells = [1, 1, 1, 1, 1, 1, 1, 1, 1];
        let width = 3;
        let height = 3;
        let mut counts = [0u32; MAX_STATES];

        count_neighbors(&cells, width, height, 1, 1, &mut counts);

        assert_eq!(counts[1], 8);
        assert_eq!(counts[0], 0);

        let cells_second = [0, 0, 0, 0, 0, 0, 0, 0, 0];

        count_neighbors(&cells_second, width, height, 1, 1, &mut counts);

        assert_eq!(counts[0], 8);
        assert_eq!(counts[1], 0);
    }
}
