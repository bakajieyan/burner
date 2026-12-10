//! Burner core: the lifecycle engine (phases, gates, evidence, governance).

pub mod audit;
pub mod conventions;
pub mod crypto;
pub mod docs;
pub mod engine;
pub mod environments;
pub mod git;
pub mod http;
pub mod model;
mod paths;
pub mod practices;
pub mod schema;
pub mod storage;
mod storage_lock;
pub mod time;

pub use engine::BurnerEngine;
pub use model::*;
