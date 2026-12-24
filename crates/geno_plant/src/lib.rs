//! A plant grown from cells that all carry the same genome.
//!
//! Cells are glued to their neighbours (`tissue`), they only change neighbours when they divide;
//! growth stretches the walls and `mechanics` finds the shape the whole tissue takes. Everything a
//! cell decides (`fate`) is read from what it holds and what its neighbours hand it (`signals`).
//! No shape is written anywhere.

mod boxes;
pub mod embryo;
pub mod fate;
pub mod genome;
pub mod light;
pub mod measure;
pub mod mechanics;
pub mod plant;
pub mod signals;
pub mod solve;
pub mod tissue;

pub use genome::Genome;
pub use plant::Plant;
pub use tissue::{Cell, Tissue};
