//! `life-core`をWebAssembly向けに公開する薄いアダプターを提供する。

#![forbid(unsafe_code)]

use life_core::Universe as CoreUniverse;
use wasm_bindgen::prelude::*;

/// JavaScriptから操作できるライフゲームの盤面。
#[wasm_bindgen]
pub struct Universe {
    inner: CoreUniverse,
}

#[wasm_bindgen]
impl Universe {
    /// 指定サイズの空の盤面を生成する。
    #[wasm_bindgen(constructor)]
    pub fn new(width: u32, height: u32) -> Result<Universe, JsError> {
        CoreUniverse::new(width, height)
            .map(|inner| Universe { inner })
            .map_err(|error| JsError::new(&error.to_string()))
    }

    /// 盤面を1世代進める。
    pub fn tick(&mut self) {
        self.inner.tick();
    }

    /// 全セルを死亡状態にして世代数を0へ戻す。
    pub fn clear(&mut self) {
        self.inner.clear();
    }

    /// 指定セルの状態を設定する。
    #[wasm_bindgen(js_name = setCell)]
    pub fn set_cell(&mut self, x: u32, y: u32, alive: bool) -> Result<(), JsError> {
        self.inner
            .set_cell(x, y, alive)
            .map_err(|error| JsError::new(&error.to_string()))
    }

    /// 指定セルの状態を反転する。
    #[wasm_bindgen(js_name = toggleCell)]
    pub fn toggle_cell(&mut self, x: u32, y: u32) -> Result<(), JsError> {
        self.inner
            .toggle_cell(x, y)
            .map_err(|error| JsError::new(&error.to_string()))
    }

    /// セル配列全体を置き換えて世代数を0へ戻す。
    #[wasm_bindgen(js_name = replaceCells)]
    pub fn replace_cells(&mut self, cells: Box<[u8]>) -> Result<(), JsError> {
        self.inner
            .replace_cells(&cells)
            .map_err(|error| JsError::new(&error.to_string()))
    }

    /// 盤面の幅を返す。
    pub fn width(&self) -> u32 {
        self.inner.width()
    }

    /// 盤面の高さを返す。
    pub fn height(&self) -> u32 {
        self.inner.height()
    }

    /// 現在の世代数を返す。
    pub fn generation(&self) -> u64 {
        self.inner.generation()
    }

    /// 現在の生存セル数を返す。
    pub fn population(&self) -> usize {
        self.inner.population()
    }

    /// 現在のセル配列の先頭ポインターを返す。
    #[wasm_bindgen(js_name = cellsPtr)]
    pub fn cells_ptr(&self) -> *const u8 {
        self.inner.cells().as_ptr()
    }

    /// 現在のセル配列の長さを返す。
    #[wasm_bindgen(js_name = cellsLen)]
    pub fn cells_len(&self) -> usize {
        self.inner.cells().len()
    }
}
