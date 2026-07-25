/**
 * Converts a client-space point to a cell coordinate.
 *
 * @param {number} clientX
 * @param {number} clientY
 * @param {HTMLCanvasElement} canvas
 * @param {number} columns
 * @param {number} rows
 * @returns {{ x: number, y: number } | null}
 */
export function screenToCell(clientX, clientY, canvas, columns, rows) {
  const bounds = canvas.getBoundingClientRect();
  if (bounds.width <= 0 || bounds.height <= 0) {
    return null;
  }

  const relativeX = clientX - bounds.left;
  const relativeY = clientY - bounds.top;
  if (
    relativeX < 0 ||
    relativeY < 0 ||
    relativeX >= bounds.width ||
    relativeY >= bounds.height
  ) {
    return null;
  }

  return {
    x: Math.floor((relativeX / bounds.width) * columns),
    y: Math.floor((relativeY / bounds.height) * rows),
  };
}
