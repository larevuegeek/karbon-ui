//! Langue de mise en forme : celle fixée par l'application (une valeur pour tout le
//! processus, lue par les fonctions libres du module), et les données propres à chaque
//! langue (séparateurs, unités, mots du temps relatif, mois).
use std::sync::atomic::{AtomicU8, Ordering};

/// Language used to format numbers, durations and dates, like a BCP 47 tag given to
/// the web's `Intl` API.
///
/// The formatting methods are also available as free functions of [`crate::intl`],
/// which use the locale set with [`set_locale`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Locale {
    /// English (United States conventions: `9,440`, `Nov 7, 2026, 4:20 AM`).
    #[default]
    English,
    /// French (`9 440`, `7 nov. 2026, 04:20`).
    French,
    /// German (`9.440`, `07.11.2026, 04:20`).
    German,
    /// Spanish (`9440`, `12.345`, `7 nov 2026, 4:20`).
    Spanish,
    /// Italian (`9.440`, `7 nov 2026, 04:20`).
    Italian,
    /// Simplified Chinese (`9,440`, `2026年11月7日 04:20`).
    Chinese,
    /// Russian (`9 440`, `7 нояб. 2026 г., 04:20`).
    Russian,
}

impl Locale {
    /// Every supported locale.
    pub const ALL: [Self; 7] = [
        Self::English,
        Self::French,
        Self::German,
        Self::Spanish,
        Self::Italian,
        Self::Chinese,
        Self::Russian,
    ];
    /// Locale of a language tag: `"fr"`, `"fr-CA"`, `"de_DE.UTF-8"`… The language part
    /// decides; an unsupported language gives [`Locale::English`].
    ///
    /// ```
    /// use karbon_ui::intl::Locale;
    ///
    /// assert_eq!(Locale::parse("fr-FR"), Locale::French);
    /// assert_eq!(Locale::parse("de_DE.UTF-8"), Locale::German);
    /// assert_eq!(Locale::parse("ru_RU.UTF-8"), Locale::Russian);
    /// assert_eq!(Locale::parse("ja"), Locale::English);
    /// ```
    pub fn parse(tag: &str) -> Self {
        let language = tag
            .split(['-', '_', '.', '@'])
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        match language.as_str() {
            "fr" => Self::French,
            "de" => Self::German,
            "es" => Self::Spanish,
            "it" => Self::Italian,
            "zh" => Self::Chinese,
            "ru" => Self::Russian,
            _ => Self::English,
        }
    }
    /// Two-letter language code (`"en"`, `"fr"`…).
    pub fn tag(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::French => "fr",
            Self::German => "de",
            Self::Spanish => "es",
            Self::Italian => "it",
            Self::Chinese => "zh",
            Self::Russian => "ru",
        }
    }
    pub(super) fn data(self) -> &'static Data {
        match self {
            Self::English => &ENGLISH,
            Self::French => &FRENCH,
            Self::German => &GERMAN,
            Self::Spanish => &SPANISH,
            Self::Italian => &ITALIAN,
            Self::Chinese => &CHINESE,
            Self::Russian => &RUSSIAN,
        }
    }
    fn index(self) -> u8 {
        Self::ALL.iter().position(|l| *l == self).unwrap_or(0) as u8
    }
}

static CURRENT: AtomicU8 = AtomicU8::new(0);

/// Sets the locale used by the free functions of [`crate::intl`], for the whole process
/// (call it at start-up and when the user changes the language).
pub fn set_locale(locale: Locale) {
    CURRENT.store(locale.index(), Ordering::Relaxed);
}
/// Locale set with [`set_locale`]; [`Locale::English`] until then.
pub fn locale() -> Locale {
    Locale::ALL[usize::from(CURRENT.load(Ordering::Relaxed)) % Locale::ALL.len()]
}

/// Grammatical number of a count (CLDR plural category), to choose its translation.
///
/// English, French, German, Spanish, Italian and Chinese only use [`One`](Self::One)
/// and [`Other`](Self::Other); Russian uses [`One`](Self::One), [`Few`](Self::Few) and
/// [`Many`](Self::Many) for whole numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Plural {
    /// Singular form (`1 track`; in French also `0 titre`; in Russian `1 трек`,
    /// `21 трек`).
    One,
    /// Form for a few, in Russian `2 трека`, `4 трека`, `22 трека`.
    Few,
    /// Form for many, in Russian `0 треков`, `5 треков`, `11 треков`.
    Many,
    /// Plural form of the other languages.
    Other,
}

/// Formes d'un mot : un, quelques (russe `2 часа`), beaucoup ou pluriel.
pub(super) type Word = [&'static str; 3];

/// Mot à deux formes, singulier et pluriel.
const fn two(one: &'static str, other: &'static str) -> Word {
    [one, other, other]
}

/// Règle de pluriel de CLDR pour les entiers.
pub(super) enum Rule {
    /// Singulier pour 1 seulement.
    One,
    /// Singulier pour 0 et 1 (français).
    ZeroOne,
    /// Un, quelques, beaucoup (russe).
    Slavic,
}

/// Données d'une langue, reprises des formats courts, moyens et longs de CLDR.
pub(super) struct Data {
    pub group: &'static str,
    pub decimal: char,
    /// Chiffres à partir desquels on groupe : 4 (`9,440`), ou 5 en espagnol (`9440`).
    pub min_grouping: usize,
    /// Jours, heures, minutes d'une durée (`25 j 6 h`, `3 h 05 min`).
    pub duration_units: [&'static str; 3],
    /// Temps relatif long : modèle (`{}` = nombre et unité), « maintenant », « hier »,
    /// minutes, heures, jours, mois, ans.
    pub ago: &'static str,
    pub now: &'static str,
    pub yesterday: &'static str,
    pub units: [Word; 5],
    /// Temps relatif court : « à l'instant », puis minutes, heures, jours abrégés.
    pub just_now: &'static str,
    pub short_units: [&'static str; 3],
    /// Mois abrégés, puis en entier, tels qu'après un jour (génitif russe `5 мая`).
    pub months: [&'static str; 12],
    pub months_long: [&'static str; 12],
    /// Mois en entier sans jour (nominatif russe `май 2026`) ; `None` : `months_long`.
    pub months_alone: Option<[&'static str; 12]>,
    /// Octets, kilo-, méga-, giga-, téraoctets (multiples de 1 024).
    pub byte_units: [&'static str; 5],
    pub plural: Rule,
}

const ENGLISH: Data = Data {
    group: ",",
    decimal: '.',
    min_grouping: 4,
    duration_units: ["d", "h", "min"],
    ago: "{} ago",
    now: "now",
    yesterday: "yesterday",
    units: [
        two("minute", "minutes"),
        two("hour", "hours"),
        two("day", "days"),
        two("month", "months"),
        two("year", "years"),
    ],
    just_now: "just now",
    short_units: ["min", "h", "d"],
    months: [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ],
    months_long: [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ],
    months_alone: None,
    byte_units: ["B", "KB", "MB", "GB", "TB"],
    plural: Rule::One,
};
const FRENCH: Data = Data {
    group: "\u{202f}",
    decimal: ',',
    min_grouping: 4,
    duration_units: ["j", "h", "min"],
    ago: "il y a {}",
    now: "maintenant",
    yesterday: "hier",
    units: [
        two("minute", "minutes"),
        two("heure", "heures"),
        two("jour", "jours"),
        two("mois", "mois"),
        two("an", "ans"),
    ],
    just_now: "à l’instant",
    short_units: ["min", "h", "j"],
    months: [
        "janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.",
        "déc.",
    ],
    months_long: [
        "janvier",
        "février",
        "mars",
        "avril",
        "mai",
        "juin",
        "juillet",
        "août",
        "septembre",
        "octobre",
        "novembre",
        "décembre",
    ],
    months_alone: None,
    byte_units: ["o", "Ko", "Mo", "Go", "To"],
    plural: Rule::ZeroOne,
};
const GERMAN: Data = Data {
    group: ".",
    decimal: ',',
    min_grouping: 4,
    duration_units: ["T.", "Std.", "Min."],
    ago: "vor {}",
    now: "jetzt",
    yesterday: "gestern",
    units: [
        two("Minute", "Minuten"),
        two("Stunde", "Stunden"),
        two("Tag", "Tagen"),
        two("Monat", "Monaten"),
        two("Jahr", "Jahren"),
    ],
    just_now: "gerade eben",
    short_units: ["Min.", "Std.", "T."],
    months: [
        "Jan.", "Feb.", "März", "Apr.", "Mai", "Juni", "Juli", "Aug.", "Sept.", "Okt.", "Nov.",
        "Dez.",
    ],
    months_long: [
        "Januar",
        "Februar",
        "März",
        "April",
        "Mai",
        "Juni",
        "Juli",
        "August",
        "September",
        "Oktober",
        "November",
        "Dezember",
    ],
    months_alone: None,
    byte_units: ["B", "KB", "MB", "GB", "TB"],
    plural: Rule::One,
};
const SPANISH: Data = Data {
    group: ".",
    decimal: ',',
    min_grouping: 5,
    duration_units: ["d", "h", "min"],
    ago: "hace {}",
    now: "ahora",
    yesterday: "ayer",
    units: [
        two("minuto", "minutos"),
        two("hora", "horas"),
        two("día", "días"),
        two("mes", "meses"),
        two("año", "años"),
    ],
    just_now: "justo ahora",
    short_units: ["min", "h", "d"],
    months: [
        "ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sept", "oct", "nov", "dic",
    ],
    months_long: [
        "enero",
        "febrero",
        "marzo",
        "abril",
        "mayo",
        "junio",
        "julio",
        "agosto",
        "septiembre",
        "octubre",
        "noviembre",
        "diciembre",
    ],
    months_alone: None,
    byte_units: ["B", "KB", "MB", "GB", "TB"],
    plural: Rule::One,
};
const ITALIAN: Data = Data {
    group: ".",
    decimal: ',',
    min_grouping: 4,
    duration_units: ["g", "h", "min"],
    ago: "{} fa",
    now: "ora",
    yesterday: "ieri",
    units: [
        two("minuto", "minuti"),
        two("ora", "ore"),
        two("giorno", "giorni"),
        two("mese", "mesi"),
        two("anno", "anni"),
    ],
    just_now: "proprio ora",
    short_units: ["min", "h", "g"],
    months: [
        "gen", "feb", "mar", "apr", "mag", "giu", "lug", "ago", "set", "ott", "nov", "dic",
    ],
    months_long: [
        "gennaio",
        "febbraio",
        "marzo",
        "aprile",
        "maggio",
        "giugno",
        "luglio",
        "agosto",
        "settembre",
        "ottobre",
        "novembre",
        "dicembre",
    ],
    months_alone: None,
    byte_units: ["B", "KB", "MB", "GB", "TB"],
    plural: Rule::One,
};
const CHINESE: Data = Data {
    group: ",",
    decimal: '.',
    min_grouping: 4,
    duration_units: ["天", "小时", "分钟"],
    ago: "{}前",
    now: "刚刚",
    yesterday: "昨天",
    units: [
        two("分钟", "分钟"),
        two("小时", "小时"),
        two("天", "天"),
        two("个月", "个月"),
        two("年", "年"),
    ],
    just_now: "刚刚",
    short_units: ["分钟", "小时", "天"],
    months: CHINESE_MONTHS,
    months_long: CHINESE_MONTHS,
    months_alone: None,
    byte_units: ["B", "KB", "MB", "GB", "TB"],
    plural: Rule::One,
};
const CHINESE_MONTHS: [&str; 12] = [
    "1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月", "12月",
];
const RUSSIAN: Data = Data {
    group: "\u{a0}",
    decimal: ',',
    min_grouping: 4,
    duration_units: ["дн.", "ч", "мин"],
    ago: "{} назад",
    now: "сейчас",
    yesterday: "вчера",
    units: [
        ["минуту", "минуты", "минут"],
        ["час", "часа", "часов"],
        ["день", "дня", "дней"],
        ["месяц", "месяца", "месяцев"],
        ["год", "года", "лет"],
    ],
    just_now: "только что",
    short_units: ["мин.", "ч", "дн."],
    months: [
        "янв.",
        "февр.",
        "мар.",
        "апр.",
        "мая",
        "июн.",
        "июл.",
        "авг.",
        "сент.",
        "окт.",
        "нояб.",
        "дек.",
    ],
    months_long: [
        "января",
        "февраля",
        "марта",
        "апреля",
        "мая",
        "июня",
        "июля",
        "августа",
        "сентября",
        "октября",
        "ноября",
        "декабря",
    ],
    months_alone: Some([
        "январь",
        "февраль",
        "март",
        "апрель",
        "май",
        "июнь",
        "июль",
        "август",
        "сентябрь",
        "октябрь",
        "ноябрь",
        "декабрь",
    ]),
    byte_units: ["Б", "КБ", "МБ", "ГБ", "ТБ"],
    plural: Rule::Slavic,
};
