//! Grin emoji picker.

mod icons;
mod system;
mod theme;
mod view;

use grin_config::{AppSettings, ConfigManager};
use grin_data::{EmojiDatabase, SearchOpts};
use grin_dbus::{APP_ID, Session};
use iced::keyboard::{self, Key, Modifiers, key::Named};
use iced::{Subscription, Task, Theme};

fn main() -> iced::Result {
    iced::application(App::boot, App::update, App::view)
        .title("Grin")
        .theme(|_: &App| Theme::Dark)
        .style(|_: &App, _: &Theme| iced::theme::Style {
            background_color: iced::Color::TRANSPARENT,
            text_color: theme::TEXT,
        })
        .subscription(App::subscription)
        .window(iced::window::Settings {
            size: iced::Size::new(320.0, 440.0),
            resizable: false,
            decorations: false,
            transparent: true,
            platform_specific: iced::window::settings::PlatformSpecific {
                application_id: APP_ID.to_string(),
                ..Default::default()
            },
            ..Default::default()
        })
        .run()
}

struct App {
    db: EmojiDatabase,
    search_query: String,
    selected_category: String,
    selection_buffer: Vec<String>,
    search_opts: SearchOpts,
    focused_emoji: Option<String>,
    dbus: Option<Session>,
    settings: AppSettings,
    config: ConfigManager,
    show_settings: bool,
}

#[derive(Debug, Clone, Copy)]
enum Setting {
    AutoPaste,
    AutoPasteXdotool,
    LoadHiddenOnStartup,
    IconifyOnEsc,
}

#[derive(Debug, Clone)]
enum Message {
    SearchChanged(String),
    CategorySelected(String),
    EmojiClicked(String),
    SelectionBufferCleared,
    CopySelectionBuffer,
    KeyPressed(Key, Modifiers),
    ShowSettings,
    HideSettings,
    SettingToggled(Setting),
    SkinToneChanged(String),
    DbusReady(Option<Session>),
    DragWindow,
    Quit,
}

fn focus_search() -> Task<Message> {
    iced::widget::operation::focus(view::SEARCH_INPUT_ID)
}

impl App {
    fn boot() -> (Self, Task<Message>) {
        let db = EmojiDatabase::embedded().expect("embedded emoji database is valid");

        let config = ConfigManager::new().unwrap_or_else(|e| {
            eprintln!("Failed to locate config directory: {e}");
            std::process::exit(1);
        });
        let settings = config.load_settings().unwrap_or_else(|e| {
            eprintln!("Failed to load settings, using defaults: {e}");
            AppSettings::default()
        });

        let app = Self {
            db,
            search_query: String::new(),
            selected_category: "smileys-emotion".to_string(),
            selection_buffer: Vec::new(),
            search_opts: SearchOpts::default(),
            focused_emoji: None,
            dbus: None,
            settings,
            config,
            show_settings: false,
        };

        let open_dbus = Task::perform(Session::open(), |result| {
            Message::DbusReady(
                result
                    .inspect_err(|e| eprintln!("Failed to connect to D-Bus: {e}"))
                    .ok(),
            )
        });

        (app, Task::batch([open_dbus, focus_search()]))
    }

    fn subscription(&self) -> Subscription<Message> {
        keyboard::listen().filter_map(|event| match event {
            keyboard::Event::KeyPressed { key, modifiers, .. } => {
                Some(Message::KeyPressed(key, modifiers))
            }
            _ => None,
        })
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::SearchChanged(query) => self.search_query = query,
            Message::CategorySelected(category) => self.selected_category = category,
            Message::EmojiClicked(hexcode) => {
                self.focused_emoji = Some(hexcode.clone());
                if let Some(emoji) = self.db.get_emoji(&hexcode) {
                    return self.copy_and_paste(emoji.emoji.clone());
                }
            }
            Message::SelectionBufferCleared => self.selection_buffer.clear(),
            Message::CopySelectionBuffer => return self.copy_selection_buffer(),
            Message::ShowSettings => self.show_settings = true,
            Message::HideSettings => {
                self.show_settings = false;
                return focus_search();
            }
            Message::SettingToggled(setting) => {
                let value = match setting {
                    Setting::AutoPaste => &mut self.settings.auto_paste,
                    Setting::AutoPasteXdotool => &mut self.settings.auto_paste_xdotool,
                    Setting::LoadHiddenOnStartup => &mut self.settings.load_hidden_on_startup,
                    Setting::IconifyOnEsc => &mut self.settings.iconify_on_esc,
                };
                *value = !*value;
                self.save_settings();
            }
            Message::SkinToneChanged(tone) => {
                self.settings.skintone_modifier = tone;
                self.save_settings();
            }
            Message::DbusReady(session) => self.dbus = session,
            Message::KeyPressed(key, modifiers) => return self.handle_key(key, modifiers),
            Message::DragWindow => {
                return iced::window::latest().and_then(iced::window::drag);
            }
            Message::Quit => return iced::exit(),
        }
        Task::none()
    }

    fn handle_key(&mut self, key: Key, modifiers: Modifiers) -> Task<Message> {
        let command = modifiers.control() || modifiers.command();

        match key.as_ref() {
            Key::Named(Named::Escape) => return iced::exit(),
            Key::Named(Named::Enter) if command => return self.copy_selection_buffer(),
            Key::Named(Named::Enter) if modifiers.shift() => {
                if let Some(emoji) = self
                    .focused_emoji
                    .as_deref()
                    .and_then(|h| self.db.get_emoji(h))
                {
                    self.selection_buffer.push(emoji.emoji.clone());
                }
            }
            Key::Named(Named::Enter) => {
                let target = if self.search_query.is_empty() {
                    self.focused_emoji
                        .as_deref()
                        .and_then(|h| self.db.get_emoji(h))
                } else {
                    self.db
                        .search(&self.search_query, &self.search_opts)
                        .into_iter()
                        .next()
                };
                return match target.map(|e| e.emoji.clone()) {
                    Some(emoji) => self.copy_and_paste(emoji),
                    None if self.search_query.is_empty() => iced::exit(),
                    None => Task::none(),
                };
            }
            Key::Named(Named::Backspace) if modifiers.shift() => {
                self.selection_buffer.pop();
            }
            Key::Named(Named::Backspace) if command => self.search_query.clear(),
            Key::Named(Named::ArrowLeft) if modifiers.alt() => self.step_category(-1),
            Key::Named(Named::ArrowRight) if modifiers.alt() => self.step_category(1),
            Key::Character("q") if command => return iced::exit(),
            _ => {}
        }
        Task::none()
    }

    fn step_category(&mut self, delta: isize) {
        let categories = self.db.categories();
        let target = categories
            .iter()
            .position(|c| c.id == self.selected_category)
            .and_then(|i| i.checked_add_signed(delta))
            .and_then(|i| categories.get(i));
        if let Some(category) = target {
            self.selected_category = category.id.clone();
        }
    }

    fn copy_selection_buffer(&mut self) -> Task<Message> {
        if self.selection_buffer.is_empty() {
            return Task::none();
        }
        self.copy_and_paste(self.selection_buffer.join(""))
    }

    /// Copy `text`, paste it into the previously focused app, then quit.
    fn copy_and_paste(&self, text: String) -> Task<Message> {
        let copy = if system::is_wayland() {
            iced::clipboard::write(text.clone())
        } else if let Err(e) = system::copy_to_clipboard(&text) {
            eprintln!("Failed to copy to clipboard: {e}");
            return Task::none();
        } else {
            Task::none()
        };
        copy.chain(Task::perform(paste(self.dbus.clone(), text), |()| {
            Message::Quit
        }))
    }

    fn save_settings(&self) {
        if let Err(e) = self.config.save_settings(&self.settings) {
            eprintln!("Failed to save settings: {e}");
        }
    }
}

/// Trigger the paste: through the GNOME extension on Wayland, with xdotool on X11.
async fn paste(dbus: Option<Session>, text: String) {
    if !system::is_wayland() {
        system::send_paste_keystroke();
        return;
    }

    let session = match dbus {
        Some(session) => session,
        None => match Session::open().await {
            Ok(session) => session,
            Err(e) => {
                eprintln!("Failed to connect to D-Bus: {e}");
                return;
            }
        },
    };
    if let Err(e) = session.notify_copied(&text).await {
        eprintln!("Failed to emit paste signal: {e}");
    }
}
