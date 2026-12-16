//! Genoflora simulation model and its CPU judge.
//!
//! This crate defines what the simulation is (cells, parameters, rules) in plain single-thread
//! Rust. The plant itself runs on the GPU engine (`geno_gpu`); this crate is the oracle that the
//! engine is checked against, and the place where every biological rule is first written.
//!
//! Pure and deterministic: no clock, no hash containers, no external crate.
//! The plant shape must never be written here; it has to emerge from local cell rules.

pub mod bench;
pub mod bonds;
pub mod canopy;
pub mod cells;
pub mod centre;
pub mod checks;
pub mod cut;
pub mod embryo;
pub mod engine;
pub mod fate;
pub mod hash;
pub mod params;
pub mod reference;
pub mod rules;
pub mod shape;
pub mod silhouette;
pub mod soil;
pub mod still;
pub mod sugar;
pub mod vessels;

pub use cells::Cells;
pub use engine::{Engine, EngineError};
pub use params::Params;
pub use reference::Reference;
