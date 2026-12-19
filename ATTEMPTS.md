# ATTEMPTS — journal anti-boucle

Mémoire partagée des approches qui ont échoué. À lire avant tout debug. Après chaque échec : ajouter une entrée avec le format ci-dessous. Ne jamais retenter une approche listée ici sans expliquer pourquoi elle marcherait cette fois.

Format d'entrée :

    ## AAAA-MM-DD — Titre court du problème
    - Méthode tentée :
    - Erreur / résultat :
    - Raison de l'échec :
    - Piste suivante (différente) :

## Entrées

## 2026-12-12 — Import legacy rejeté (Hotkey null)
- Méthode tentée : struct LegacyShortcut avec champs String stricts, import du vrai Palisades_config_20260923.json (test cargo).
- Erreur / résultat : invalid type: null, expected a string at line 200 column 24 (champ Hotkey null dans les shortcuts).
- Raison de l'échec : le .NET écrit des null là où le Rust attendait String.
- Piste suivante : champs shortcut legacy en Option<String> + unwrap_or_default au mapping. Import vérifié ensuite par test unitaire.

## 2026-12-12 — Montée en dépendances egui 0.38 / rodio 0.23
- Méthode tentée : API egui pré-0.32 (ImageButton, update() eframe, close_menu sur Ui) et rodio Sink/OutputStream.
- Erreur / résultat : 44 erreurs de compilation (trait App sans ui(), ImageButton retiré, rodio::Sink/OutputStream absents, features windows manquantes).
- Raison de l'échec : APIs majeures changées entre versions (eframe App::ui/logic, rodio Player + DeviceSinkBuilder + DecoderBuilder::with_seekable(false) pour les streams).
- Piste suivante : se fier aux sources du registry cargo pour chaque API majeure avant d'écrire le code qui l'utilise.

## 2026-12-12 — Fenêtre overlay restée au-dessus des apps
- Méthode tentée : send_to_bottom une seule fois au premier frame.
- Erreur / résultat : capture écran, dashboard toujours au-dessus de TExplorer maximisé.
- Raison de l'échec : FindWindow par titre probablement avant que winit applique le titre au premier frame.
- Piste suivante : send_to_bottom périodique (2 s) seulement en passthrough/dashboard fermé + raise_to_top au toggle tray/F9.

## 2026-12-12 — Football ESPN : events introuvables à la racine
- Méthode tentée : parser root["events"] du scoreboard CDN (forme site.api supposée).
- Erreur / résultat : réponse réelle sans clé events à la racine (clés news/content/...), 0 match.
- Raison de l'échec : la forme CDN officielle est content.sbData.events (commentaire dans ParseScoreboard du .NET d'origine).
- Piste suivante : parser content.sbData.events avec fallback racine, vérifié par appel réel à l'endpoint.

## 2026-12-12 — Ancrage SetParent Progman : fenêtre enfant occluded, plus aucun rendu
- Méthode tentée : porter DesktopService.EmbedInDesktop du .NET (SetParent vers Progman faute de WorkerW avec DefView sur Win11), + RequestPaintWhileHidden + nudge de resize.
- Erreur / résultat : log d'ancrage OK (parent=Progman, rect 2576x1408 correct) mais bureau nu sur captures — eframe/winit considère la fenêtre enfant occluded et n'appelle plus ui().
- Raison de l'échec : incompatibilité winit enfant/occlusion, pas géométrique.
- Piste suivante : fenêtre top-level WS_EX_TOOLWINDOW maintenue en bas de z-order quand une autre app a le focus (foreground_is_ours), dashboard/island en viewports séparés. Comportement bureau-only équivalent sans casser le rendu.

## 2026-12-12 — Restauration Win+D dans update_impl : jamais exécutée fenêtre minimisée
- Méthode tentée : check IsIconic + restore toutes les 500 ms dans update_impl (appelé depuis ui()).
- Erreur / résultat : après Win+D, bureau nu sur capture — ni containers ni island.
- Raison de l'échec : fenêtre minimisée = eframe en mode hidden, ui() n'est plus appelé, seul logic() tourne (sur request_repaint).
- Piste suivante : même check dans App::logic() avec request_repaint_after(500ms) auto-entretenu, restauration overlay + island + barre Now Playing.

## 2026-12-12 — Win+D : restauration seule insuffisante, surface GL morte après restore
- Méthode tentée : check IsIconic dans logic() + SW_RESTORE + replacer au-dessus de Progman + nudge resize ±1px dans le même tick, puis Maximized(true), puis retrait du style WS_MINIMIZE.
- Erreur / résultat : fenêtre restaurée (vis=true, cloak=0, rect plein écran, ui() rappelé avec la bonne taille) mais bureau nu sur captures — présentation transparente.
- Raison de l'échec : la surface glutin/glow détruite par la minimisation n'est pas recréée par un resize fusionné dans le même tick ; WS_MINIMIZE retiré n'empêche pas Explorer de minimiser.
- Piste suivante (validée par capture) : toggle Visible(false)->Visible(true) en ticks séparés + resize échelonné + Maximized, dans logic().

## 2026-12-17 — Win+D + transparence de l'overlay : série d'essais (état non résolu, WIP non commité)

Contexte : l'utilisateur signale que Win+D ne doit pas fermer l'overlay et que le fond d'écran doit rester visible à travers (transparence). Après plusieurs builds, l'overlay apparaît **opaque noir** dès que le bureau est visible, même sans Win+D, et reste noir/invisible selon les variantes. Instrumentation ajoutée dans `dwm.rs` (`log_line` → `%TEMP%\palisades_embed.log`, en fait `C:\TempGame\palisades_embed.log` sur cette machine), logs `hb ui`, `state:`, hooks, et scripts PowerShell de mesure (capture d'écran + `ShowWindow` hide/show + diff de pixels).

Essais successifs et résultats :

1. **Sous-classement WndProc pour bloquer la minimisation Win+D** (`install_no_minimize` : blocage `WM_SYSCOMMAND SC_MINIMIZE`, réécriture du `WINDOWPOS` de minimisation `-32000` vers le dernier rect, `WM_SIZE(SIZE_MINIMIZED)` avalé).
   - Résultat : la fenêtre reste `vis=true icon=false cloak=0`, mais l'utilisateur voit l'overlay **noir** (opaque). Confirmé par pixels : zones transparentes = `0,0,0` alors que le wallpaper caché est `55,50,44`.
   - Cause partielle : pendant le mode « show desktop » de Windows, les fenêtres non minimisées sont composées sans alpha (noir). De plus le hook ne captait pas toujours Win+D.

2. **Recréation de surface GL après minimisation interceptée** (`Visible(false)` → `Visible(true)+Maximized` + resize échelonné sur frames consécutives avec `request_repaint`).
   - Résultat : toujours noir pendant/après Win+D.

3. **Détection de l'état « bureau seul »** (`desktop_only_state()` : foreground Progman/WorkerW + aucune fenêtre applicative visible non minimisée, en filtrant UWP `ApplicationFrameWindow`/`CoreWindow` et les fenêtres cloaked) + `activate_on_desktop()` (retrait temporaire `WS_EX_NOACTIVATE`, `SetForegroundWindow`, `AttachThreadInput`) + remise au-dessus de Progman.
   - Résultat : l'activation sort bien du mode show-desktop (fg = Palisades Overlay, wallpaper de nouveau visible derrière en cachant l'overlay), mais l'overlay reste **opaque noir**.
   - Note : `SetForegroundWindow` depuis un process en arrière-plan échoue sans `AttachThreadInput` ; `ToggleDesktop()` COM ne déclenche pas les mêmes messages que le vrai Win+D clavier.

4. **`SetParent` vers Progman (embed)** : la fenêtre enfant reste visible pendant Win+D et `ui()` continue d'être appelé (`hb ui` dans le log), contrairement à l'ancien essai ADR-010, mais le fond transparent devient **opaque noir** (enfant de Progman → DWM ne compose pas l'alpha de la surface GL). Testé en live via PowerShell : même résultat.

5. **Hook clavier bas niveau `WH_KEYBOARD_LL` pour intercepter Win+D** (`RegisterHotKey` MOD_WIN+D échoue avec erreur 1409 HOTKEY_ALREADY_REGISTERED, Explorer l'a déjà enregistré). Le hook avale Win+D et l'application minimise/restaure elle-même les fenêtres via `EnumWindows` + `ShowWindowAsync(SW_MINIMIZE/SW_RESTORE)`, sans entrer dans le mode show-desktop de Windows.
   - Résultat : le hook fonctionne (log `toggle_show_desktop: minimized N windows`), mais l'overlay reste **noir** sur le bureau. Piège test : `keybd_event` avec D enfoncé immédiatement après LWIN n'est pas toujours vu par `GetAsyncKeyState(VK_LWIN)` dans le hook ; ajouter ~120 ms entre les deux.

6. **WS_EX_LAYERED / passthrough souris** : remplacement de `ViewportCommand::MousePassthrough` (winit ajoute `WS_EX_LAYERED | WS_EX_TRANSPARENT`, ex-style `0x80800B0`) par un retour `HTTRANSPARENT` sur `WM_NCHITTEST` dans le WndProc sous-classé + nettoyage du style (`ex=0x8000090`).
   - Résultat : pas de changement, toujours noir. (Piste issue d'egui #8423 / notes d'un projet tiers : `WS_EX_LAYERED` avec alpha 255 peut rester compatible, mais ce n'était pas la cause ici.)

7. **Diagnostic GL** : ajout d'un log `glGetIntegerv(GL_ALPHA_BITS)` dans le contexte glow :
   - `gl alpha_bits=0 version=3.3.0 Core Profile Context 26.11.2.261112 renderer=AMD Radeon RX 6900 XT`.
   - `glReadPixels` sur (1200,700) renvoie `[0,0,0,0]`.
   - Piste forte : sur GPU AMD/Windows, eframe glow + viewport racine transparent rend un fond **opaque noir** malgré `clear_color=[0,0,0,0]` (issu egui #3551 « Native Transparency Nonfunctional On Certain Devices — AMD » ; #3551 fermé par « addition of viewports », #8423 : les viewports enfants transparents fonctionnent sur Windows glow).
   - `enforce_desktop_window` et `send_to_bottom` sont inchangés depuis `43391cb` où l'overlay semblait transparent.

8. **WIP en cours (interrompu à la demande de l'utilisateur)** : déplacer le rendu de l'overlay dans un **viewport immédiat dédié transparent** (`egui::ViewportId::from_hash_of("palisades_overlay_vp")`, titre `Palisades Overlay`) pendant que le viewport racine devient une fenêtre hôte transparente 1×1 « Palisades Host » ; `update_impl` garde le housekeeping + les fenêtres enfants, le rendu overlay passe dans `overlay_frame(ctx)`.
   - État : `cargo check --offline` passe (0 erreur). Le `cargo build --release` lancé pour tester a été interrompu par l'utilisateur ; le binaire `target/release/palisades.exe` peut être en retard sur les sources.
   - Modifs non commitées : `src/app.rs`, `src/platform/dwm.rs` (contient aussi les hooks Win+D, minimise watch, `HTTRANSPARENT`, fonctions d'essai `desktop_only_state`, `activate_on_desktop`, `embed_into_desktop`, `raise_top_noactivate`, logs de debug `hb ui`/`state:` à nettoyer).
   - `send_to_bottom` a été remis dans sa version d'origine (SetWindowPos après Progman) après un essai où passer la fenêtre précédant Progman dans la z-order plaçait l'overlay au-dessus des applis.

Pistes suivantes :
- Tester réellement le rendu overlay en viewport enfant transparent (build release + vérif pixels via script `m4.ps1` : diff hide/show, `same` doit rester majoritaire, `B` ≈ 0, zones vides = wallpaper). Si le viewport enfant est aussi noir sur AMD, envisager `wgpu` (ADR : lourd) ou une fenêtre layered `UpdateLayeredWindow` avec rendu logiciel, ou vérifier `DwmEnableBlurBehindWindow` réappliqué après création du viewport.
- Si le viewport enfant est transparent : vérifier Win+D (hook clavier + toggle minimize/restore) puis nettoyer les hooks/essais inutiles et les logs, mettre à jour CHANGELOG/ADR.
- Scripts de diagnostic temporaires : `/tmp/m2.ps1`…`m4.ps1`, `/tmp/wins.ps1`, log `C:\TempGame\palisades_embed.log`.

## 2026-12-19 — Édition de fichiers par script PowerShell : `Set-Content -NoNewline` sur un tableau concatène tout
- Méthode tentée : reconstruction de `src/app.rs` par `Set-Content $p $out -Encoding UTF8 -NoNewline` où `$out` est un `List[string]` de lignes.
- Erreur / résultat : toutes les lignes sont collées sans séparateur, le fichier devient une seule ligne (commentaires `//` avalant le reste) ; `cargo check` ne peut plus rien lire.
- Raison : en PowerShell 5, `-NoNewline` supprime aussi les séparateurs entre éléments du tableau. Le contenu restait récupérable en réinsérant les sauts de ligne hors chaînes/commentaires (script Python `restore_app.py` guidé par les espaces d'indentation et les commentaires), mais coûteux et risqué.
- Piste suivante : ne jamais utiliser `Set-Content -NoNewline` avec un tableau ; utiliser `Set-Content $p $out -Encoding UTF8` (sans `-NoNewline`) ou `[IO.File]::WriteAllText($p, ($out -join "`n"), [Text.UTF8Encoding]::new($false))`.

## 2026-12-19 — Tests headless egui : clics sur widgets dans une `Area`
- Méthode tentée : simuler move → press → release sur 3 frames avec `ctx.run_ui`.
- Erreur / résultat : `hovered()/clicked()` restent faux sur les widgets placés dans une `egui::Area` (il faut 2 frames de chauffe avant que le hit-test ne voie la layer) ; et appeler `out.has_focus()` à l'intérieur de `ctx.input(|i| ...)` provoque un deadlock RwLock epaint (10 s) car `Response::has_focus()` reprend le lock du contexte.
- Raison : timing du hit-test par layer d'Area + réentrance du verrou de contexte egui.
- Piste suivante : dans les tests headless, envoyer 2 frames `PointerMoved` avant le press ; toujours sortir les appels `Response::*` (has_focus, hovered…) des closures `ctx.input(|i| ...)`.

## 2026-12-18 — Overlay noir opaque : résolu (hôte racine 1x1 + WS_EX_LAYERED précoce)
- Méthode tentée : viewport enfant transparent + hôte racine 1x1, puis `WS_EX_LAYERED` + `SetLayeredWindowAttributes(255, LWA_ALPHA)` posés après coup par le tick.
- Erreur / résultat : toujours noir (pixels 4,4,4) ; `DwmEnableBlurBehindWindow` réappelé sans effet ; `SetLayeredWindowAttributes` après création sans effet.
- Raison de l'échec : (1) l'hôte racine plein écran était lui-même opaque noir et couvrait tout ; (2) sur AMD le driver choisit le chemin DXGI (alpha ignoré) si `WS_EX_LAYERED` n'est pas présent AVANT la création de la surface GL (GLFW #2731, SDL #15751).
- Piste suivante (validée par captures) : hôte 1x1 + `with_mouse_passthrough(true)` sur le viewport overlay (winit pose `WS_EX_LAYERED` avant la surface), puis `enforce_desktop_window` retire `WS_EX_TRANSPARENT` et appelle `SetLayeredWindowAttributes(255, LWA_ALPHA)`. Diff pixels bureau avec/sans overlay : ~90 % identiques, seuls les containers diffèrent.
