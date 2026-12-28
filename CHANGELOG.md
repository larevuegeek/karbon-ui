# Changements

## 0.3.58

- **Petits écrans : une fenêtre s'ouvre dans la zone de travail.** Plus grande que l'écran sans la
  barre des tâches, elle s'ouvrait avec le bas caché, et une taille minimale plus grande que cette
  zone empêchait de l'agrandir (xfwm4) et de la réduire. La taille d'ouverture est maintenant
  réduite à la place disponible, et le minimum annoncé au système ne la dépasse plus. Une taille
  enregistrée sur un plus grand écran est ramenée de la même façon.
  - X11 : zone lue dans `_NET_WORKAREA` (l'écran entier sans elle) et suivie quand elle change ;
    `WindowChange::Size` y est borné aussi. Avec plusieurs écrans, elle les couvre tous.
  - Wayland : place donnée par `xdg_toplevel.configure_bounds`, si le compositeur l'envoie.
  - Windows : zone de travail de l'écran où s'ouvre la fenêtre ; une fenêtre étendue sur deux
    écrans garde sa taille.
  - Inchangés : macOS, les fenêtres non redimensionnables, transparentes, sans activation ou hors
    de la barre des tâches.

## 0.3.57

- **Windows : un texte décoré ne ferme plus la fenêtre.** Un texte à soulignement propre (couleur,
  décalage ou épaisseur) ou surligné, coupé par une ellipse et mêlant deux sens d'écriture, compte
  plus de morceaux de ligne que de caractères : `HitTestTextRange` rendait `0x8007007A` et
  l'application se fermait. Le tampon grandit maintenant à la demande, aussi pour les rectangles
  des paragraphes enrichis ; si DirectWrite échoue quand même, le texte est dessiné sans son trait
  (karbon-ui #3).

## 0.3.56

- **Glisser-déposer : le défilement au bord continue sous un pointeur immobile.** Pendant un
  glisser d'élément (`draggable`, `dropzone`), une zone défilante n'avançait près de son bord
  qu'aux mouvements de la souris. Elle avance maintenant tant que le pointeur reste dans la bande
  de 22 unités, à une vitesse fixée en unités par seconde (240 à l'entrée de la bande, 1200 contre
  le bord), la même quelle que soit la fréquence de l'écran ; elle s'arrête hors de la bande, au
  relâchement, à l'annulation et en butée, sans plus demander d'image. La cible et le trait
  d'insertion suivent le contenu qui défile (RustMusic #126).
  Une zone intérieure en butée laisse défiler celle qui la contient.
- **Glisser-déposer : une reconstruction de la vue n'annule plus le glisser** quand sa source est
  toujours là. Une application qui se met à jour souvent (position de lecture, progression)
  coupait le geste à chaque fois (RustMusic #126).
- **Premier plan sous Wayland.** Aucun protocole ne laisse une application garder sa fenêtre
  au-dessus des autres, et `WindowChange::Topmost` y reste sans effet. `window::topmost_support()`
  dit maintenant ce que la session permet (`Direct`, `WindowMenu` ou `None`), et
  `WindowAction::WindowMenu` ouvre au clic le menu de fenêtre du compositeur, où GNOME et KDE
  proposent de la garder au premier plan (RustMusic #127). Un `match` exhaustif sur
  `WindowAction` doit traiter cette nouvelle valeur.
- **Wayland : taille demandée à une fenêtre agrandie.** `WindowChange::Size` envoyé juste après
  `Maximized(false)` ou `Fullscreen(false)` était perdu, le compositeur ne répondant qu'ensuite :
  la fenêtre reprenait son ancienne taille, ou gardait celle de l'écran si elle avait été ouverte
  agrandie. La taille est maintenant gardée et prise dès que la fenêtre redevient flottante ; une
  réponse tardive ne redimensionne plus une fenêtre de taille fixe ; une fenêtre collée à un bord
  est décollée par `Size` ; sans taille demandée ni proposée, la dernière taille flottante revient
  (RustMusic #128).

## 0.3.55

- **macOS : fenêtre rouverte sur l'écran où elle a été fermée.** Les positions (`WindowOptions::x`,
  `WindowState`, `WindowChange::Position`, place de l'icône de la barre des menus) se mesurent
  depuis l'écran principal, celui de la barre des menus (`NSScreen::screens()[0]`), et non plus
  depuis `NSScreen::mainScreen`, qui désigne l'écran de la fenêtre qui a le clavier : une position
  relevée à la fermeture et rendue au lancement ne visait pas le même écran (RustMusic #125).
  Une position enregistrée par une version précédente sur un autre écran que le principal y est
  relue une fois depuis l'écran principal.

## 0.3.54

- **Russe dans `karbon_ui::intl`** : `Locale::Russian`, reconnu dans `ru`, `ru-RU`,
  `ru_RU.UTF-8`… et donc par la détection de la langue du système. Chiffres groupés par
  une espace insécable (`9 440`), virgule décimale, tailles en `Б`, `КБ`, `МБ`, durées
  (`3 ч 05 мин`, `25 дн. 6 ч`), temps écoulé (`8 минут назад`, `2 часа назад`, `вчера`,
  `3 мин. назад`) et dates de CLDR (`5 дек. 2026 г., 04:20`).
- **Trois formes de pluriel** : `Plural::Few` et `Plural::Many` s'ajoutent à `One` et
  `Other`, selon les règles de CLDR pour les entiers (russe : `1 трек`, `21 трек`,
  `3 трека`, `5 треков`, `11 треков`). `t_count(n, one, other)` lit la clé `other` suivie
  de `_few` ou de `_many` quand la langue courante l'a (`"tracks_n_few": "{n} трека"`),
  sinon `other`, jamais le `_few` d'une autre langue. Les six autres langues rendent
  exactement les mêmes formes qu'avant.
- **Mois avec ou sans jour** : `Locale::format_date` (date longue : `November 7, 2026`,
  `7 novembre 2026`, `5 декабря 2026 г.`) et `Locale::format_month_year` (`novembre
  2026`, `декабрь 2026 г.`), avec `Locale::date`, `Locale::month_year` et les fonctions
  libres `intl::date` et `intl::month_year`. En russe, le mois est au génitif après un
  jour (`5 мая`) et au nominatif seul (`май 2026 г.`) ; les sept langues sont couvertes.
- **À savoir pour la 0.3.53** : elle contenait déjà une partie de ce travail, sans le
  mentionner (`Locale::Russian` et ses données, `Plural::Few` et `Plural::Many`,
  `format_date`, `format_month_year`, `date`, `month_year`), mais `t_count` n'y lisait
  pas encore les clés `_few` et `_many` (le russe prenait toujours `other` hors de 1, 21…).
  La 0.3.54 complète : recherche `_few` / `_many`, tests, documentation.
- **Changement incompatible** : `Plural` est désormais `#[non_exhaustive]` et compte
  quatre variantes ; un `match` exhaustif sur `Plural` demande une branche `_`. Les
  comparaisons `plural(n) == Plural::One` ne changent pas.

## 0.3.53

- **Dépendances à jour** : `windows`, `windows-core` et `windows-numerics` 0.101,
  `windows-sys` 0.101, `minisign-verify` 0.3 (karbon-updater). Rien ne change dans l'API
  de karbon-ui ni dans les rendus. Une application qui dépend elle-même de `windows`
  0.62 compile les deux versions côte à côte jusqu'à ce qu'elle passe en 0.101.
- **Objets COM `Send + Sync`**, comme l'exige `#[implement]` depuis windows 0.101 : le
  cache des fournisseurs d'accessibilité garde ses références faibles dans un type
  partageable entre threads, et la cible de dépôt de fichiers tient ses chemins sous un
  verrou au lieu d'un `RefCell`.
- **Signatures des mises à jour** : les signatures Ed25519 de minisign sont vérifiées
  exactement comme avant ; `minisign-verify` 0.3 accepte en plus les signatures
  post-quantiques SLH-DSA. `ureq` reste en 3.5 : la 3.6 remplace `ring` par `aws-lc-rs`.

## 0.3.52

- **Curseur d'attente de GNOME après un clic sur l'icône de barre système (Linux)** :
  l'icône refuse `ProvideXdgActivationToken` (`UnknownMethod`). L'extension AppIndicator
  arrête aussitôt son curseur d'attente, qui restait une quinzaine de secondes après
  chaque choix du menu, et ne demande plus le jeton (RustMusic #113).

## 0.3.51

- **Menu de l'icône de barre système sous Linux** : les entrées ne sont plus grisées sous
  GNOME (extension AppIndicator) ni ailleurs ; chaque ligne garde un numéro fixe et ses
  propriétés sont toujours données en entier (RustMusic #113). Logique du menu testée sur
  tous les systèmes.
- **`onfiledrop` dans les gabarits** : `onfiledrop={|drop: &FileDropEvent| …}` sur tout
  élément, comme `on_file_drop` en code (Windows seulement, RustMusic #116).
- **karbon-updater** : après une mise à jour .deb, .rpm ou AppImage, la relance, la
  réinstallation et le lancement au démarrage visent le nouveau programme (chemin
  « (deleted) » de Linux corrigé, l'AppImage elle-même plutôt que son dossier temporaire).
  Nouvelle erreur `Error::Restart` : la mise à jour est installée mais l'application doit
  être rouverte à la main ; une relance impossible est écrite sur la sortie d'erreur
  (RustMusic #114).

## 0.3.50

- **`Application::view_rejected`** : une vue refusée (plus de 50 000 éléments, deux
  éléments de même identifiant, valeur invalide) ne ferme plus forcément l'application.
  `Ok(true)` reconstruit aussitôt la vue après un changement d'état (revenir à la page
  précédente, raccourcir une liste), `Ok(false)` attend la prochaine reconstruction. Sans
  implémentation, l'erreur remonte comme avant ; la toute première vue aussi.
- **La vue précédente reste entière** après un refus : sous-arbres paresseux, index et
  focus lui sont rendus, elle répond toujours au clavier et à la souris.

## 0.3.49

- **`WindowState::visible`** : l'application sait si sa fenêtre est montrée (Windows,
  macOS, X11, Wayland), même masquée par un autre programme sous Windows. Un raccourci
  « afficher / masquer » se décide avec `visible`, `focused` et `minimized` (RustMusic #109).
- **`WindowOptions::visible`** (`true` par défaut) : `false` ouvre la fenêtre cachée, sans
  l'afficher un instant, jusqu'à `WindowChange::Visible(true)` ou `Focus` (démarrage dans
  la barre système).
- **Linux : `WindowState::focused` suit le clavier** ; il valait toujours `true`. Une
  fenêtre surgissante peut s'y fier comme sous Windows et macOS.
- **Raccourcis globaux et premier plan** : sous Windows, le droit accordé au thread des
  raccourcis est étendu au processus, sinon `Focus` laissait parfois la fenêtre derrière
  les autres ; sous Wayland, le jeton d'activation du portail est gardé pour `Focus`.

## 0.3.48

- **Linux/Wayland : masquer une fenêtre détruit son rôle** (`xdg_toplevel`,
  `xdg_surface`, décoration) après avoir détaché le tampon ; afficher le recrée sur la
  même surface avec titre, `app_id`, tailles limites, décoration et état agrandi. GNOME
  gardait sinon une entrée « Unknown » dans le dock pour une fenêtre réduite dans la
  zone de notification (RustMusic #101). Rien ne se dessine sans rôle.
- **Instance unique** (`instance::SingleInstance`), sans crate tiers : le second
  lancement transmet ses arguments à la première instance puis s'arrête. Mutex nommé et
  tube local sous Windows, socket Unix dans `XDG_RUNTIME_DIR` sous Linux et macOS (socket
  orpheline remplacée). Exemple `single_instance`.
- **`xdg_activation_v1`** : `WindowChange::Focus` active la fenêtre avec le jeton
  (`XDG_ACTIVATION_TOKEN`, `DESKTOP_STARTUP_ID`) transmis par une seconde instance.
- **`window::tray_available()`** : `Some(false)` sous Linux sans gardien
  `StatusNotifierWatcher`, pour quitter au lieu de masquer quand l'icône ne peut pas
  s'afficher.
- `windows-sys` : fonctions `Win32_Storage_FileSystem`, `Win32_System_IO`,
  `Win32_System_Pipes` en plus (même crate).

## 0.3.47

- **Linux/Wayland : présentation Vulkan en « fifo »** au lieu de « mailbox ». Ce chemin
  moins éprouvé de Mesa est soupçonné d'un plantage du pilote Intel quand une autre
  fenêtre passe devant (RustMusic #98). Le rythme ne change pas : sous Wayland, une
  image n'est envoyée qu'après le rappel de trame de la précédente.
- **Chaîne d'échange refaite sans risque** : l'ancienne n'est plus détruite aussitôt
  mais mise à l'écart avec ses sémaphores de fin de rendu, puis détruite quelques images
  plus tard (sans `VK_EXT_swapchain_maintenance1`, Vulkan ne dit pas quand ses
  présentations sont passées). La nouvelle chaîne a des sémaphores neufs.

## 0.3.46

- **Tab dans une liste de suggestions** (`combobox`) : la touche passe d'abord par le
  `onkeydown` du champ. Si l'`update` de l'application renvoie `true`, Tab est au champ :
  la liste reste et le focus ne bouge pas (édition en tableur : valider, passer à la
  ligne suivante). Sinon, rien ne change : la liste se ferme et le focus avance.

## 0.3.45

- **Images chargées en fond plus rapides sous Windows** : le décodeur de fond
  (`Resources::image_decoder`, donc `ImageLoader`) passe de GDI+ à WIC. GDI+ ne
  décodait qu'une image à la fois quel que soit le nombre de threads ; WIC les décode en
  parallèle. Pochettes de 500 px réduites à 448 : 0,6 ms au lieu de 4,7 par image sur
  4 threads, de quoi suivre un défilement rapide. Pixels en BGRA prémultiplié comme
  avant, réduction bicubique ; le décodage sur le thread de l'interface reste en GDI+.
- **`ImageLoader` suit le défilement** : à chaque tour, la plus ancienne demande puis
  celles du dernier tour de vue passent d'abord (rien n'attend indéfiniment), et celles dont la vue ne montre plus la source (carte sortie de
  la plage bâtie) sont oubliées. Avant, un défilement rapide empilait des centaines de
  demandes servies dans l'ordre : les pochettes visibles attendaient celles déjà
  dépassées. Une file de tâches pleine (`TaskError::QueueFull`) remet la demande en
  attente au lieu de la tenir pour une image cassée.
- **Une image encore affichée n'est plus redécodée** : sortie du cache par d'autres,
  elle y revient telle quelle (même `Arc`, donc même identité pour `memo={…}`) tant
  qu'une source la montre. Une zone reconstruite pendant un défilement (barre latérale)
  ne repasse plus par l'image d'attente.

## 0.3.44

- **Boutons de côté de la souris** : `KeyCode::BrowserBack` et `KeyCode::BrowserForward`
  arrivent à `Application::key` pour les boutons 4 et 5 de la souris (Windows, macOS,
  X11 et Wayland) et pour les touches Précédent et Suivant d'un clavier (Windows, Linux).
  Un champ de saisie qui a le clavier ne les retient pas : elles ne tapent rien.

## 0.3.43

- **Grille fenêtrée `<k-virtual-grid>`** (`Element::virtual_items`) : une grille de
  cartes de hauteurs libres dont l'application ne construit que la plage demandée.
  La grille calcule ses colonnes (`repeat(auto-fill, …)` compris), place chaque carte
  à la colonne de son élément, réserve la place des rangées non construites (la barre
  de défilement couvre toute la liste) et envoie à `onrange` la plage qui entoure la
  vue, en rangées entières. Plus de fenêtre glissante à écrire côté application.

## 0.3.42

- **`Application::interface_zoom` dans les aperçus** : l'export hors écran (`--export`,
  bancs d'essai) applique le zoom choisi par l'application, comme la fenêtre Windows et
  le harnais headless : la vue reçoit moins de place et une échelle plus grande.

## 0.3.41

- **Raccourcis globaux** : nouveau module `karbon_ui::hotkeys`. `GlobalHotkeys`
  enregistre des combinaisons qui arrivent à l'application même quand une autre a le
  clavier (un jeu, un navigateur) : `RegisterHotKey` sous Windows, raccourcis Carbon sous
  macOS (sans permission d'accessibilité), saisie de touches sur la fenêtre racine sous
  X11, portail `GlobalShortcuts` sous Wayland (le bureau confirme et peut changer les
  combinaisons ; `configure()` ouvre ses réglages). `Hotkey` lit et écrit la forme texte
  (`Ctrl+Alt+P`), se construit depuis un `KeyPress` et dit si la combinaison laisse les
  touches de frappe libres (`is_safe`). Chaque raccourci revient `Active`, `Taken` (pris
  par une autre application) ou `Unavailable`. Voir [docs/hotkeys.md](docs/hotkeys.md).
- **`Application::key` sous macOS et Linux** : les touches arrivent désormais sur les
  trois systèmes (X11 et Wayland compris, répétitions comprises), nommées d'après la
  disposition active. Sous macOS, rien n'arrive pendant une composition de méthode de
  saisie.
- **`autofocus={cond}` dans les gabarits** : sur un champ texte, de recherche ou de mot
  de passe, le champ prend le focus quand il apparaît. Changer son `id` le fait
  apparaître de nouveau, ce qui sert à le refocaliser depuis un raccourci.

## 0.3.40

- **macOS antérieurs à macOS 26** : une application démarre de nouveau sur Sequoia,
  Sonoma et les versions plus anciennes. Le rôle d'accessibilité des titres est donné
  par sa valeur (`AXHeading`) au lieu du symbole `NSAccessibilityHeadingRole`, absent
  d'AppKit avant macOS 26 : le lier faisait refuser le lancement par le système.

## 0.3.39

- **Dépôt à gauche ou à droite** : dans un gabarit, `dropaxis="x"` à côté de `dropzone`
  et `ondrop` partage la cible en moitiés gauche et droite (`DropPosition::Before` à
  gauche, `After` à droite), et le trait de dépôt devient vertical. La valeur peut être
  calculée : `dropaxis={if seul {"y"} else {"x"}}`. Sans l'attribut, rien ne change
  (moitiés haute et basse). `dropaxis` sans `dropzone` ni `ondrop` est refusé à la
  compilation.

## 0.3.38

- **Sous-liste dans un menu** : une entrée de menu (`role="menuitem"`) qui porte
  `aria-expanded={ouvert}` déplie sa sous-liste sans fermer le menu, au clic comme au
  clavier. Les autres entrées, celles de la sous-liste comprises, ferment le menu comme
  avant. Jusqu'ici, le menu se fermait aussitôt la sous-liste dépliée.

## 0.3.37

**À savoir avant de mettre à jour** : l'éditeur et le partage d'image ne sont plus compilés
par défaut. Un programme qui se sert de `ui::editor`, `ui::dock`, de la palette de
commandes ou de `ui::shared_surface` doit activer l'option correspondante (ligne
ci-dessous), sinon il ne compile plus. RustMusic n'utilise aucun de ces blocs.

- **Options de compilation, aucune par défaut** : les programmes légers (RustMusic) ne
  compilent plus l'éditeur ni le partage d'image.
  - `editor` : `ui::editor` (arbre, champs, grille de propriétés, barre de menus,
    sélecteur de couleur, frise, courbes, graphe de nœuds, barre d'outils), `ui::dock`
    (panneaux ancrés) et la palette de commandes de `ui::commands` (`CommandPalette`,
    `PaletteState`, `PaletteItem`, `PaletteMsg`, `PaletteReply`). Les raccourcis et le
    registre (`Keymap`, `Shortcut`, `fuzzy_score`, `rank`) restent hors option.
  - `shared-surface` : `ui::shared_surface` (`SharedSurface`, `SurfacePlacement`,
    `AdapterLuid`) et sa couche Windows (Direct3D 11, DirectComposition).
  - Avec les options, rien ne change : mêmes comportements, mêmes rendus.
  - Pour garder l'ancien comportement :

    ```toml
    karbon-ui = { version = "0.3.37", features = ["editor", "shared-surface"] }
    ```

  - L'exemple `editor_components` demande l'option `editor`
    (`cargo run --example editor_components --features editor`).
- Option `editor` : texte du fil survolé dans le graphe de nœuds (`WireHint`),
  `Menu::title` et `Menu::closed` (menu sans ses entrées).
- `HeadlessApp::set_scale` : change l'échelle simulée de l'écran et reconstruit la vue
  (hors option).
