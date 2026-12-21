//! Le catalogue du processus et les fonctions de traduction dans la langue courante.
use super::{Catalog, Locale, Plural, locale, number};
use std::sync::{Arc, RwLock};

static CATALOG: RwLock<Option<Arc<Catalog>>> = RwLock::new(None);

/// Installs the translations used by [`t`], [`t_with`] and [`t_count`], for the whole
/// process (once at start-up, before the first view).
pub fn set_catalog(catalog: Catalog) {
    *CATALOG.write().unwrap_or_else(|e| e.into_inner()) = Some(Arc::new(catalog));
}

/// The catalog installed with [`set_catalog`], if any.
pub fn catalog() -> Option<Arc<Catalog>> {
    CATALOG.read().unwrap_or_else(|e| e.into_inner()).clone()
}

/// Text of `key` in the current [`locale`], else in the catalog's fallback language,
/// else the key itself (also without a catalog), like `$t` in web frameworks.
///
/// ```
/// use karbon_ui::intl::{self, Catalog, Locale};
///
/// let mut catalog = Catalog::new();
/// catalog.add(Locale::English, r#"{"player": {"next": "Next"}}"#).unwrap();
/// catalog.add(Locale::French, r#"{"player": {"next": "Suivant"}}"#).unwrap();
/// intl::set_catalog(catalog);
/// intl::set_locale(Locale::French);
/// assert_eq!(intl::t("player.next"), "Suivant");
/// # intl::set_locale(Locale::English);
/// ```
pub fn t(key: &str) -> String {
    match catalog() {
        Some(catalog) => catalog.text(locale(), key),
        None => key.to_string(),
    }
}

/// [`t`] with each `{name}` of the text replaced by its value.
///
/// ```
/// use karbon_ui::intl::{self, Catalog, Locale};
///
/// let mut catalog = Catalog::new();
/// catalog.add(Locale::English, r#"{"album": {"by": "Other albums by {a}"}}"#).unwrap();
/// intl::set_catalog(catalog);
/// assert_eq!(intl::t_with("album.by", &[("a", "Björk")]), "Other albums by Björk");
/// ```
pub fn t_with(key: &str, values: &[(&str, &str)]) -> String {
    let mut text = t(key);
    for (name, value) in values {
        text = text.replace(&format!("{{{name}}}"), value);
    }
    text
}

/// The singular (`one`) or plural (`other`) text for `count` in the current language,
/// with `{n}` replaced by the count in the locale's digits: `1 track`, `9,440 tracks`.
///
/// Languages with more forms ([`Plural::Few`], [`Plural::Many`], in Russian) read the
/// key `other` followed by `_few` or `_many` when the current language has it, else
/// `other` itself (then the catalog's fallback language, as with [`t`]).
///
/// ```
/// use karbon_ui::intl::{self, Catalog, Locale};
///
/// let mut catalog = Catalog::new();
/// catalog.add(Locale::English, r#"{"track_one": "{n} track", "tracks_n": "{n} tracks"}"#).unwrap();
/// catalog.add(Locale::Russian, r#"{
///     "track_one": "{n} трек",
///     "tracks_n": "{n} треков",
///     "tracks_n_few": "{n} трека"
/// }"#).unwrap();
/// intl::set_catalog(catalog);
/// intl::set_locale(Locale::English);
/// assert_eq!(intl::t_count(9440, "track_one", "tracks_n"), "9,440 tracks");
/// assert_eq!(intl::t_count(1, "track_one", "tracks_n"), "1 track");
/// intl::set_locale(Locale::Russian);
/// assert_eq!(intl::t_count(21, "track_one", "tracks_n"), "21 трек");
/// assert_eq!(intl::t_count(3, "track_one", "tracks_n"), "3 трека");
/// assert_eq!(intl::t_count(11, "track_one", "tracks_n"), "11 треков"); // no `_many`: `other`
/// # intl::set_locale(Locale::English);
/// ```
pub fn t_count(count: i64, one: &str, other: &str) -> String {
    let key = count_key(catalog().as_deref(), locale(), count, one, other);
    t_with(&key, &[("n", &number(count))])
}

/// Clé du nombre `count` : `one`, `other`, ou `other` suivi de `_few` ou `_many` quand
/// la langue même l'a.
pub(super) fn count_key(
    catalog: Option<&Catalog>,
    locale: Locale,
    count: i64,
    one: &str,
    other: &str,
) -> String {
    let suffix = match locale.plural(count) {
        Plural::One => return one.into(),
        Plural::Few => "few",
        Plural::Many => "many",
        _ => return other.into(),
    };
    let key = format!("{other}_{suffix}");
    if catalog.is_some_and(|c| c.own(locale, &key).is_some()) {
        key
    } else {
        other.into()
    }
}
