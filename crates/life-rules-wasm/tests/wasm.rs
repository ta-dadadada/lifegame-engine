#![cfg(target_arch = "wasm32")]

use life_rules_wasm::RuleEngine;
use wasm_bindgen::JsValue;
use wasm_bindgen_test::wasm_bindgen_test;

const CONWAY: &str = r##"{
  "board": { "width": 8, "height": 8, "boundary": "toroidal" },
  "states": [
    { "id": "dead", "render": { "color": "#111" } },
    { "id": "alive", "render": { "color": "#3c3" } }
  ],
  "rules": [
    { "when": { "state": "alive", "neighbors": { "alive": "2..3" } },
      "then": { "become": "alive" } },
    { "when": { "state": "dead", "neighbors": { "alive": "3" } },
      "then": { "become": "alive" } }
  ],
  "default": "dead",
  "statistics": ["population_by_state", "births_total", "stabilized_at", "cycle_length"]
}"##;

fn blinker() -> Vec<u8> {
    let mut cells = vec![0u8; 64];
    cells[3 * 8 + 2] = 1;
    cells[3 * 8 + 3] = 1;
    cells[3 * 8 + 4] = 1;

    cells
}

fn number(statistics: &JsValue, key: &str) -> Option<f64> {
    let value = js_sys::Reflect::get(statistics, &JsValue::from_str(key)).expect("readable object");

    value.as_f64()
}

fn has_key(statistics: &JsValue, key: &str) -> bool {
    js_sys::Reflect::has(statistics, &JsValue::from_str(key)).expect("readable object")
}

#[wasm_bindgen_test]
fn builds_an_engine_from_a_json_definition() {
    let engine = RuleEngine::new(CONWAY).expect("valid definition");

    assert_eq!(engine.width(), 8);
    assert_eq!(engine.height(), 8);
    assert_eq!(engine.state_count(), 2);
    assert_eq!(engine.state_id("alive"), Some(1));
    assert_eq!(engine.state_id("missing"), None);
    assert_eq!(engine.state_name(0), Some("dead".to_owned()));
}

#[wasm_bindgen_test]
fn exposes_the_history_of_a_run() {
    let engine = RuleEngine::new(CONWAY).expect("valid definition");

    let outcome = engine.run(&blinker(), 4, 0.0).expect("valid run");

    assert_eq!(outcome.generations(), 4);
    assert_eq!(outcome.cells_per_generation(), 64);
    assert_eq!(outcome.history_len(), 64 * 5);
    let _pointer = outcome.history_ptr();
}

#[wasm_bindgen_test]
fn reports_requested_statistics_only() {
    let engine = RuleEngine::new(CONWAY).expect("valid definition");
    let outcome = engine.run(&blinker(), 4, 0.0).expect("valid run");

    let statistics = outcome.statistics().expect("statistics object");

    assert!(has_key(&statistics, "population_by_state"));
    assert!(has_key(&statistics, "births_total"));
    assert!(!has_key(&statistics, "population_series"));
    assert!(!has_key(&statistics, "largest_cluster"));
    assert_eq!(number(&statistics, "births_total"), Some(8.0));
    assert_eq!(number(&statistics, "cycle_length"), Some(2.0));
}

#[wasm_bindgen_test]
fn undetected_statistics_are_null() {
    let engine = RuleEngine::new(CONWAY).expect("valid definition");
    let outcome = engine.run(&blinker(), 4, 0.0).expect("valid run");

    let statistics = outcome.statistics().expect("statistics object");

    assert!(has_key(&statistics, "stabilized_at"));
    assert_eq!(number(&statistics, "stabilized_at"), None);
}

#[wasm_bindgen_test]
fn the_same_seed_reproduces_the_same_history() {
    let engine = RuleEngine::new(CONWAY).expect("valid definition");

    let first = engine.run(&blinker(), 6, 42.0).expect("valid run");
    let second = engine.run(&blinker(), 6, 42.0).expect("valid run");

    assert_eq!(first.history_len(), second.history_len());
    assert_eq!(first.generations(), second.generations());
}

#[wasm_bindgen_test]
fn returns_state_render_metadata() {
    let engine = RuleEngine::new(CONWAY).expect("valid definition");

    let states = engine.states_json();

    assert!(states.contains("\"dead\""));
    assert!(states.contains("#3c3"));
}

#[wasm_bindgen_test]
fn rejects_invalid_definitions() {
    assert!(RuleEngine::new("{ not json").is_err());
    assert!(
        RuleEngine::new(r#"{"board":{"width":4,"height":4},"states":[],"default":"a"}"#).is_err()
    );

    let unknown_state = r#"{
      "board": { "width": 4, "height": 4 },
      "states": [{ "id": "dead" }],
      "rules": [],
      "default": "missing"
    }"#;
    assert!(RuleEngine::new(unknown_state).is_err());

    let unsupported_boundary = r#"{
      "board": { "width": 4, "height": 4, "boundary": "fixed" },
      "states": [{ "id": "dead" }],
      "rules": [],
      "default": "dead"
    }"#;
    assert!(RuleEngine::new(unsupported_boundary).is_err());

    let unknown_field = r#"{
      "board": { "width": 4, "height": 4 },
      "states": [{ "id": "dead" }],
      "rules": [],
      "default": "dead",
      "statistcs": []
    }"#;
    assert!(RuleEngine::new(unknown_field).is_err());

    let unknown_statistic = r#"{
      "board": { "width": 4, "height": 4 },
      "states": [{ "id": "dead" }],
      "rules": [],
      "default": "dead",
      "statistics": ["not_a_statistic"]
    }"#;
    assert!(RuleEngine::new(unknown_statistic).is_err());
}

#[wasm_bindgen_test]
fn rejects_invalid_runs() {
    let engine = RuleEngine::new(CONWAY).expect("valid definition");

    assert!(engine.run(&[0, 1], 4, 0.0).is_err());
    assert!(engine.run(&blinker(), 0, 0.0).is_err());

    let mut out_of_range = blinker();
    out_of_range[0] = 5;
    assert!(engine.run(&out_of_range, 4, 0.0).is_err());
}
