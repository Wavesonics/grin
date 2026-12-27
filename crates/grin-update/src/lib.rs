//! Finds new Grin releases on GitHub and installs them. No UI dependencies.

mod github;
mod install;
mod policy;

pub use github::fetch_latest;
pub use install::install;
pub use policy::{check_due, is_newer, offer, snooze};

/// Errors are messages for the user.
pub type Result<T> = std::result::Result<T, String>;

/// An HTTP client that gives up on the whole request after `seconds`.
fn http_agent(seconds: u64) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(seconds)))
        .build()
        .new_agent()
}
