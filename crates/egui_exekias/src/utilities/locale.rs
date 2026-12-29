use std::collections::BTreeMap;

/// App-provided translations with regional, language and fallback lookup.
#[derive(Debug, Clone)]
pub struct Messages {
    fallback: String,
    tables: BTreeMap<String, BTreeMap<String, String>>,
}
fn normalize(locale: &str) -> String {
    locale.trim().replace('_', "-").to_ascii_lowercase()
}
impl Messages {
    /// Set the default locale for untranslated messages.
    pub fn new(fallback: &str) -> Self {
        Self {
            fallback: normalize(fallback),
            tables: BTreeMap::new(),
        }
    }
    /// Merge translations, replacing earlier entries with the same key.
    pub fn add(
        &mut self,
        locale: &str,
        entries: impl IntoIterator<Item = (impl Into<String>, impl Into<String>)>,
    ) {
        self.tables.entry(normalize(locale)).or_default().extend(
            entries
                .into_iter()
                .map(|(key, value)| (key.into(), value.into())),
        );
    }
    /// Bind a locale once per panel or frame.
    pub fn language(&self, locale: &str) -> Language<'_> {
        let mut tables = Vec::new();
        for language in [normalize(locale), self.fallback.clone()] {
            let mut tag = language.as_str();
            loop {
                if let Some(table) = self.tables.get(tag) {
                    tables.push(table);
                }
                let Some((parent, _)) = tag.rsplit_once('-') else {
                    break;
                };
                tag = parent;
            }
        }
        Language { tables }
    }
}
/// Borrowed translation tables in resolution order.
pub struct Language<'a> {
    tables: Vec<&'a BTreeMap<String, String>>,
}
impl Language<'_> {
    /// Return a localized string or the original key when no translation exists.
    pub fn text<'a>(&'a self, key: &'a str) -> &'a str {
        self.tables
            .iter()
            .find_map(|table| table.get(key))
            .map_or(key, String::as_str)
    }
    /// Substitute named placeholders such as `{count}` without expanding values recursively.
    pub fn format(&self, key: &str, args: &[(&str, &str)]) -> String {
        let mut remaining = self.text(key);
        let mut out = String::new();
        while let Some((prefix, tail)) = remaining.split_once('{') {
            let Some((name, rest)) = tail.split_once('}') else {
                break;
            };
            out.push_str(prefix);
            if let Some((_, value)) = args.iter().find(|(key, _)| *key == name) {
                out.push_str(value);
            } else {
                out.push('{');
                out.push_str(name);
                out.push('}');
            }
            remaining = rest;
        }
        out.push_str(remaining);
        out
    }
}
