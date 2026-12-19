//! Grin emoji picker.

mod icons;
mod system;
mod theme;
mod view;

use grin_config::{AppSettings, ConfigManager};
use grin_data::{EmojiDatabase, SearchOpts};
use grin_dbus::{APP_ID, Session};
use iced::keyboard::{self, Key, Modifiers, key::Named};
use iced::widget::scrollable::{AbsoluteOffset, Viewport};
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
    /// Index into `visible_emojis()` of the keyboard selection.
    selected: usize,
    grid_viewport: Option<Viewport>,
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
    GridScrolled(Viewport),
    DragWindow,
    Quit,
}

/// Arrow keys are taken even when the search field captured them, so the
/// grid selection moves while typing.
fn key_pressed(
    event: iced::Event,
    status: iced::event::Status,
    _: iced::window::Id,
) -> Option<Message> {
    let iced::Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) = event else {
        return None;
    };
    let arrow = matches!(
        key,
        Key::Named(Named::ArrowUp | Named::ArrowDown | Named::ArrowLeft | Named::ArrowRight)
    );
    (arrow || status == iced::event::Status::Ignored).then_some(Message::KeyPressed(key, modifiers))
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
            selected: 0,
            grid_viewport: None,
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
        iced::event::listen_with(key_pressed)
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::SearchChanged(query) => {
                self.search_query = query;
                return self.reset_selection();
            }
            Message::CategorySelected(category) => {
                self.selected_category = category;
                return self.reset_selection();
            }
            Message::EmojiClicked(hexcode) => {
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
            Message::GridScrolled(viewport) => self.grid_viewport = Some(viewport),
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
                if let Some(emoji) = self.selected_emoji() {
                    self.selection_buffer.push(emoji);
                }
            }
            Key::Named(Named::Enter) => {
                return match self.selected_emoji() {
                    Some(emoji) => self.copy_and_paste(emoji),
                    None if self.search_query.is_empty() => iced::exit(),
                    None => Task::none(),
                };
            }
            Key::Named(Named::Backspace) if modifiers.shift() => {
                self.selection_buffer.pop();
            }
            Key::Named(Named::Backspace) if command => {
                self.search_query.clear();
                return self.reset_selection();
            }
            Key::Named(Named::ArrowLeft) if modifiers.alt() => return self.step_category(-1),
            Key::Named(Named::ArrowRight) if modifiers.alt() => return self.step_category(1),
            Key::Named(Named::ArrowLeft) => return self.move_selection(-1),
            Key::Named(Named::ArrowRight) => return self.move_selection(1),
            Key::Named(Named::ArrowUp) => {
                return self.move_selection(-(view::EMOJI_COLUMNS as isize));
            }
            Key::Named(Named::ArrowDown) => {
                return self.move_selection(view::EMOJI_COLUMNS as isize);
            }
            Key::Character("q") if command => return iced::exit(),
            _ => {}
        }
        Task::none()
    }

    fn selected_emoji(&self) -> Option<String> {
        self.visible_emojis()
            .get(self.selected)
            .map(|e| e.emoji.clone())
    }

    fn reset_selection(&mut self) -> Task<Message> {
        self.selected = 0;
        iced::widget::operation::scroll_to(
            view::GRID_ID,
            AbsoluteOffset {
                x: None,
                y: Some(0.0),
            },
        )
    }

    /// Move the selection by `delta` cells, stopping at either end, and
    /// scroll its row into view.
    fn move_selection(&mut self, delta: isize) -> Task<Message> {
        let count = self.visible_emojis().len();
        let Some(target) = self.selected.checked_add_signed(delta) else {
            return Task::none();
        };
        if target >= count {
            return Task::none();
        }
        self.selected = target;

        let Some(viewport) = self.grid_viewport else {
            return Task::none();
        };
        let row_top = (target / view::EMOJI_COLUMNS) as f32 * view::GRID_ROW_PITCH;
        let row_bottom = row_top + view::EMOJI_BUTTON_HEIGHT;
        let offset = viewport.absolute_offset().y;
        let height = viewport.bounds().height;
        let y = if row_top < offset {
            row_top
        } else if row_bottom > offset + height {
            row_bottom - height
        } else {
            return Task::none();
        };
        iced::widget::operation::scroll_to(
            view::GRID_ID,
            AbsoluteOffset {
                x: None,
                y: Some(y),
            },
        )
    }

    fn step_category(&mut self, delta: isize) -> Task<Message> {
        let categories = self.db.categories();
        let target = categories
            .iter()
            .position(|c| c.id == self.selected_category)
            .and_then(|i| i.checked_add_signed(delta))
            .and_then(|i| categories.get(i));
        if let Some(category) = target {
            self.selected_category = category.id.clone();
            return self.reset_selection();
        }
        Task::none()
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
