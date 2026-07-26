//! データとして注入されたルール定義を解釈するセルオートマトンエンジン。

#![warn(missing_docs)]

mod compiled;
mod condition;
mod definition;
mod engine;
mod error;
mod neighborhood;
mod rng;
mod run;
mod statistics;

pub use definition::{
    BoardDefinition, Definition, NeighborRequirement, RuleDefinition, StateDefinition, Transition,
    When,
};
pub use engine::Engine;
pub use error::{DefinitionError, RunError, StateReference};
pub use run::RunResult;
pub use statistics::{PeakPopulation, PopulationSeries, StatisticKind, Statistics};
