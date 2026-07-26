import init, { RuleEngine } from "./wasm-rules/life_rules_wasm.js";

import { RulesController } from "./rules-controller.js";
import { RulesRenderer } from "./rules-renderer.js";

const DEFAULT_DEFINITION = `{
  "board": { "width": 96, "height": 64, "boundary": "toroidal" },
  "states": [
    { "id": "dead", "render": { "color": "#0d1b24" } },
    { "id": "alive", "render": { "color": "#4cc2ff" } }
  ],
  "rules": [
    {
      "when": { "state": "alive", "neighbors": { "alive": "2..3" } },
      "then": { "become": "alive" }
    },
    {
      "when": { "state": "dead", "neighbors": { "alive": "3" } },
      "then": { "become": "alive" }
    }
  ],
  "default": "dead",
  "statistics": [
    "population_by_state",
    "peak_population",
    "births_total",
    "deaths_total",
    "stabilized_at",
    "cycle_length",
    "largest_cluster"
  ]
}`;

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
  console.error("Rule Lab stopped:", error);
}

function connectControls(controller, elements) {
  const safely =
    (operation) =>
    (...args) => {
      try {
        operation(...args);
      } catch (error) {
        showFatalError(error);
      }
    };

  elements.applyButton.addEventListener(
    "click",
    safely(() => controller.applyDefinition()),
  );
  elements.runButton.addEventListener(
    "click",
    safely(() => controller.run()),
  );
  elements.playButton.addEventListener(
    "click",
    safely(() => controller.play()),
  );
  elements.pauseButton.addEventListener(
    "click",
    safely(() => controller.pause()),
  );
  elements.generationSlider.addEventListener(
    "input",
    safely(() => {
      controller.pause();
      controller.seek(Number(elements.generationSlider.value));
    }),
  );
}

async function start() {
  const wasm = await init();
  const canvas = requiredElement("rules-canvas");
  const elements = {
    definitionInput: requiredElement("definition-input"),
    definitionError: requiredElement("definition-error"),
    applyButton: requiredElement("apply-button"),
    runButton: requiredElement("run-button"),
    playButton: requiredElement("play-button"),
    pauseButton: requiredElement("pause-button"),
    generationsInput: requiredElement("generations-input"),
    seedInput: requiredElement("seed-input"),
    generationSlider: requiredElement("generation-slider"),
    generationOutput: requiredElement("generation-output"),
    statisticsOutput: requiredElement("statistics-output"),
  };

  elements.definitionInput.value = DEFAULT_DEFINITION;

  const controller = new RulesController({
    RuleEngine,
    memory: wasm.memory,
    RulesRenderer,
    canvas,
    elements,
  });

  connectControls(controller, elements);
  controller.applyDefinition();
}

start().catch(showFatalError);
