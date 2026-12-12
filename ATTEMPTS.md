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
