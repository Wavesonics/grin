//! Finds new Grin releases on GitHub and installs them. No UI dependencies.

mod policy;

pub use policy::{check_due, is_newer, offer, snooze};
