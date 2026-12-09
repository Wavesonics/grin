use iced::widget::{column, container, row, scrollable, text};
use iced::{Element, Font, Length, Size, Task, Theme};

const EMOJI_FONT: Font = Font::with_name("Noto Color Emoji");

fn emoji_cell(s: String) -> Element<'static, ()> {
    container(
        text(s)
            .size(40)
            .font(EMOJI_FONT)
            .shaping(iced::widget::text::Shaping::Advanced),
    )
    .center_x(Length::Fill)
    .center_y(Length::Fill)
    .width(80)
    .height(80)
    .into()
}

fn section(title: &str, emojis: &[&str]) -> Element<'static, ()> {
    let cells: Vec<Element<'static, ()>> =
        emojis.iter().map(|e| emoji_cell(e.to_string())).collect();
    column![text(title.to_string()).size(18), row(cells).spacing(4)]
        .spacing(8)
        .into()
}

#[derive(Debug, Clone)]
struct State;

fn boot() -> (State, Task<()>) {
    (State, Task::none())
}

fn update(_state: &mut State, _message: ()) -> Task<()> {
    Task::none()
}

const BASIC: &[&str] = &["😀", "😁", "😂", "🤣", "😃", "😄", "😅", "😆", "😉", "😍"];
const ZWJ: &[&str] = &[
    "👨‍👩‍👧‍👦", // family
    "👩‍❤️‍👨", // couple with heart
    "🏳️‍🌈", // rainbow flag
    "🐦‍⬛", // bird (newer ZWJ)
    "🧑‍🔬", // scientist
];
const SKINTONES: &[&str] = &["👋", "👋🏻", "👋🏼", "👋🏽", "👋🏾", "👋🏿"];
const FLAGS: &[&str] = &[
    "🇺🇸",
    "🇩🇰",
    "🇯🇵",
    "🇧🇷",
    "🇿🇦", // country flags
    "🏴󠁧󠁢󠁥󠁮󠁧󠁿",
    "🏴󠁧󠁢󠁳󠁣󠁴󠁿",
    "🏴󠁧󠁢󠁷󠁬󠁳󠁿", // subdivision tags
];
const VARIANTS: &[&str] = &["☺", "☺️", "1️⃣", "2️⃣", "🔟", "❤", "❤️"];
const MIXED_TEXT: &str = "Mixed line: hello 😀 world 🌍 done ✅";

fn view(_state: &State) -> Element<'_, ()> {
    let mixed = container(
        text(MIXED_TEXT.to_string())
            .size(24)
            .shaping(iced::widget::text::Shaping::Advanced),
    )
    .padding(10);

    let grid = column![
        section("Basic", BASIC),
        section("ZWJ sequences", ZWJ),
        section("Skin tones", SKINTONES),
        section("Flags (country + subdivision)", FLAGS),
        section("Variation selectors / keycaps", VARIANTS),
        mixed,
    ]
    .spacing(20)
    .padding(20);

    scrollable(grid)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn main() -> iced::Result {
    iced::application(boot, update, view)
        .title("Emoji spike")
        .theme(|_state: &State| Theme::Dark)
        .window(iced::window::Settings {
            size: Size::new(1000.0, 800.0),
            ..Default::default()
        })
        .run()
}
