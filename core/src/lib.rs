pub mod agents;
pub mod apps;
pub mod catalog;
pub mod check;
pub mod durable;
pub mod edits;
pub mod extensions;
pub mod fetch;
pub mod formportal_paths;
pub mod install;
pub mod keys;
pub mod library;
pub mod own;
pub mod pack;
pub mod pins;
pub mod places;
pub mod providers;
pub mod search;
pub mod skills;

pub use apps::{App, Apps};

pub const CORE_VERSION: &str = env!("CARGO_PKG_VERSION");
