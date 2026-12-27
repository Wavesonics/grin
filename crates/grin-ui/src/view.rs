use crate::updater::{Status, VERSION};
use crate::{App, Message, Setting, icons, theme};
use grin_data::Emoji;
use iced::widget::text::Shaping;
use iced::widget::{
    button, center, column, container, grid, mouse_area, row, scrollable, svg, text, text_input,
};
use iced::{Element, Font, Length, Padding};

const EMOJI_FONT: Font = Font::with_name("Noto Color Emoji");
pub(crate) const SEARCH_INPUT_ID: &str = "search";
pub(crate) const GRID_ID: &str = "grid";
pub(crate) const EMOJI_COLUMNS: usize = 5;
pub(crate) const EMOJI_BUTTON_HEIGHT: f32 = 34.0;
const GRID_SPACING: f32 = 6.0;
pub(crate) const GRID_ROW_PITCH: f32 = EMOJI_BUTTON_HEIGHT + GRID_SPACING;
const MAX_VISIBLE_EMOJIS: usize = 500;

const SKIN_TONES: [(&str, &str); 6] = [
    ("", "None"),
    ("1F3FB", "Light"),
    ("1F3FC", "Medium-Light"),
    ("1F3FD", "Medium"),
    ("1F3FE", "Medium-Dark"),
    ("1F3FF", "Dark"),
];

fn emoji_text<'a>(glyphs: impl text::IntoFragment<'a>, size: u32) -> text::Text<'a> {
    text(glyphs)
        .size(size)
        .shaping(Shaping::Advanced)
        .font(EMOJI_FONT)
}

fn icon<'a>(handle: svg::Handle, size: f32) -> svg::Svg<'a> {
    svg(handle)
        .width(size)
        .height(size)
        .style(theme::icon_color(theme::TEXT))
}

fn thin_scrollbar() -> scrollable::Scrollbar {
    scrollable::Scrollbar::new().width(4.0).margin(2.0)
}

/// The rounded, frameless window background.
fn frame<'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(theme::window)
        .into()
}

impl App {
    pub(crate) fn view(&self) -> Element<'_, Message> {
        if self.show_settings {
            return self.view_settings();
        }

        let mut content = column![
            self.view_header(),
            self.view_update_bar(),
            container(self.view_emoji_grid())
                .padding(Padding {
                    top: 8.0,
                    right: 4.0,
                    bottom: 8.0,
                    left: 8.0,
                })
                .width(Length::Fill)
                .height(Length::Fill)
                .style(theme::grid_panel),
        ]
        .spacing(8)
        .padding(Padding {
            top: 0.0,
            right: 10.0,
            bottom: 0.0,
            left: 10.0,
        });

        if !self.selection_buffer.is_empty() {
            content = content.push(self.view_selection_buffer());
        }

        frame(column![
            content.height(Length::Fill),
            container(row![])
                .width(Length::Fill)
                .height(1)
                .style(theme::separator),
            self.view_category_bar(),
        ])
    }

    /// Menu button, search field, and close/clear button. Empty space in the
    /// header drags the frameless window.
    fn view_header(&self) -> Element<'_, Message> {
        let search = container(
            row![
                icon(icons::search(), 14.0),
                text_input("Search emojis...", &self.search_query)
                    .id(SEARCH_INPUT_ID)
                    .on_input(Message::SearchChanged)
                    .padding(0)
                    .size(14)
                    .style(theme::search_input),
            ]
            .spacing(8)
            .align_y(iced::Center),
        )
        .padding(Padding {
            top: 9.0,
            right: 12.0,
            bottom: 9.0,
            left: 12.0,
        })
        .width(Length::Fill)
        .style(theme::search_field);

        let dismiss = if self.search_query.is_empty() {
            Message::Quit
        } else {
            Message::SearchChanged(String::new())
        };

        mouse_area(
            row![
                button(icon(icons::menu(), 16.0))
                    .on_press(Message::ShowSettings)
                    .padding(8)
                    .style(theme::ghost),
                search,
                button(icon(icons::close(), 12.0))
                    .on_press(dismiss)
                    .padding(10)
                    .style(theme::circle_button),
            ]
            .spacing(8)
            .align_y(iced::Center)
            .padding(10),
        )
        .on_press(Message::DragWindow)
        .into()
    }

    fn view_update_bar(&self) -> Option<Element<'_, Message>> {
        matches!(
            self.update_status,
            Status::Available(_)
                | Status::Installing(_)
                | Status::Installed
                | Status::Failed { .. }
        )
        .then(|| {
            container(self.view_update_status())
                .padding(Padding {
                    top: 4.0,
                    right: 4.0,
                    bottom: 4.0,
                    left: 10.0,
                })
                .width(Length::Fill)
                .style(theme::update_bar)
                .into()
        })
    }

    /// What the updater is doing, with the actions that apply.
    fn view_update_status(&self) -> Element<'_, Message> {
        let action = |label, message| {
            button(text(label).size(12))
                .on_press(message)
                .padding(6)
                .style(theme::ghost)
        };
        let dismiss = || {
            button(icon(icons::close(), 10.0))
                .on_press(Message::DismissUpdate)
                .padding(8)
                .style(theme::ghost)
        };
        let line = |label: String| {
            row![text(label).size(12).width(Length::Fill)]
                .spacing(2)
                .align_y(iced::Center)
        };

        match &self.update_status {
            Status::Idle => line(format!("Grin {VERSION}")),
            Status::Checking => line("Checking...".into()),
            Status::UpToDate => line("Grin is up to date".into()),
            Status::Available(release) => line(format!("Grin {} is available", release.version))
                .push(action("Update", Message::InstallUpdate).style(theme::ghost_active))
                .push(action("Later", Message::SnoozeUpdate)),
            Status::Installing(_) if self.pending_quit.is_some() => {
                line("Closing when the update finishes...".into()).height(28)
            }
            Status::Installing(release) => {
                line(format!("Installing Grin {}...", release.version)).height(28)
            }
            Status::Installed => line("Updated, takes effect next launch".into()).push(dismiss()),
            Status::Failed { error, page_url } => line(error.clone())
                .push(action(
                    "Open page",
                    Message::OpenReleasePage(page_url.clone()),
                ))
                .push(dismiss()),
        }
        .into()
    }

    /// The emojis in the grid: search results, or the selected category.
    pub(crate) fn visible_emojis(&self) -> Vec<&Emoji> {
        let mut emojis = if self.search_query.is_empty() {
            self.db.get_category(&self.selected_category)
        } else {
            self.db.search(&self.search_query, &self.search_opts)
        };
        emojis.truncate(MAX_VISIBLE_EMOJIS);
        emojis
    }

    fn view_emoji_grid(&self) -> Element<'_, Message> {
        let cells: Vec<Element<'_, Message>> = self
            .visible_emojis()
            .into_iter()
            .enumerate()
            .map(|(i, emoji)| {
                button(center(emoji_text(&emoji.emoji, 22)))
                    .on_press(Message::EmojiClicked(emoji.hexcode.clone()))
                    .padding(0)
                    .width(Length::Fill)
                    .height(EMOJI_BUTTON_HEIGHT)
                    .style(if i == self.selected {
                        theme::emoji_button_selected
                    } else {
                        theme::emoji_button
                    })
                    .into()
            })
            .collect();

        scrollable(
            grid(cells)
                .columns(EMOJI_COLUMNS)
                .spacing(GRID_SPACING)
                .height(Length::Shrink),
        )
        .id(GRID_ID)
        .on_scroll(Message::GridScrolled)
        .height(Length::Fill)
        .direction(scrollable::Direction::Vertical(
            thin_scrollbar().spacing(6.0),
        ))
        .style(theme::scrollbar)
        .into()
    }

    fn view_category_bar(&self) -> Element<'_, Message> {
        let buttons = self.db.categories().iter().map(|category| {
            let selected = category.id == self.selected_category;
            let marker = container(row![]).width(22).height(2).style(if selected {
                theme::accent_bar
            } else {
                |_: &iced::Theme| container::Style::default()
            });
            let glyph: Element<'_, Message> = match icons::category(&category.icon) {
                Some(handle) => icon(handle, 16.0).into(),
                None => text("?").into(),
            };

            button(column![glyph, marker].spacing(4).align_x(iced::Center))
                .on_press(Message::CategorySelected(category.id.clone()))
                .padding(Padding {
                    top: 8.0,
                    right: 0.0,
                    bottom: 4.0,
                    left: 0.0,
                })
                .width(Length::Fill)
                .style(theme::ghost)
                .into()
        });

        container(row(buttons).spacing(2))
            .padding(Padding {
                top: 2.0,
                right: 8.0,
                bottom: 4.0,
                left: 8.0,
            })
            .width(Length::Fill)
            .into()
    }

    fn view_selection_buffer(&self) -> Element<'_, Message> {
        row![
            emoji_text(self.selection_buffer.join(""), 20).width(Length::Fill),
            button("Clear")
                .on_press(Message::SelectionBufferCleared)
                .padding(5)
                .style(theme::ghost),
            button("Copy")
                .on_press(Message::CopySelectionBuffer)
                .padding(5)
                .style(theme::ghost),
        ]
        .spacing(10)
        .align_y(iced::Center)
        .into()
    }

    fn view_settings(&self) -> Element<'_, Message> {
        let settings = &self.settings;

        let skin_tones = row(SKIN_TONES.iter().map(|&(code, name)| {
            let style = if settings.skintone_modifier == code {
                theme::ghost_active
            } else {
                theme::ghost
            };
            button(text(name).size(12))
                .on_press(Message::SkinToneChanged(code.to_string()))
                .padding(6)
                .style(style)
                .into()
        }))
        .spacing(4)
        .wrap()
        .vertical_spacing(4);

        let content = column![
            text("Settings").size(18),
            section_heading("Behavior", 8.0),
            toggle_row(
                "Auto-paste emoji after selecting",
                settings.auto_paste,
                Setting::AutoPaste
            ),
            toggle_row(
                "Use xdotool for auto-paste (X11)",
                settings.auto_paste_xdotool,
                Setting::AutoPasteXdotool
            ),
            toggle_row(
                "Start minimized to background",
                settings.load_hidden_on_startup,
                Setting::LoadHiddenOnStartup
            ),
            toggle_row(
                "Minimize on Escape instead of closing",
                settings.iconify_on_esc,
                Setting::IconifyOnEsc
            ),
            section_heading("Emoji Display", 12.0),
            skin_tones,
            section_heading("Updates", 12.0),
            self.view_update_settings(),
            container(
                button(text("Close").size(14))
                    .on_press(Message::HideSettings)
                    .padding(8)
                    .style(theme::ghost)
            )
            .padding(Padding {
                top: 16.0,
                ..Padding::ZERO
            }),
        ]
        .spacing(4);

        frame(
            scrollable(container(content).padding(16).width(Length::Fill))
                .height(Length::Fill)
                .direction(scrollable::Direction::Vertical(thin_scrollbar()))
                .style(theme::scrollbar),
        )
    }

    fn view_update_settings(&self) -> Element<'_, Message> {
        if !self.updates_supported {
            return text("Updates are managed outside the app").size(13).into();
        }
        column![
            toggle_row(
                "Check for updates",
                self.settings.check_for_updates,
                Setting::CheckForUpdates
            ),
            button(text("Check now").size(12))
                .on_press(Message::CheckNow)
                .padding(6)
                .style(theme::ghost),
            self.view_update_status(),
        ]
        .spacing(4)
        .into()
    }
}

fn section_heading(title: &str, space_above: f32) -> Element<'_, Message> {
    container(text(title).size(13).color(theme::ACCENT))
        .padding(Padding {
            top: space_above,
            bottom: 4.0,
            ..Padding::ZERO
        })
        .into()
}

fn toggle_row(label: &str, enabled: bool, setting: Setting) -> Element<'_, Message> {
    row![
        button(if enabled { "✓" } else { "○" })
            .on_press(Message::SettingToggled(setting))
            .padding(4)
            .style(theme::ghost),
        text(label).size(13).width(Length::Fill),
    ]
    .spacing(8)
    .into()
}
