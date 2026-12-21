//! Formats de chaque langue, comparés à ceux d'`Intl` dans un navigateur.
use super::*;

#[test]
fn numbers_follow_each_language() {
    let cases = [
        (Locale::English, "9,440", "1,234,567", "-12,000", "44.1"),
        (
            Locale::French,
            "9\u{202f}440",
            "1\u{202f}234\u{202f}567",
            "-12\u{202f}000",
            "44,1",
        ),
        (Locale::German, "9.440", "1.234.567", "-12.000", "44,1"),
        // L'espagnol ne groupe qu'à partir de cinq chiffres.
        (Locale::Spanish, "9440", "1.234.567", "-12.000", "44,1"),
        (Locale::Italian, "9.440", "1.234.567", "-12.000", "44,1"),
        (Locale::Chinese, "9,440", "1,234,567", "-12,000", "44.1"),
    ];
    for (locale, small, big, negative, decimal) in cases {
        assert_eq!(locale.number(9440), small, "{locale:?}");
        assert_eq!(locale.number(1_234_567), big, "{locale:?}");
        assert_eq!(locale.number(-12_000), negative, "{locale:?}");
        assert_eq!(locale.decimal(44.1, 1), decimal, "{locale:?}");
        assert_eq!(locale.number(602), "602");
        assert_eq!(locale.decimal(96., 1), "96");
    }
    assert_eq!(Locale::English.decimal(-0.04, 1), "0");
}

#[test]
fn clocks_and_durations() {
    let l = Locale::English;
    assert_eq!(l.clock(482.83), "8:02");
    assert_eq!(l.clock_padded(482.83), "08:02");
    assert_eq!(l.clock(3723.), "1:02:03");
    assert_eq!(l.clock(f64::NAN), "0:00");
    assert_eq!(
        Locale::French.duration(3. * 3600. + 13. * 60.),
        "3 h 13 min"
    );
    assert_eq!(Locale::French.duration(42. * 60.), "42 min");
    assert_eq!(
        Locale::French.duration(25. * 86_400. + 6. * 3600.),
        "25 j 6 h"
    );
    assert_eq!(
        Locale::English.duration(25. * 86_400. + 6. * 3600.),
        "25 d 6 h"
    );
    assert_eq!(
        Locale::German.duration(3. * 3600. + 5. * 60.),
        "3 Std. 05 Min."
    );
    assert_eq!(Locale::Italian.duration(2. * 86_400.), "2 g 0 h");
    assert_eq!(
        Locale::Chinese.duration(208. * 86_400. + 10. * 3600.),
        "208 天 10 小时"
    );
    assert_eq!(
        Locale::Chinese.duration(3. * 3600. + 5. * 60.),
        "3 小时 05 分钟"
    );
    assert_eq!(Locale::Chinese.duration(45. * 60.), "45 分钟");
    assert_eq!(Locale::Chinese.relative_time(400 * 86_400), "1 年前");
}

#[test]
fn relative_times_in_each_language() {
    let minutes = 8 * 60;
    let cases = [
        (
            Locale::English,
            "now",
            "8 minutes ago",
            "1 hour ago",
            "yesterday",
            "3 months ago",
        ),
        (
            Locale::French,
            "maintenant",
            "il y a 8 minutes",
            "il y a 1 heure",
            "hier",
            "il y a 3 mois",
        ),
        (
            Locale::German,
            "jetzt",
            "vor 8 Minuten",
            "vor 1 Stunde",
            "gestern",
            "vor 3 Monaten",
        ),
        (
            Locale::Spanish,
            "ahora",
            "hace 8 minutos",
            "hace 1 hora",
            "ayer",
            "hace 3 meses",
        ),
        (
            Locale::Italian,
            "ora",
            "8 minuti fa",
            "1 ora fa",
            "ieri",
            "3 mesi fa",
        ),
        (
            Locale::Chinese,
            "刚刚",
            "8 分钟前",
            "1 小时前",
            "昨天",
            "3 个月前",
        ),
    ];
    for (locale, now, mins, hour, yesterday, months) in cases {
        assert_eq!(locale.relative_time(20), now);
        assert_eq!(locale.relative_time(minutes), mins);
        assert_eq!(locale.relative_time(3600), hour);
        assert_eq!(locale.relative_time(86_400), yesterday);
        assert_eq!(locale.relative_time(90 * 86_400), months);
    }
    assert_eq!(Locale::French.relative_time(400 * 86_400), "il y a 1 an");
    assert_eq!(Locale::English.relative_time(-minutes), "8 minutes ago");
}

#[test]
fn short_relative_times() {
    assert_eq!(Locale::French.relative_time_short(30), "à l’instant");
    assert_eq!(Locale::French.relative_time_short(3 * 60), "il y a 3 min");
    assert_eq!(Locale::French.relative_time_short(4 * 86_400), "il y a 4 j");
    assert_eq!(Locale::English.relative_time_short(2 * 3600), "2 h ago");
    assert_eq!(Locale::German.relative_time_short(3 * 60), "vor 3 Min.");
    assert_eq!(Locale::Italian.relative_time_short(4 * 86_400), "4 g fa");
    assert_eq!(Locale::Chinese.relative_time_short(30), "刚刚");
    assert_eq!(Locale::Chinese.relative_time_short(3 * 60), "3 分钟前");
    assert_eq!(Locale::Chinese.relative_time_short(4 * 86_400), "4 天前");
}

#[test]
fn dates_in_each_language() {
    let date = DateTime {
        year: 2026,
        month: 11,
        day: 7,
        hour: 16,
        minute: 5,
    };
    let cases = [
        (Locale::English, "Nov 7, 2026, 4:05 PM"),
        (Locale::French, "7 nov. 2026, 16:05"),
        (Locale::German, "07.11.2026, 16:05"),
        (Locale::Spanish, "7 nov 2026, 16:05"),
        (Locale::Italian, "7 nov 2026, 16:05"),
        (Locale::Chinese, "2026年11月7日 16:05"),
    ];
    for (locale, expected) in cases {
        assert_eq!(locale.format_date_time(date), expected);
    }
    let midnight = DateTime { hour: 0, ..date };
    assert_eq!(
        Locale::English.format_date_time(midnight),
        "Nov 7, 2026, 12:05 AM"
    );
}

#[test]
fn plurals_and_tags() {
    assert_eq!(Locale::French.plural(1), Plural::One);
    assert_eq!(Locale::French.plural(2), Plural::Other);
    assert_eq!(Locale::German.plural(1), Plural::One);
    assert_eq!(Locale::German.plural(0), Plural::Other);
    for locale in Locale::ALL {
        assert_eq!(Locale::parse(locale.tag()), locale);
    }
    assert_eq!(Locale::parse(""), Locale::English);
}

#[test]
fn sizes_in_multiples_of_1024() {
    assert_eq!(Locale::English.bytes(0), "0 B");
    assert_eq!(Locale::English.bytes(1023), "1,023 B");
    assert_eq!(Locale::English.bytes(1024), "1 KB");
    assert_eq!(Locale::English.bytes(10 * 1024 - 1), "10 KB");
    assert_eq!(Locale::French.bytes(1_572_864), "1,5 Mo");
    assert_eq!(Locale::French.bytes(700 * 1024 * 1024), "700 Mo");
    assert_eq!(Locale::German.bytes(1 << 40), "1 TB");
    assert_eq!(Locale::English.bytes(u64::MAX), "16,777,216 TB");
}

#[test]
fn catalogs_flatten_nested_keys_and_fall_back() {
    let mut catalog = Catalog::new();
    catalog
        .add(
            Locale::French,
            r#"{"nav": {"home": "Accueil", "deep": {"key": "Profond"}}, "n": 3, "list": ["a"]}"#,
        )
        .unwrap();
    catalog
        .add(Locale::German, r#"{"nav": {"home": "Start"}}"#)
        .unwrap();
    assert_eq!(catalog.locales(), [Locale::French, Locale::German]);
    assert_eq!(catalog.get(Locale::German, "nav.home"), Some("Start"));
    assert_eq!(catalog.get(Locale::German, "nav.deep.key"), Some("Profond"));
    assert_eq!(catalog.get(Locale::German, "n"), None);
    assert_eq!(catalog.text(Locale::English, "list"), "list");
    catalog.set_fallback(Locale::German);
    assert_eq!(catalog.get(Locale::English, "nav.home"), Some("Start"));
    assert_eq!(catalog.get(Locale::English, "nav.deep.key"), None);
    // Une langue ajoutée de nouveau remplace ses textes ; un texte invalide ne change rien.
    catalog.add(Locale::German, "{}").unwrap();
    assert_eq!(catalog.get(Locale::German, "nav.home"), None);
    assert!(catalog.add(Locale::German, "[]").is_err());
    assert!(catalog.add(Locale::German, "{\"a\": ").is_err());
}

#[test]
fn the_local_time_is_a_valid_date() {
    let now = DateTime::local(std::time::SystemTime::now());
    assert!((1..=12).contains(&now.month) && (1..=31).contains(&now.day));
    assert!(now.hour < 24 && now.minute < 60 && now.year >= 2024);
}

#[test]
fn russian_tags_are_parsed() {
    for tag in [
        "ru",
        "RU",
        "ru-RU",
        "ru_RU",
        "ru_RU.UTF-8",
        "ru-UA",
        "ru@latin",
    ] {
        assert_eq!(Locale::parse(tag), Locale::Russian, "{tag}");
    }
    assert_eq!(Locale::Russian.tag(), "ru");
    assert_eq!(Locale::parse("rue"), Locale::English);
}

#[test]
fn russian_plurals_have_three_forms() {
    let cases = [
        (0, Plural::Many),
        (1, Plural::One),
        (2, Plural::Few),
        (4, Plural::Few),
        (5, Plural::Many),
        (11, Plural::Many),
        (12, Plural::Many),
        (14, Plural::Many),
        (21, Plural::One),
        (22, Plural::Few),
        (25, Plural::Many),
        (101, Plural::One),
        (111, Plural::Many),
        (112, Plural::Many),
        (-22, Plural::Few),
    ];
    for (n, expected) in cases {
        assert_eq!(Locale::Russian.plural(n), expected, "{n}");
    }
    // Les autres langues gardent deux formes.
    for locale in Locale::ALL {
        if locale != Locale::Russian {
            for n in [2, 4, 5, 11, 22, 101] {
                assert_eq!(locale.plural(n), Plural::Other, "{locale:?} {n}");
            }
        }
    }
}

#[test]
fn counts_pick_few_and_many_keys_of_the_same_language() {
    let mut catalog = Catalog::new();
    catalog
        .add(
            Locale::English,
            r#"{"one": "{n} track", "n": "{n} tracks", "n_many": "EN many"}"#,
        )
        .unwrap();
    catalog
        .add(
            Locale::Russian,
            r#"{"one": "{n} трек", "n": "{n} треков", "n_few": "{n} трека"}"#,
        )
        .unwrap();
    let text = |locale, n| {
        let key = translate::count_key(Some(&catalog), locale, n, "one", "n");
        catalog.text(locale, &key).replace("{n}", &locale.number(n))
    };
    let ru = Locale::Russian;
    assert_eq!(text(ru, 1), "1 трек");
    assert_eq!(text(ru, 21), "21 трек");
    assert_eq!(text(ru, 3), "3 трека");
    assert_eq!(text(ru, 22), "22 трека");
    // Sans `n_many` en russe : `n`, jamais le `n_many` de la langue de repli.
    assert_eq!(text(ru, 5), "5 треков");
    assert_eq!(text(ru, 12), "12 треков");
    assert_eq!(text(ru, 10_000), "10\u{a0}000 треков");
    assert_eq!(text(Locale::English, 5), "5 tracks");
    assert_eq!(text(Locale::English, 1), "1 track");
    // Langue sans table : `n` de la langue de repli.
    assert_eq!(text(Locale::German, 3), "3 tracks");
    assert_eq!(
        translate::count_key(None, ru, 3, "one", "n"),
        "n",
        "sans catalogue"
    );
}

#[test]
fn russian_numbers_sizes_and_times() {
    let ru = Locale::Russian;
    assert_eq!(ru.number(9440), "9\u{a0}440");
    assert_eq!(ru.number(1_234_567), "1\u{a0}234\u{a0}567");
    assert_eq!(ru.number(-12_000), "-12\u{a0}000");
    assert_eq!(ru.number(602), "602");
    assert_eq!(ru.decimal(44.1, 1), "44,1");
    assert_eq!(ru.decimal(1234.5, 2), "1\u{a0}234,5");
    assert_eq!(ru.bytes(512), "512 Б");
    assert_eq!(ru.bytes(1_572_864), "1,5 МБ");
    assert_eq!(ru.bytes(700 * 1024 * 1024), "700 МБ");
    assert_eq!(ru.duration(3. * 3600. + 5. * 60.), "3 ч 05 мин");
    assert_eq!(ru.duration(42. * 60.), "42 мин");
    assert_eq!(ru.duration(25. * 86_400. + 6. * 3600.), "25 дн. 6 ч");
    assert_eq!(ru.relative_time(20), "сейчас");
    assert_eq!(ru.relative_time(60), "1 минуту назад");
    assert_eq!(ru.relative_time(3 * 60), "3 минуты назад");
    assert_eq!(ru.relative_time(8 * 60), "8 минут назад");
    assert_eq!(ru.relative_time(21 * 60), "21 минуту назад");
    assert_eq!(ru.relative_time(3600), "1 час назад");
    assert_eq!(ru.relative_time(2 * 3600), "2 часа назад");
    assert_eq!(ru.relative_time(11 * 3600), "11 часов назад");
    assert_eq!(ru.relative_time(86_400), "вчера");
    assert_eq!(ru.relative_time(5 * 86_400), "5 дней назад");
    assert_eq!(ru.relative_time(90 * 86_400), "3 месяца назад");
    assert_eq!(ru.relative_time(400 * 86_400), "1 год назад");
    assert_eq!(ru.relative_time(5 * 365 * 86_400), "5 лет назад");
    assert_eq!(ru.relative_time_short(30), "только что");
    assert_eq!(ru.relative_time_short(3 * 60), "3 мин. назад");
    assert_eq!(ru.relative_time_short(2 * 3600), "2 ч назад");
    assert_eq!(ru.relative_time_short(4 * 86_400), "4 дн. назад");
}

#[test]
fn russian_months_with_and_without_a_day() {
    let ru = Locale::Russian;
    let date = DateTime {
        year: 2026,
        month: 12,
        day: 5,
        hour: 4,
        minute: 20,
    };
    assert_eq!(ru.format_date_time(date), "5 дек. 2026 г., 04:20");
    assert_eq!(ru.format_date(date), "5 декабря 2026 г.");
    assert_eq!(ru.format_month_year(date), "декабрь 2026 г.");
    // Mai : génitif « мая » après le jour, nominatif « май » seul.
    let may = DateTime { month: 5, ..date };
    assert_eq!(ru.format_date_time(may), "5 мая 2026 г., 04:20");
    assert_eq!(ru.format_date(may), "5 мая 2026 г.");
    assert_eq!(ru.format_month_year(may), "май 2026 г.");
    let march = DateTime { month: 3, ..date };
    assert_eq!(ru.format_date_time(march), "5 мар. 2026 г., 04:20");
    assert_eq!(ru.format_month_year(march), "март 2026 г.");
}

#[test]
fn long_dates_and_months_in_each_language() {
    let date = DateTime {
        year: 2026,
        month: 11,
        day: 7,
        hour: 16,
        minute: 5,
    };
    let cases = [
        (Locale::English, "November 7, 2026", "November 2026"),
        (Locale::French, "7 novembre 2026", "novembre 2026"),
        (Locale::German, "7. November 2026", "November 2026"),
        (
            Locale::Spanish,
            "7 de noviembre de 2026",
            "noviembre de 2026",
        ),
        (Locale::Italian, "7 novembre 2026", "novembre 2026"),
        (Locale::Chinese, "2026年11月7日", "2026年11月"),
        (Locale::Russian, "7 ноября 2026 г.", "ноябрь 2026 г."),
    ];
    for (locale, long, month_year) in cases {
        assert_eq!(locale.format_date(date), long, "{locale:?}");
        assert_eq!(locale.format_month_year(date), month_year, "{locale:?}");
    }
}
