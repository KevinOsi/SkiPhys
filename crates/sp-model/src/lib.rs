//! SkiPhys model core: mechanics of linked carved turns, with no graphics.
//!
//! - [`physics`]: the point-mass equations (balance, load, speed, carving limits)
//! - [`turn`]: integrates one turn under an edge-angle schedule
//! - [`solve`]: finds the turn shape that holds the chosen speed
//! - [`run`]: lays out linked turns and summarises them, with warnings
//! - [`channels`]: named outputs with units, evidence tags and sources, plus CSV export
//!
//! The equations and their sources are documented in `docs/research/turn-physics.md`.

pub mod channels;
pub mod params;
pub mod physics;
pub mod posture;
pub mod run;
pub mod solve;
pub mod turn;

pub use params::{deg, Params};
pub use run::{simulate_run, Run, Summary, Warning};
pub use solve::SolveError;
