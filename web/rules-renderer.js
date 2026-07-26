const FALLBACK_COLOR = "#888";

export class RulesRenderer {
  /**
   * @param {HTMLCanvasElement} canvas
   * @param {number} columns
   * @param {number} rows
   * @param {string[]} colors
   */
  constructor(canvas, columns, rows, colors) {
    const context = canvas.getContext("2d", { alpha: false });
    if (!context) {
      throw new Error("Canvas 2D is not available.");
    }

    this.canvas = canvas;
    this.context = context;
    this.columns = columns;
    this.rows = rows;
    this.colors = colors;

    const cellSize = Math.max(2, Math.floor(960 / columns));
    this.cellSize = cellSize;
    this.canvas.width = columns * cellSize;
    this.canvas.height = rows * cellSize;
  }

  /**
   * @param {Uint8Array} cells
   */
  render(cells) {
    const expectedLength = this.columns * this.rows;
    if (cells.length !== expectedLength) {
      throw new Error(
        `Expected ${expectedLength} cells, received ${cells.length}.`,
      );
    }

    const { context, cellSize, columns } = this;

    context.fillStyle = this.colors[0] ?? FALLBACK_COLOR;
    context.fillRect(0, 0, this.canvas.width, this.canvas.height);

    for (let state = 1; state < this.colors.length; state += 1) {
      context.fillStyle = this.colors[state] ?? FALLBACK_COLOR;
      for (let index = 0; index < cells.length; index += 1) {
        if (cells[index] !== state) {
          continue;
        }
        const x = index % columns;
        const y = (index - x) / columns;
        context.fillRect(x * cellSize, y * cellSize, cellSize, cellSize);
      }
    }

    this.#drawGrid();
  }

  #drawGrid() {
    if (this.cellSize < 6) {
      return;
    }

    const { context, cellSize } = this;

    context.beginPath();
    context.strokeStyle = "rgba(128, 128, 128, 0.2)";
    context.lineWidth = 1;
    for (let x = 1; x < this.columns; x += 1) {
      const position = x * cellSize + 0.5;
      context.moveTo(position, 0);
      context.lineTo(position, this.canvas.height);
    }
    for (let y = 1; y < this.rows; y += 1) {
      const position = y * cellSize + 0.5;
      context.moveTo(0, position);
      context.lineTo(this.canvas.width, position);
    }
    context.stroke();
  }
}
