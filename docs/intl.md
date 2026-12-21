# Traductions, nombres, tailles, durées et dates selon la langue (`karbon_ui::intl`)

L'équivalent de l'API `Intl` du navigateur et d'un `$t` d'i18next pour les sept langues
intégrées (anglais, français, allemand, espagnol, italien, chinois simplifié, russe) : traductions de
l'application, séparateurs des nombres, tailles de fichier, durées, temps écoulé, dates
à l'heure locale et pluriel. Sans crate tierce : l'heure locale vient du système
(`SystemTimeToTzSpecificLocalTime` sous Windows, `localtime_r` sous macOS et Linux, UTC
ailleurs), les fichiers JSON sont lus par le lecteur interne de karbon-ui.

## Utilisation

L'application fixe la langue une fois, au lancement puis à chaque changement de
réglage ; les fonctions libres l'utilisent.

```rust
use karbon_ui::intl::{self, Locale};

intl::set_locale(Locale::parse("fr-FR")); // « fr », « de_DE.UTF-8 », « ru_RU »… ; inconnue : anglais

intl::number(9440);                 // "9 440"   (en : "9,440", de : "9.440", es : "9440", ru : "9 440")
intl::decimal(44.1, 1);             // "44,1"    (en : "44.1") ; zéros finaux retirés
intl::bytes(1_572_864);             // "1,5 Mo"  (en : "1.5 MB") ; "700 Mo", "512 o"
intl::clock(482.);                  // "8:02"    (au-delà d'une heure : "1:02:03")
intl::clock_padded(482.);           // "08:02"
intl::duration(3. * 3600. + 300.);  // "3 h 05 min" (en : "3 h 05 min", de : "3 Std. 05 Min.")
intl::relative_time(8 * 60);        // "il y a 8 minutes" ; "hier" ; "maintenant"
intl::relative_time_short(3 * 60);  // "il y a 3 min" ; "à l’instant"
intl::date_time(SystemTime::now()); // "7 nov. 2026, 04:20" (en : "Nov 7, 2026, 4:20 AM")
intl::date(SystemTime::now());      // "7 novembre 2026"    (ru : "7 ноября 2026 г.")
intl::month_year(SystemTime::now()); // "novembre 2026"      (ru : "ноябрь 2026 г.")
intl::plural(n);                    // Plural::One / Plural::Other (russe : One / Few / Many)
```

Chaque fonction existe aussi en méthode de `Locale` pour une langue explicite
(`Locale::German.number(9440)`), sans toucher à la langue courante : c'est la forme à
employer dans les tests.

`relative_time` prend des secondes écoulées (le signe est ignoré) ;
`intl::seconds_since(instant)` les calcule depuis un `SystemTime`. `DateTime::local` et
`DateTime::utc` donnent la date du calendrier, `Locale::format_date_time`,
`Locale::format_date` et `Locale::format_month_year` la mettent en forme.

Le mois prend la forme de la langue selon qu'il suit un jour ou non : en russe le
génitif après le jour (« 5 мая 2026 г. », « 5 мая 2026 г., 04:20 ») et le nominatif seul
(« май 2026 г. ») ; les autres langues n'ont qu'une forme.

`bytes` compte en multiples de 1 024, comme les gestionnaires de fichiers : une décimale
sous 10, des entiers au-dessus (« 9,5 Ko », « 12 Mo », « 1 To »). Unités : `o`, `Ko`,
`Mo`, `Go`, `To` en français, `Б`, `КБ`, `МБ`, `ГБ`, `ТБ` en russe, `B`, `KB`, `MB`, `GB`,
`TB` ailleurs.

## Traductions

Les textes de l'application vivent dans un fichier JSON par langue, au format
d'i18next ou de svelte-i18n : des objets imbriqués dont les clés se joignent par des
points.

```json
{ "nav": { "home": "Accueil" }, "home": { "track_one": "{n} titre", "tracks_n": "{n} titres" } }
```

```rust
use karbon_ui::intl::{self, Catalog, Locale};

let mut catalog = Catalog::new();
catalog.add(Locale::French, include_str!("locales/fr.json"))?; // la première : langue de repli
catalog.add(Locale::English, include_str!("locales/en.json"))?;
intl::set_catalog(catalog);
intl::set_locale(Locale::French);

intl::t("nav.home");                                    // "Accueil"
intl::t_with("album.by", &[("a", "Björk")]);            // "{a}" remplacé
intl::t_count(9440, "home.track_one", "home.tracks_n"); // "9 440 titres"
```

- Une clé absente dans la langue courante est cherchée dans la langue de repli (la
  première ajoutée, ou celle de `Catalog::set_fallback`), puis rendue telle quelle :
  `t("cle.inconnue")` donne `"cle.inconnue"`, comme `$t`. Sans catalogue installé, `t`
  rend la clé.
- `t_with` remplace chaque `{nom}` par sa valeur ; `t_count` choisit la forme selon
  `plural` (en français, 0 est au singulier, comme dans CLDR) et remplace `{n}` par le
  nombre mis en forme.
- Russe : trois formes pour les nombres entiers, selon CLDR. `Plural::One` pour 1, 21,
  101… (sauf 11), `Plural::Few` pour 2 à 4, 22 à 24… (sauf 12 à 14), `Plural::Many` pour
  le reste (0, 5 à 20, 25…). `t_count(n, one, other)` lit alors la clé `other` suivie de
  `_few` ou de `_many` :

  ```json
  { "track_one": "{n} трек", "tracks_n": "{n} треков", "tracks_n_few": "{n} трека" }
  ```

  `t_count(21, …)` donne « 21 трек », `t_count(3, …)` « 3 трека », `t_count(11, …)`
  « 11 треков ». La clé `_few` ou `_many` n'est prise que dans la langue courante ;
  absente, c'est `other` qui sert (dans la langue courante, puis dans la langue de repli
  comme toute clé), jamais le `_few` d'une autre langue. Les autres langues n'ont pas
  besoin de ces clés.
- Seules les chaînes sont retenues : nombres, booléens, `null` et tableaux sont ignorés.
  Un texte qui n'est pas un objet JSON rend `Error::InvalidInput` et ne change rien.
- Le catalogue est celui du processus, comme la langue ; `Catalog::get` et
  `Catalog::text` servent une langue explicite (tests).
- Les gabarits appellent `t` comme le reste du code : `{t("nav.home")}`, avec
  `use karbon_ui::intl::t;` dans le fichier Rust qui inclut le gabarit.

## Limites

- Sept langues ; une autre donne l'anglais. Le chinois (`zh`) est le chinois simplifié
  (`2026年11月7日 16:05`, `3 分钟前`, `3 小时 05 分钟`). Le russe (`ru`) groupe les chiffres
  par une espace insécable (`9 440`, U+00A0) et suit CLDR jusqu'au « г. » des dates
  (`5 дек. 2026 г., 04:20`, `8 минут назад`, `3 ч 05 мин`). Les formats suivent les
  styles « medium » (date) et « short » (heure) de CLDR, « long » pour `format_date`, en
  anglais ceux des États-Unis (AM/PM).
- Le temps relatif est toujours au passé (« il y a … ») et arrondi comme
  `Intl.RelativeTimeFormat` : minutes sous l'heure, heures sous le jour, jours sous
  30 jours, mois sous l'année, puis années.
- Formes de pluriel des nombres entiers seulement : `one` et `other`, plus `few` et
  `many` en russe ; pas de devises ni de pourcentages : `decimal` et les traductions de l'application les
  composent.
