//! Emoji database and tag search. No UI dependencies.

use serde::Deserialize;
use std::collections::HashMap;

const EMBEDDED_DATABASE: &str = include_str!("../data/emojis.json");

#[derive(Debug, Clone, Deserialize)]
pub struct Emoji {
    pub hexcode: String,
    pub emoji: String,
    pub group: String,
    /// Comma-separated search tags.
    pub tags: String,
    pub order: u32,
    #[serde(default)]
    pub skintones: Vec<Skintone>,
}

/// A skin tone variant of a base emoji.
#[derive(Debug, Clone, Deserialize)]
pub struct Skintone {
    pub hexcode: String,
    pub emoji: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct EmojiCategory {
    pub id: String,
    /// Symbolic icon name for the category button.
    pub icon: String,
}

/// Tag sources consulted by [`EmojiDatabase::search`].
#[derive(Debug, Clone)]
pub struct SearchOpts {
    /// Custom tags: hexcode to comma-separated tags.
    pub custom_tags: HashMap<String, String>,
    /// Localized tags: hexcode to comma-separated tags.
    pub localized_tags: Option<HashMap<String, String>>,
    pub use_localized_tags: bool,
    /// Keep matching English tags when localized tags are in use.
    pub merge_english_tags: bool,
}

impl Default for SearchOpts {
    fn default() -> Self {
        Self {
            custom_tags: HashMap::new(),
            localized_tags: None,
            use_localized_tags: false,
            merge_english_tags: true,
        }
    }
}

#[derive(Deserialize)]
struct Dataset {
    emojis: Vec<Emoji>,
    categories: Vec<EmojiCategory>,
}

pub struct EmojiDatabase {
    /// Sorted by `order`.
    emojis: Vec<Emoji>,
    categories: Vec<EmojiCategory>,
    by_hexcode: HashMap<String, usize>,
}

impl EmojiDatabase {
    /// Load the dataset compiled into the binary.
    pub fn embedded() -> Result<Self, serde_json::Error> {
        Self::from_json(EMBEDDED_DATABASE)
    }

    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        let Dataset {
            mut emojis,
            categories,
        } = serde_json::from_str(json)?;
        emojis.sort_by_key(|e| e.order);
        let by_hexcode = emojis
            .iter()
            .enumerate()
            .map(|(i, e)| (e.hexcode.clone(), i))
            .collect();
        Ok(Self {
            emojis,
            categories,
            by_hexcode,
        })
    }

    /// Emojis in a category, in display order.
    pub fn get_category(&self, category_id: &str) -> Vec<&Emoji> {
        self.emojis
            .iter()
            .filter(|e| e.group == category_id)
            .collect()
    }

    /// Categories in display order.
    pub fn categories(&self) -> &[EmojiCategory] {
        &self.categories
    }

    pub fn get_emoji(&self, hexcode: &str) -> Option<&Emoji> {
        self.by_hexcode.get(hexcode).map(|&i| &self.emojis[i])
    }

    /// Emojis with a tag that starts with `query` (case-insensitive), or whose
    /// glyph equals `query`.
    pub fn search(&self, query: &str, opts: &SearchOpts) -> Vec<&Emoji> {
        if query.is_empty() {
            return Vec::new();
        }

        let query_lower = query.to_lowercase();
        let use_english = !opts.use_localized_tags || opts.merge_english_tags;
        let localized = opts
            .localized_tags
            .as_ref()
            .filter(|_| opts.use_localized_tags);

        self.emojis
            .iter()
            .filter(|e| {
                e.emoji == query
                    || (use_english && has_tag_prefix(&e.tags, &query_lower))
                    || opts
                        .custom_tags
                        .get(&e.hexcode)
                        .is_some_and(|t| has_tag_prefix(t, &query_lower))
                    || localized
                        .and_then(|l| l.get(&e.hexcode))
                        .is_some_and(|t| has_tag_prefix(t, &query_lower))
            })
            .collect()
    }

    pub fn len(&self) -> usize {
        self.emojis.len()
    }

    pub fn is_empty(&self) -> bool {
        self.emojis.is_empty()
    }
}

fn has_tag_prefix(tags: &str, prefix_lower: &str) -> bool {
    tags.split(',')
        .any(|tag| tag.trim().to_lowercase().starts_with(prefix_lower))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn db() -> EmojiDatabase {
        EmojiDatabase::embedded().expect("embedded dataset parses")
    }

    #[test]
    fn loads_embedded_dataset() {
        let db = db();
        assert!(db.len() > 1000);
        assert_eq!(db.categories().len(), 10);
        assert_eq!(db.categories()[0].id, "recents");
    }

    #[test]
    fn category_is_sorted_by_order() {
        let db = db();
        let smileys = db.get_category("smileys-emotion");
        assert!(!smileys.is_empty());
        assert!(smileys.windows(2).all(|w| w[0].order <= w[1].order));
    }

    #[test]
    fn every_category_has_an_icon() {
        assert!(db().categories().iter().all(|c| !c.icon.is_empty()));
    }

    #[test]
    fn get_emoji_by_hexcode() {
        assert_eq!(db().get_emoji("1F600").unwrap().emoji, "😀");
        assert!(db().get_emoji("nope").is_none());
    }

    #[test]
    fn search_matches_tag_prefix() {
        let db = db();
        let results = db.search("smil", &SearchOpts::default());
        assert!(!results.is_empty());
        assert!(
            results
                .iter()
                .all(|e| has_tag_prefix(&e.tags, "smil") || e.emoji == "smil")
        );
    }

    #[test]
    fn search_is_case_insensitive() {
        let db = db();
        let opts = SearchOpts::default();
        assert_eq!(
            db.search("SMILE", &opts).len(),
            db.search("smile", &opts).len()
        );
    }

    #[test]
    fn search_matches_glyph() {
        let db = db();
        let results = db.search("😀", &SearchOpts::default());
        assert_eq!(results[0].emoji, "😀");
    }

    #[test]
    fn search_empty_query_is_empty() {
        assert!(db().search("", &SearchOpts::default()).is_empty());
    }

    #[test]
    fn search_uses_custom_tags() {
        let db = db();
        let mut opts = SearchOpts::default();
        opts.custom_tags.insert("1F600".into(), "zzzcustom,".into());
        let results = db.search("zzzcustom", &opts);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].hexcode, "1F600");
    }

    #[test]
    fn localized_tags_can_replace_english() {
        let db = db();
        let opts = SearchOpts {
            localized_tags: Some(HashMap::from([(
                "1F600".to_string(),
                "sorriso".to_string(),
            )])),
            use_localized_tags: true,
            merge_english_tags: false,
            ..SearchOpts::default()
        };
        assert_eq!(db.search("sorriso", &opts).len(), 1);
        assert!(db.search("grinning", &opts).is_empty());
    }
}
