const DEFAULT_DENSITY = 0.28;

export class LifeController {
  /**
   * @param {object} options
   * @param {import("./wasm/life_wasm.js").Universe} options.universe
   * @param {WebAssembly.Memory} options.memory
   * @param {import("./renderer.js").LifeRenderer} options.renderer
   * @param {object} options.elements
   * @param {number} options.columns
   * @param {number} options.rows
   */
  constructor({ universe, memory, renderer, elements, columns, rows }) {
    this.universe = universe;
    this.memory = memory;
    this.renderer = renderer;
    this.elements = elements;
    this.columns = columns;
    this.rows = rows;
    this.running = false;
    this.generationsPerSecond = Number(elements.speedInput.value);
    this.lastTickAt = null;
    this.animationFrameId = null;
    this.frame = this.frame.bind(this);
  }

  initialize() {
    this.randomize(DEFAULT_DENSITY);
  }

  play() {
    if (this.running) {
      return;
    }

    this.running = true;
    this.lastTickAt = null;
    this.#syncReadout();
    this.animationFrameId = requestAnimationFrame(this.frame);
  }

  pause() {
    this.running = false;
    this.lastTickAt = null;
    if (this.animationFrameId !== null) {
      cancelAnimationFrame(this.animationFrameId);
      this.animationFrameId = null;
    }
    this.#syncReadout();
  }

  step() {
    this.pause();
    this.universe.tick();
    this.render();
  }

  clear() {
    this.pause();
    this.universe.clear();
    this.render();
  }

  /**
   * @param {number} density
   */
  randomize(density = DEFAULT_DENSITY) {
    this.pause();
    const cells = new Uint8Array(this.columns * this.rows);
    for (let index = 0; index < cells.length; index += 1) {
      cells[index] = Math.random() < density ? 1 : 0;
    }
    this.universe.replaceCells(cells);
    this.render();
  }

  /**
   * @param {number} x
   * @param {number} y
   */
  toggleCell(x, y) {
    this.universe.toggleCell(x, y);
    this.render();
  }

  /**
   * @param {number} value
   */
  setGenerationsPerSecond(value) {
    this.generationsPerSecond = Math.min(30, Math.max(1, value));
    this.elements.speedInput.value = String(this.generationsPerSecond);
    this.elements.speedOutput.value = String(this.generationsPerSecond);
    this.lastTickAt = null;
  }

  /**
   * @param {DOMHighResTimeStamp} now
   */
  frame(now) {
    if (!this.running) {
      return;
    }

    if (this.lastTickAt === null) {
      this.lastTickAt = now;
    } else {
      const tickInterval = 1000 / this.generationsPerSecond;
      if (now - this.lastTickAt >= tickInterval) {
        this.universe.tick();
        this.lastTickAt = now;
        this.render();
      }
    }

    this.animationFrameId = requestAnimationFrame(this.frame);
  }

  render() {
    const cells = new Uint8Array(
      this.memory.buffer,
      this.universe.cellsPtr(),
      this.universe.cellsLen(),
    );
    this.renderer.render(cells);
    this.#syncReadout();
  }

  #syncReadout() {
    this.elements.simulationState.textContent = this.running
      ? "Running"
      : "Paused";
    this.elements.simulationState.parentElement.dataset.state = this.running
      ? "running"
      : "paused";
    this.elements.generationOutput.textContent = String(
      this.universe.generation(),
    );
    this.elements.populationOutput.textContent = String(
      this.universe.population(),
    );
    this.elements.playButton.disabled = this.running;
    this.elements.pauseButton.disabled = !this.running;
  }
}
