//! Symbolic icons compiled into the binary.

use iced::widget::svg::Handle;

macro_rules! icon {
    ($name:literal) => {
        Handle::from_memory(include_bytes!(concat!("../assets/icons/", $name, ".svg")).as_slice())
    };
}

pub fn search() -> Handle {
    icon!("search")
}

pub fn menu() -> Handle {
    icon!("menu")
}

pub fn close() -> Handle {
    icon!("close")
}

/// The icon for a category's `icon` name from the emoji dataset.
pub fn category(name: &str) -> Option<Handle> {
    Some(match name {
        "history-undo-symbolic" => icon!("history-undo-symbolic"),
        "sentiment-very-satisfied-symbolic" => icon!("sentiment-very-satisfied-symbolic"),
        "bear-symbolic" => icon!("bear-symbolic"),
        "restaurant-symbolic" => icon!("restaurant-symbolic"),
        "driving-symbolic" => icon!("driving-symbolic"),
        "birthday-symbolic" => icon!("birthday-symbolic"),
        "baseball-symbolic" => icon!("baseball-symbolic"),
        "lightbulb-symbolic" => icon!("lightbulb-symbolic"),
        "input-keyboard-numlock-symbolic" => icon!("input-keyboard-numlock-symbolic"),
        "flag-filled-symbolic" => icon!("flag-filled-symbolic"),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use smile_data::EmojiDatabase;

    #[test]
    fn every_category_has_an_icon() {
        let db = EmojiDatabase::embedded().unwrap();
        for category in db.categories() {
            assert!(
                super::category(&category.icon).is_some(),
                "no icon for {}",
                category.icon
            );
        }
    }
}
