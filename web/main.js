import init, { Universe } from "./wasm/life_wasm.js";

import { LifeController } from "./controller.js";
import { screenToCell } from "./coordinates.js";
import { LifeRenderer } from "./renderer.js";

const COLUMNS = 160;
const ROWS = 100;
const CELL_SIZE = 8;

function requiredElement(id) {
  const element = document.getElementById(id);
  if (!element) {
    throw new Error(`Required element #${id} was not found.`);
  }
  return element;
}

function showFatalError(error) {
  requiredElement("app").hidden = true;
  requiredElement("app-error").hidden = false;
  console.error("Cell Atlas stopped:", error);
}

function connectControls(controller, canvas, elements) {
  const safely = (operation) => (...args) => {
    try {
      operation(...args);
    } catch (error) {
      showFatalError(error);
    }
  };

  elements.playButton.addEventListener("click", safely(() => controller.play()));
  elements.pauseButton.addEventListener(
    "click",
    safely(() => controller.pause()),
  );
  elements.stepButton.addEventListener("click", safely(() => controller.step()));
  elements.clearButton.addEventListener(
    "click",
    safely(() => controller.clear()),
  );
  elements.randomizeButton.addEventListener(
    "click",
    safely(() => controller.randomize()),
  );
  elements.speedInput.addEventListener(
    "input",
    safely(() =>
      controller.setGenerationsPerSecond(
        Number(elements.speedInput.value),
      ),
    ),
  );
  canvas.addEventListener(
    "click",
    safely((event) => {
      const coordinate = screenToCell(
        event.clientX,
        event.clientY,
        canvas,
        COLUMNS,
        ROWS,
      );
      if (coordinate) {
        controller.toggleCell(coordinate.x, coordinate.y);
      }
    }),
  );
}

async function start() {
  const wasm = await init();
  const canvas = requiredElement("life-canvas");
  const elements = {
    playButton: requiredElement("play-button"),
    pauseButton: requiredElement("pause-button"),
    stepButton: requiredElement("step-button"),
    clearButton: requiredElement("clear-button"),
    randomizeButton: requiredElement("randomize-button"),
    speedInput: requiredElement("speed-input"),
    speedOutput: requiredElement("speed-output"),
    simulationState: requiredElement("simulation-state"),
    generationOutput: requiredElement("generation-output"),
    populationOutput: requiredElement("population-output"),
  };
  const universe = new Universe(COLUMNS, ROWS);
  const renderer = new LifeRenderer(canvas, COLUMNS, ROWS, CELL_SIZE);
  const controller = new LifeController({
    universe,
    memory: wasm.memory,
    renderer,
    elements,
    columns: COLUMNS,
    rows: ROWS,
  });

  connectControls(controller, canvas, elements);
  controller.initialize();
}

start().catch(showFatalError);
