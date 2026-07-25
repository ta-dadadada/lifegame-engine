use std::mem;

use crate::boundary::Boundary;
use crate::error::{CoordinateError, InvalidCellsError, UniverseError};
use crate::rule::Rule;

const MAX_CELLS: usize = 16_777_216;

/// ライフゲームの盤面と現在のシミュレーション状態。
pub struct Universe {
    width: u32,
    height: u32,
    generation: u64,
    current: Vec<u8>,
    next: Vec<u8>,
    rule: Rule,
    boundary: Boundary,
}

impl Universe {
    /// 全セルが死亡した盤面を生成する。
    ///
    /// # Errors
    ///
    /// 幅または高さが0の場合、セル数を実行環境で表現できない場合、
    /// またはセル数が許容上限を超える場合に[`UniverseError`]を返す。
    pub fn new(width: u32, height: u32) -> Result<Self, UniverseError> {
        let cell_count = validate_dimensions(width, height)?;

        Ok(Self {
            width,
            height,
            generation: 0,
            current: vec![0; cell_count],
            next: vec![0; cell_count],
            rule: Rule::conway(),
            boundary: Boundary::Toroidal,
        })
    }

    /// Conwayルールに従って盤面を1世代進める。
    pub fn tick(&mut self) {
        let width = self.width as usize;
        let height = self.height as usize;

        for y in 0..height {
            for x in 0..width {
                let index = y * width + x;
                let neighbors = self
                    .boundary
                    .neighbor_count(&self.current, width, height, x, y);
                self.next[index] = self.rule.next_cell(self.current[index], neighbors);
            }
        }

        mem::swap(&mut self.current, &mut self.next);
        self.generation = self.generation.saturating_add(1);
    }

    /// 指定セルの生死状態を設定する。
    ///
    /// # Errors
    ///
    /// 指定座標が盤面の範囲外の場合に[`CoordinateError`]を返す。
    pub fn set_cell(&mut self, x: u32, y: u32, alive: bool) -> Result<(), CoordinateError> {
        let index = self.cell_index(x, y)?;
        self.current[index] = u8::from(alive);
        Ok(())
    }

    /// 指定セルの生死状態を反転する。
    ///
    /// # Errors
    ///
    /// 指定座標が盤面の範囲外の場合に[`CoordinateError`]を返す。
    pub fn toggle_cell(&mut self, x: u32, y: u32) -> Result<(), CoordinateError> {
        let index = self.cell_index(x, y)?;
        self.current[index] ^= 1;
        Ok(())
    }

    /// 全セルを死亡状態にし、世代数を0へ戻す。
    pub fn clear(&mut self) {
        self.current.fill(0);
        self.next.fill(0);
        self.generation = 0;
    }

    /// 盤面全体を指定されたセル配列で置き換え、世代数を0へ戻す。
    ///
    /// セル配列は行優先で、死亡を0、生存を1として表現する。
    ///
    /// # Errors
    ///
    /// 配列長が盤面サイズと一致しない場合、または0と1以外の値が
    /// 含まれる場合に[`InvalidCellsError`]を返す。
    pub fn replace_cells(&mut self, cells: &[u8]) -> Result<(), InvalidCellsError> {
        if cells.len() != self.current.len() {
            return Err(InvalidCellsError::LengthMismatch {
                expected: self.current.len(),
                actual: cells.len(),
            });
        }

        if let Some((index, &value)) = cells.iter().enumerate().find(|(_, value)| **value > 1) {
            return Err(InvalidCellsError::InvalidValue { index, value });
        }

        self.current.copy_from_slice(cells);
        self.next.fill(0);
        self.generation = 0;
        Ok(())
    }

    /// 現在世代のセル配列を行優先のスライスとして返す。
    #[must_use]
    pub fn cells(&self) -> &[u8] {
        &self.current
    }

    /// 盤面の幅を返す。
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }

    /// 盤面の高さを返す。
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }

    /// 現在の世代数を返す。
    #[must_use]
    pub const fn generation(&self) -> u64 {
        self.generation
    }

    /// 現在生存しているセル数を返す。
    #[must_use]
    pub fn population(&self) -> usize {
        self.current.iter().filter(|&&cell| cell == 1).count()
    }

    fn cell_index(&self, x: u32, y: u32) -> Result<usize, CoordinateError> {
        if x >= self.width || y >= self.height {
            return Err(CoordinateError::OutOfBounds {
                x,
                y,
                width: self.width,
                height: self.height,
            });
        }

        Ok(y as usize * self.width as usize + x as usize)
    }
}

fn validate_dimensions(width: u32, height: u32) -> Result<usize, UniverseError> {
    if width == 0 || height == 0 {
        return Err(UniverseError::ZeroDimension { width, height });
    }

    let width_as_usize =
        usize::try_from(width).map_err(|_| UniverseError::SizeOverflow { width, height })?;
    let height_as_usize =
        usize::try_from(height).map_err(|_| UniverseError::SizeOverflow { width, height })?;
    let cell_count = width_as_usize
        .checked_mul(height_as_usize)
        .ok_or(UniverseError::SizeOverflow { width, height })?;

    if cell_count > MAX_CELLS {
        return Err(UniverseError::TooManyCells {
            requested: u64::from(width) * u64::from(height),
            maximum: MAX_CELLS as u64,
        });
    }

    Ok(cell_count)
}

#[cfg(test)]
mod tests {
    use super::Universe;

    #[test]
    fn generation_saturates_at_u64_max() {
        let mut universe = Universe::new(3, 3).expect("valid universe");
        universe.generation = u64::MAX;

        universe.tick();

        assert_eq!(universe.generation(), u64::MAX);
    }
}
