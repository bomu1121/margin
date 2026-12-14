//! Cloud sync: server-authoritative op log with local SQLite materialisation.
//!
//! Design and limitations: `docs/SYNC_DESIGN.md`.

pub mod engine;
pub mod health;
pub mod hlc;
pub mod pairing;
pub mod registry;
pub mod transport;

#[cfg(test)]
mod tests;

pub use engine::{SyncEngine, SyncReport, SyncState};
pub use health::{HealthReport, ServerProbe};
pub use pairing::{PairingDevice, PairingSession};
pub use transport::HttpTransport;
