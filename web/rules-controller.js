const DEFAULT_DENSITY = 0.3;
const FRAMES_PER_SECOND = 12;

/**
 * ルール定義の注入、ランの実行、履歴の再生を管理する。
 */
export class RulesController {
  /**
   * @param {object} options
   * @param {typeof import("./wasm-rules/life_rules_wasm.js").RuleEngine} options.RuleEngine
   * @param {WebAssembly.Memory} options.memory
   * @param {typeof import("./rules-renderer.js").RulesRenderer} options.RulesRenderer
   * @param {HTMLCanvasElement} options.canvas
   * @param {object} options.elements
   */
  constructor({ RuleEngine, memory, RulesRenderer, canvas, elements }) {
    this.RuleEngine = RuleEngine;
    this.RulesRenderer = RulesRenderer;
    this.memory = memory;
    this.canvas = canvas;
    this.elements = elements;

    this.engine = null;
    this.outcome = null;
    this.renderer = null;
    this.colors = [];
    this.generation = 0;
    this.playing = false;
    this.animationFrameId = null;
    this.lastFrameAt = null;
    this.frame = this.frame.bind(this);
  }

  /**
   * textarea のルール定義を読み込み、初期配置を撒いてランを実行する。
   *
   * 定義が不正な場合はエラーを表示するだけで、現在のエンジンと盤面を保持する。
   */
  applyDefinition() {
    const source = this.elements.definitionInput.value;

    let nextEngine;
    try {
      nextEngine = new this.RuleEngine(source);
    } catch (error) {
      this.#showError(error);
      return;
    }

    this.pause();
    this.#releaseOutcome();
    if (this.engine) {
      this.engine.free();
    }

    this.engine = nextEngine;
    this.colors = readColors(nextEngine);
    this.renderer = new this.RulesRenderer(
      this.canvas,
      nextEngine.width(),
      nextEngine.height(),
      this.colors,
    );

    this.#clearError();
    this.run();
  }

  /**
   * 現在のエンジンでランを実行し、履歴の先頭を表示する。
   */
  run() {
    if (!this.engine) {
      return;
    }

    const generations = Number(this.elements.generationsInput.value);
    const seed = Number(this.elements.seedInput.value);
    const initial = this.#randomBoard();

    let outcome;
    try {
      outcome = this.engine.run(initial, generations, seed);
    } catch (error) {
      this.#showError(error);
      return;
    }

    this.pause();
    this.#releaseOutcome();
    this.outcome = outcome;
    this.generation = 0;

    this.elements.generationSlider.max = String(outcome.generations());
    this.elements.generationSlider.value = "0";
    this.#clearError();
    this.#renderCurrent();
    this.#showStatistics(outcome);
  }

  play() {
    if (this.playing || !this.outcome) {
      return;
    }

    this.playing = true;
    this.lastFrameAt = null;
    this.#syncPlaybackState();
    this.animationFrameId = requestAnimationFrame(this.frame);
  }

  pause() {
    this.playing = false;
    this.lastFrameAt = null;
    if (this.animationFrameId !== null) {
      cancelAnimationFrame(this.animationFrameId);
      this.animationFrameId = null;
    }
    this.#syncPlaybackState();
  }

  /**
   * @param {number} generation
   */
  seek(generation) {
    if (!this.outcome) {
      return;
    }

    const last = this.outcome.generations();
    this.generation = Math.min(Math.max(generation, 0), last);
    this.elements.generationSlider.value = String(this.generation);
    this.#renderCurrent();
  }

  /**
   * @param {DOMHighResTimeStamp} now
   */
  frame(now) {
    if (!this.playing || !this.outcome) {
      return;
    }

    if (this.lastFrameAt === null) {
      this.lastFrameAt = now;
    } else if (now - this.lastFrameAt >= 1000 / FRAMES_PER_SECOND) {
      const last = this.outcome.generations();
      const next = this.generation >= last ? 0 : this.generation + 1;
      this.lastFrameAt = now;
      this.seek(next);
    }

    this.animationFrameId = requestAnimationFrame(this.frame);
  }

  #randomBoard() {
    const width = this.engine.width();
    const height = this.engine.height();
    const stateCount = this.engine.stateCount();
    const cells = new Uint8Array(width * height);

    for (let index = 0; index < cells.length; index += 1) {
      if (Math.random() >= DEFAULT_DENSITY) {
        continue;
      }
      cells[index] =
        stateCount > 1 ? 1 + Math.floor(Math.random() * (stateCount - 1)) : 0;
    }

    return cells;
  }

  #renderCurrent() {
    if (!this.outcome || !this.renderer) {
      return;
    }

    const cellCount = this.outcome.cellsPerGeneration();
    const start = this.outcome.historyPtr() + this.generation * cellCount;
    const cells = new Uint8Array(this.memory.buffer, start, cellCount);

    this.renderer.render(cells);
    this.elements.generationOutput.textContent = String(this.generation);
  }

  #showStatistics(outcome) {
    let statistics;
    try {
      statistics = outcome.statistics();
    } catch (error) {
      this.#showError(error);
      return;
    }

    this.elements.statisticsOutput.textContent = JSON.stringify(
      statistics,
      null,
      2,
    );
  }

  #releaseOutcome() {
    if (this.outcome) {
      this.outcome.free();
      this.outcome = null;
    }
  }

  #syncPlaybackState() {
    this.elements.playButton.disabled = this.playing;
    this.elements.pauseButton.disabled = !this.playing;
  }

  #showError(error) {
    this.elements.definitionError.textContent = String(
      error && error.message ? error.message : error,
    );
    this.elements.definitionError.hidden = false;
  }

  #clearError() {
    this.elements.definitionError.textContent = "";
    this.elements.definitionError.hidden = true;
  }
}

/**
 * 状態定義の表示情報から状態IDごとの色を取り出す。
 *
 * @param {object} engine
 * @returns {string[]}
 */
function readColors(engine) {
  const fallback = ["#0d1b24", "#4cc2ff", "#ffb454", "#7ee787", "#ff7b72"];

  try {
    const states = JSON.parse(engine.statesJson());
    return states.map((state, index) => {
      const color = state && state.render && state.render.color;
      return typeof color === "string"
        ? color
        : (fallback[index] ?? fallback[fallback.length - 1]);
    });
  } catch {
    return fallback;
  }
}
