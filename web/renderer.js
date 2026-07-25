const COLORS = {
  background: "#071d2b",
  minorGrid: "rgba(27, 74, 96, 0.48)",
  majorGrid: "#1b4a60",
  cell: "#b9f2ff",
};

export class LifeRenderer {
  /**
   * @param {HTMLCanvasElement} canvas
   * @param {number} columns
   * @param {number} rows
   * @param {number} cellSize
   */
  constructor(canvas, columns, rows, cellSize) {
    const context = canvas.getContext("2d", { alpha: false });
    if (!context) {
      throw new Error("Canvas 2D is not available.");
    }

    this.canvas = canvas;
    this.context = context;
    this.columns = columns;
    this.rows = rows;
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
      throw new RangeError(
        `Expected ${expectedLength} cells, received ${cells.length}.`,
      );
    }

    const { context, cellSize } = this;
    context.fillStyle = COLORS.background;
    context.fillRect(0, 0, this.canvas.width, this.canvas.height);

    context.fillStyle = COLORS.cell;
    for (let index = 0; index < cells.length; index += 1) {
      if (cells[index] !== 1) {
        continue;
      }

      const x = index % this.columns;
      const y = Math.floor(index / this.columns);
      context.fillRect(
        x * cellSize + 1,
        y * cellSize + 1,
        cellSize - 2,
        cellSize - 2,
      );
    }

    this.#drawGrid();
  }

  #drawGrid() {
    const { context, cellSize } = this;

    context.beginPath();
    context.strokeStyle = COLORS.minorGrid;
    context.lineWidth = 1;
    for (let x = 1; x < this.columns; x += 1) {
      if (x % 10 === 0) {
        continue;
      }
      const position = x * cellSize + 0.5;
      context.moveTo(position, 0);
      context.lineTo(position, this.canvas.height);
    }
    for (let y = 1; y < this.rows; y += 1) {
      if (y % 10 === 0) {
        continue;
      }
      const position = y * cellSize + 0.5;
      context.moveTo(0, position);
      context.lineTo(this.canvas.width, position);
    }
    context.stroke();

    context.beginPath();
    context.strokeStyle = COLORS.majorGrid;
    context.lineWidth = 2;
    for (let x = 10; x < this.columns; x += 10) {
      const position = x * cellSize;
      context.moveTo(position, 0);
      context.lineTo(position, this.canvas.height);
    }
    for (let y = 10; y < this.rows; y += 10) {
      const position = y * cellSize;
      context.moveTo(0, position);
      context.lineTo(this.canvas.width, position);
    }
    context.stroke();
  }
}
