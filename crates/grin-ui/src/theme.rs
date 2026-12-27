//! Colors and widget styles. The palette follows the dark libadwaita look of
//! the original Smile.

use iced::widget::{button, container, scrollable, svg, text_input};
use iced::{Background, Border, Color, Theme};

const WINDOW: Color = Color::from_rgb8(0x24, 0x24, 0x28);
const GRID_PANEL: Color = Color::from_rgb8(0x1d, 0x1d, 0x21);
const SURFACE: Color = Color::from_rgb8(0x34, 0x34, 0x36);
const SURFACE_HOVER: Color = Color::from_rgb8(0x40, 0x40, 0x44);
const SURFACE_PRESSED: Color = Color::from_rgb8(0x4a, 0x4a, 0x4e);
const FIELD: Color = Color::from_rgb8(0x38, 0x38, 0x3c);
const OUTLINE: Color = Color::from_rgb8(0x3a, 0x3a, 0x3e);
pub const TEXT: Color = Color::from_rgb8(0xe6, 0xe6, 0xe8);
const MUTED: Color = Color::from_rgb8(0x8e, 0x8e, 0x92);
pub const ACCENT: Color = Color::from_rgb8(0xff, 0x88, 0x8c);

fn rounded(radius: f32) -> Border {
    Border {
        radius: radius.into(),
        ..Border::default()
    }
}

fn button_style(background: Color, radius: f32) -> button::Style {
    button::Style {
        background: Some(Background::Color(background)),
        text_color: TEXT,
        border: rounded(radius),
        ..button::Style::default()
    }
}

/// The frameless window: rounded, with a faint outline.
pub fn window(_: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(WINDOW)),
        text_color: Some(TEXT),
        border: Border {
            color: OUTLINE,
            width: 1.0,
            radius: 14.0.into(),
        },
        ..container::Style::default()
    }
}

/// The darker panel behind the emoji grid.
pub fn grid_panel(_: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(GRID_PANEL)),
        border: rounded(10.0),
        ..container::Style::default()
    }
}

/// The rounded field that holds the search icon and input.
pub fn search_field(_: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(FIELD)),
        border: rounded(12.0),
        ..container::Style::default()
    }
}

/// The strip that offers an update.
pub fn update_bar(_: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(SURFACE)),
        border: rounded(10.0),
        ..container::Style::default()
    }
}

pub fn separator(_: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(OUTLINE)),
        ..container::Style::default()
    }
}

/// The active category marker.
pub fn accent_bar(_: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(ACCENT)),
        border: rounded(1.0),
        ..container::Style::default()
    }
}

/// Text input without its own chrome; it sits inside [`search_field`].
pub fn search_input(_: &Theme, _: text_input::Status) -> text_input::Style {
    text_input::Style {
        background: Background::Color(Color::TRANSPARENT),
        border: Border::default(),
        icon: MUTED,
        placeholder: MUTED,
        value: TEXT,
        selection: Color { a: 0.4, ..ACCENT },
    }
}

pub fn emoji_button(_: &Theme, status: button::Status) -> button::Style {
    button_style(
        match status {
            button::Status::Active | button::Status::Disabled => SURFACE,
            button::Status::Hovered => SURFACE_HOVER,
            button::Status::Pressed => SURFACE_PRESSED,
        },
        10.0,
    )
}

/// The keyboard-selected emoji.
pub fn emoji_button_selected(theme: &Theme, status: button::Status) -> button::Style {
    let mut style = emoji_button(theme, status);
    style.border.color = ACCENT;
    style.border.width = 2.0;
    style
}

/// Round button for window actions.
pub fn circle_button(_: &Theme, status: button::Status) -> button::Style {
    button_style(
        match status {
            button::Status::Active | button::Status::Disabled => FIELD,
            button::Status::Hovered => SURFACE_HOVER,
            button::Status::Pressed => SURFACE_PRESSED,
        },
        100.0,
    )
}

/// No background until hovered.
pub fn ghost(_: &Theme, status: button::Status) -> button::Style {
    button_style(
        match status {
            button::Status::Active | button::Status::Disabled => Color::TRANSPARENT,
            button::Status::Hovered => SURFACE,
            button::Status::Pressed => SURFACE_PRESSED,
        },
        8.0,
    )
}

/// A selected option among ghost buttons.
pub fn ghost_active(_: &Theme, _: button::Status) -> button::Style {
    button::Style {
        border: Border {
            color: ACCENT,
            width: 1.5,
            radius: 8.0.into(),
        },
        ..button_style(SURFACE, 8.0)
    }
}

pub fn scrollbar(_: &Theme, status: scrollable::Status) -> scrollable::Style {
    let hovered = matches!(
        status,
        scrollable::Status::Hovered { .. } | scrollable::Status::Dragged { .. }
    );
    let rail = scrollable::Rail {
        background: None,
        border: Border::default(),
        scroller: scrollable::Scroller {
            background: Background::Color(if hovered { MUTED } else { SURFACE_PRESSED }),
            border: rounded(2.0),
        },
    };
    scrollable::Style {
        container: container::Style::default(),
        vertical_rail: rail,
        horizontal_rail: rail,
        gap: None,
        auto_scroll: scrollable::AutoScroll {
            background: Background::Color(SURFACE),
            border: rounded(100.0),
            shadow: iced::Shadow::default(),
            icon: TEXT,
        },
    }
}

/// Tint a symbolic icon.
pub fn icon_color(color: Color) -> impl Fn(&Theme, svg::Status) -> svg::Style {
    move |_, _| svg::Style { color: Some(color) }
}
