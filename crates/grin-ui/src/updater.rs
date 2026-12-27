//! The update flow: check, offer, install.

use crate::{App, Message, system};
use grin_config::Release;
use iced::Task;
use iced::futures::channel::oneshot;

pub(crate) const VERSION: &str = env!("CARGO_PKG_VERSION");
const RELEASES_PAGE: &str = "https://github.com/Wavesonics/grin/releases";

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Status {
    Idle,
    Checking,
    UpToDate,
    Available(Release),
    Installing(Release),
    Installed,
    Failed { error: String, page_url: String },
}

/// Run blocking work on its own thread, off iced's executor.
async fn background<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    let (sender, receiver) = oneshot::channel();
    std::thread::spawn(move || {
        let _ = sender.send(work());
    });
    receiver
        .await
        .unwrap_or_else(|_| Err("The updater stopped unexpectedly".into()))
}

impl App {
    /// The automatic check at launch, if one is due.
    pub(crate) fn check_on_launch(&self) -> Task<Message> {
        let due = grin_update::check_due(&self.update_state, system::unix_now());
        if self.updates_supported && self.settings.check_for_updates && due {
            fetch(false)
        } else {
            Task::none()
        }
    }

    /// What to show at launch: an install failure the user has not seen, or
    /// the offer from an earlier check.
    pub(crate) fn remembered_status(&self) -> Status {
        let state = &self.update_state;
        match (&state.install_error, &state.latest) {
            (Some(error), Some(release))
                if self.updates_supported && grin_update::is_newer(release, VERSION) =>
            {
                Status::Failed {
                    error: error.clone(),
                    page_url: release.page_url.clone(),
                }
            }
            _ => self.remembered_offer(),
        }
    }

    fn remembered_offer(&self) -> Status {
        if !self.updates_supported || !self.settings.check_for_updates {
            return Status::Idle;
        }
        grin_update::offer(&self.update_state, VERSION, system::unix_now())
            .map_or(Status::Idle, Status::Available)
    }

    pub(crate) fn check_now(&mut self) -> Task<Message> {
        let busy = matches!(
            self.update_status,
            Status::Checking | Status::Installing(_) | Status::Installed
        );
        if busy || !self.updates_supported {
            return Task::none();
        }
        self.update_status = Status::Checking;
        fetch(true)
    }

    pub(crate) fn update_checked(&mut self, manual: bool, result: Result<Release, String>) {
        if let Ok(release) = &result {
            if manual || self.update_state.latest.as_ref() != Some(release) {
                self.update_state.install_error = None;
            }
            self.update_state.last_check = system::unix_now();
            self.update_state.latest = Some(release.clone());
            self.save_update_state();
        }
        if matches!(
            self.update_status,
            Status::Installing(_) | Status::Installed
        ) {
            return;
        }
        self.update_status = match result {
            Ok(release) if manual && grin_update::is_newer(&release, VERSION) => {
                Status::Available(release)
            }
            Ok(_) if manual => Status::UpToDate,
            Err(error) if manual => Status::Failed {
                error,
                page_url: RELEASES_PAGE.into(),
            },
            // A manual check is in flight and will report.
            _ if self.update_status == Status::Checking => return,
            Ok(_) => self.remembered_status(),
            Err(error) => {
                eprintln!("Update check failed: {error}");
                return;
            }
        };
    }

    pub(crate) fn install_update(&mut self) -> Task<Message> {
        let Status::Available(release) = &self.update_status else {
            return Task::none();
        };
        let release = release.clone();
        self.update_status = Status::Installing(release.clone());
        Task::perform(
            background(move || grin_update::install(&release, system::extension_present())),
            Message::UpdateInstalled,
        )
    }

    pub(crate) fn update_installed(&mut self, result: Result<(), String>) -> Task<Message> {
        self.update_status = match (result, &self.update_status) {
            (Ok(()), _) => Status::Installed,
            (Err(error), status) => {
                eprintln!("Update failed: {error}");
                let page_url = match status {
                    Status::Installing(release) => release.page_url.clone(),
                    _ => RELEASES_PAGE.into(),
                };
                Status::Failed { error, page_url }
            }
        };
        match self.pending_quit.take() {
            Some(text) => {
                if let Status::Failed { error, .. } = &self.update_status {
                    self.update_state.install_error = Some(error.clone());
                    self.save_update_state();
                }
                self.finish(text)
            }
            None => Task::none(),
        }
    }

    pub(crate) fn snooze_update(&mut self) {
        if let Status::Available(release) = &self.update_status {
            grin_update::snooze(&mut self.update_state, &release.version, system::unix_now());
            self.save_update_state();
            self.update_status = Status::Idle;
        }
    }

    pub(crate) fn dismiss_update(&mut self) {
        self.update_status = if self.update_state.install_error.take().is_some() {
            self.save_update_state();
            self.remembered_offer()
        } else {
            Status::Idle
        };
    }

    /// Paste `text`, if any, and quit. Waits for a running install, with the
    /// paste held back too: the extension pastes once Grin loses focus.
    pub(crate) fn finish(&mut self, text: Option<String>) -> Task<Message> {
        if matches!(self.update_status, Status::Installing(_)) {
            let pending = self.pending_quit.take().flatten();
            self.pending_quit = Some(text.or(pending));
            return Task::none();
        }
        match text {
            Some(text) => Task::perform(crate::paste(self.dbus.clone(), text), |()| Message::Quit),
            None => iced::exit(),
        }
    }

    fn save_update_state(&self) {
        if let Err(e) = self.config.save_update_state(&self.update_state) {
            eprintln!("Failed to save update state: {e}");
        }
    }
}

fn fetch(manual: bool) -> Task<Message> {
    Task::perform(background(grin_update::fetch_latest), move |result| {
        Message::UpdateChecked { manual, result }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use grin_config::{ConfigManager, UpdateState};
    use tempfile::TempDir;

    fn release() -> Release {
        Release {
            version: "999.0.0".into(),
            url: String::new(),
            sha256: String::new(),
            page_url: "https://example.com".into(),
        }
    }

    fn app(dir: &TempDir) -> App {
        App::new(ConfigManager::with_config_dir(dir.path().into()), true)
    }

    fn checked(app: &mut App, manual: bool, result: Result<Release, String>) {
        let _ = app.update(Message::UpdateChecked { manual, result });
    }

    fn installing(dir: &TempDir) -> App {
        let mut app = app(dir);
        checked(&mut app, false, Ok(release()));
        let _ = app.update(Message::InstallUpdate);
        assert_eq!(app.update_status, Status::Installing(release()));
        app
    }

    #[test]
    fn failed_automatic_check_is_silent() {
        let dir = TempDir::new().unwrap();
        let mut app = app(&dir);
        checked(&mut app, false, Err("offline".into()));
        assert_eq!(app.update_status, Status::Idle);
        assert_eq!(app.update_state.last_check, 0);
    }

    #[test]
    fn failed_manual_check_is_shown() {
        let dir = TempDir::new().unwrap();
        let mut app = app(&dir);
        checked(&mut app, true, Err("offline".into()));
        assert!(matches!(&app.update_status, Status::Failed { error, .. } if error == "offline"));
    }

    #[test]
    fn newer_release_is_offered_and_remembered() {
        let dir = TempDir::new().unwrap();
        let mut app = app(&dir);
        checked(&mut app, false, Ok(release()));
        assert_eq!(app.update_status, Status::Available(release()));

        let state = app.config.load_update_state().unwrap();
        assert_eq!(state.latest, Some(release()));
        assert!(state.last_check > 0);
        assert_eq!(self::app(&dir).update_status, Status::Available(release()));
    }

    #[test]
    fn current_version_is_up_to_date() {
        let dir = TempDir::new().unwrap();
        let mut app = app(&dir);
        let current = Release {
            version: VERSION.into(),
            ..release()
        };
        checked(&mut app, false, Ok(current.clone()));
        assert_eq!(app.update_status, Status::Idle);
        checked(&mut app, true, Ok(current));
        assert_eq!(app.update_status, Status::UpToDate);
    }

    #[test]
    fn later_hides_the_bar() {
        let dir = TempDir::new().unwrap();
        let mut app = app(&dir);
        checked(&mut app, false, Ok(release()));
        let _ = app.update(Message::SnoozeUpdate);
        assert_eq!(app.update_status, Status::Idle);
        assert_eq!(self::app(&dir).update_status, Status::Idle);
    }

    #[test]
    fn manual_check_ignores_snooze() {
        let dir = TempDir::new().unwrap();
        let mut app = app(&dir);
        checked(&mut app, false, Ok(release()));
        let _ = app.update(Message::SnoozeUpdate);
        checked(&mut app, false, Ok(release()));
        assert_eq!(app.update_status, Status::Idle);
        checked(&mut app, true, Ok(release()));
        assert_eq!(app.update_status, Status::Available(release()));
    }

    #[test]
    fn quit_waits_for_the_install() {
        let dir = TempDir::new().unwrap();
        let mut app = installing(&dir);
        let _ = app.update(Message::Quit);
        assert_eq!(app.pending_quit, Some(None));
        let _ = app.update(Message::UpdateInstalled(Ok(())));
        assert_eq!(app.pending_quit, None);
        assert_eq!(app.update_status, Status::Installed);
    }

    #[test]
    fn picked_emoji_is_pasted_after_the_install() {
        let dir = TempDir::new().unwrap();
        let mut app = installing(&dir);
        let _ = app.finish(Some("😀".into()));
        assert_eq!(app.pending_quit, Some(Some("😀".into())));
        let _ = app.update(Message::Quit);
        assert_eq!(app.pending_quit, Some(Some("😀".into())));
    }

    #[test]
    fn check_finishing_during_an_install_does_not_interrupt_it() {
        let dir = TempDir::new().unwrap();
        let mut app = installing(&dir);
        checked(&mut app, false, Ok(release()));
        assert_eq!(app.update_status, Status::Installing(release()));
    }

    #[test]
    fn failed_install_is_shown_with_its_release_page() {
        let dir = TempDir::new().unwrap();
        let mut app = installing(&dir);
        let _ = app.update(Message::UpdateInstalled(Err("boom".into())));
        assert_eq!(
            app.update_status,
            Status::Failed {
                error: "boom".into(),
                page_url: release().page_url,
            }
        );
    }

    /// An app whose install failed after the user had already quit.
    fn failed_after_quit(dir: &TempDir) {
        let mut app = installing(dir);
        let _ = app.update(Message::Quit);
        let _ = app.update(Message::UpdateInstalled(Err("boom".into())));
        assert_eq!(app.pending_quit, None);
    }

    fn boom() -> Status {
        Status::Failed {
            error: "boom".into(),
            page_url: release().page_url,
        }
    }

    #[test]
    fn failure_after_quitting_is_shown_until_dismissed() {
        let dir = TempDir::new().unwrap();
        failed_after_quit(&dir);

        let mut app = app(&dir);
        assert_eq!(app.update_status, boom());
        checked(&mut app, false, Ok(release()));
        assert_eq!(app.update_status, boom());

        let _ = app.update(Message::DismissUpdate);
        assert_eq!(app.update_status, Status::Available(release()));
        assert_eq!(self::app(&dir).update_status, Status::Available(release()));
    }

    #[test]
    fn failure_is_shown_with_automatic_checks_off() {
        let dir = TempDir::new().unwrap();
        failed_after_quit(&dir);
        let _ = app(&dir).update(Message::SettingToggled(crate::Setting::CheckForUpdates));
        assert_eq!(app(&dir).update_status, boom());
    }

    #[test]
    fn newer_release_replaces_an_old_failure() {
        let dir = TempDir::new().unwrap();
        failed_after_quit(&dir);
        let mut app = app(&dir);
        let newer = Release {
            version: "999.1.0".into(),
            ..release()
        };
        checked(&mut app, false, Ok(newer.clone()));
        assert_eq!(app.update_status, Status::Available(newer));
    }

    #[test]
    fn unsupported_builds_never_check() {
        let dir = TempDir::new().unwrap();
        let mut app = App::new(ConfigManager::with_config_dir(dir.path().into()), false);
        let _ = app.update(Message::CheckNow);
        assert_eq!(app.update_status, Status::Idle);
    }

    #[test]
    fn corrupt_state_counts_as_never_checked() {
        let dir = TempDir::new().unwrap();
        std::fs::write(dir.path().join("grin_update.json"), "{oops").unwrap();
        assert_eq!(app(&dir).update_state, UpdateState::default());
    }
}
