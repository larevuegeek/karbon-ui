# Changements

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
