# Performances — budget et règles

## Budget cible (mesure officielle)

- RAM privée au repos : < 50 Mo (overlay affiché, animations au repos, aucun worker réseau actif).
- CPU au repos : ~0 % (aucun repaint, aucun polling).
- Taille exe release : la plus petite raisonnable ; pas d'objectif chiffré tant que les phases 1-3 ne sont pas livrées.
- Démarrage à froid : pas de gel UI perceptible ; icônes chargées en différé si besoin.

## Mesure

Procedure : build release, lancer l'exe, attendre 10 s au repos, relever la mémoire privée (Task Manager colonne "Mémoire" ou PowerShell Get-Process Palisades). Consigner le chiffre dans CHANGELOG.md à chaque phase livrée.

## Mesures réelles (2026-12-12, build release, écran 2560x1440, config legacy importée)

- RAM privée au repos (settled, release) : **181 Mo** (dashboard ouvert ou fermé, working set ~108 Mo). Budget < 50 Mo **non atteint**.
- CPU au repos : **0,005 cœur** dashboard ouvert, **0,006 cœur** dashboard fermé (release, fenêtres island incluses, moyennes sur 5-6 s). Objectif ~0 % atteint dans ces scénarios.
- Avant correctif : 1,03 cœur en idle — cause = viewport enfant immediate de la Dynamic Island + commande Title à chaque frame. Island désormais dessinée dans la fenêtre principale (ADR-008), CPU retombé à 0,005.
- Multisampling glow 0 : aucun effet mesuré sur la RAM (184 Mo avant/après, 181 Mo en dernière mesure release).
- Causes probables du reste : buffers plein écran egui/glow + atlas de polices + une texture GPU par icône. Piste < 50 Mo : rendu natif Direct2D/Win32 (ADR séparé requis), ou fenêtre non plein écran. Ne pas déclarer le budget atteint tant qu'une mesure release < 50 Mo n'existe pas.

## Instrumentation frame time (P0.1)

Activer avec la variable d'environnement `PALISADES_FRAMESTATS=1` (désactivée par défaut, coût nul au repos). `src/core/framestats.rs` ne mesure que les frames d'une animation (rafale active : repli/dépli container, curtain, backdrop Android, etc.) ; le repos et le polling ne sont jamais comptés. À la fin de chaque animation, une ligne est ajoutée à `%TEMP%\palisades_frames.log` :

    [frames] n=96 fps=240.0 avg=4.17ms p50=4.16 p95=4.18 p99=4.20 max=4.25 slow8=0 drop16=0

`PALISADES_PROFILE=1` (temporaire, désactivé par défaut) écrit en plus `%TEMP%\palisades_profile.log` : `[prof] total=.. upd=.. eframe=.. ui=.. cont=.. cont=[All Apps:.., ...]` et `[upd] top=.. overlay=.. dash=.. island=.. bar=..` pour situer le coût par vue/conteneur.

**Correctif perf 2026-12-19** : le cache d'icônes mémorise aussi les échecs d'extraction (`IconCache.failed`) ; avant, chaque frame du dashboard (aperçus des cartes) et des conteneurs relançait l'extraction shell/COM des chemins en échec (~10 ms/frame dashboard + ~8 ms conteneurs). Après : dashboard ~2 ms, conteneurs ~0,5 ms, frames animées mesurées 77-115 fps (p50 8-11 ms, total ~10-13 ms) au lieu de 27-48 fps.

`n` = intervalles mesurés dans l'animation, `slow8` = frames > 8 ms, `drop16` = frames > 16 ms. Un trou > 250 ms à l'intérieur d'une rafale est ignoré. Les rafales couvrent aussi l'expand/collapse de l'Island (compté via `island_anim.is_animating()`), l'ouverture/fermeture du panneau Android et les fondus hover de 180 ms. Utiliser pendant : repli/dépli container, expand Island, ouverture Android, curtain, survol d'un autre container pendant une animation. Confirmer les FPS réellement présentés avec PresentMon/ETW DXGI. Cible à 240 Hz : p99 < 4,17 ms (toléré < 6 ms), 0 frame > 16 ms.

## Réveil événementiel (2026-12-19, non buildé)

Le polling 100 ms en passthrough est supprimé : `dwm::install_mouse_hook` installe un hook `WH_MOUSE_LL` qui compare la position du curseur aux rectangles interactifs publiés par l'overlay (`dwm::set_interactive_rects`) et appelle `ctx.request_repaint()` uniquement quand le mode clic-traversant doit basculer (entrée/sortie d'un container, gadget, onglet curtain, ou drag/menu ouvert). Aucun réveil si une app plein écran (jeu) a le focus. Le tick de secours z-order/restauration/résolution passe de 500 ms à 2 s ; le repaint de repos reste à 1 Hz (horloge/sysmon/workers/tray).

## Règles (non négociables)

1. Repaint à la demande uniquement : evento, drag, animation explicite avec fin prévue. Interdit : boucle de repaint à 60 fps au repos.
2. Timers gadget seulement si le gadget est visible : horloge 1 s, sysmon 1 s max. SMTC : events, jamais de polling.
3. Réseau : workers dédiés, timeouts courts, backoff exponentiel, pas de retry agressif. Erreur réseau = état propre dans l'UI.
4. Icônes : extraction à la demande, textures réduites à la taille d'affichage, cache borné (nombre max + éviction LRU). Jamais toutes les icônes en pleine taille en RAM.
5. Images gadget (crests, pochettes) : cache disque borné, décodage hors thread UI, purge par taille.
6. Aucun chargement au démarrage au-delà de la config et de l'overlay : gadgets réseau paresseux (première ouverture).
7. Profil release : LTO fat, codegen-units 1, panic abort, strip (voir Cargo.toml).

## Ambient Scene - retour arrière 0.3.27 (2026-12-23)
 0.3.26 (rendu logiciel 1/5 + thumbnail DWM, mesures ci-dessous dans l'historique git) a ete retiree en 0.3.27 a la demande de l'utilisateur. Mesures de reference actuelles = celles de la 0.3.25 : config reelle `rain2` cible overlay opaque, 30 FPS actif ~2,2 % GPU Engine 3D, CPU ~0,04-0,05 coeur, RAM privee ~456 Mo / WS ~284 Mo ; apres 60 s d'inactivite 10 FPS ~0,75-0,81 % GPU 3D.

## Correctif affichage Ambient Scene 0.3.28 (2026-12-25)
 rangee 0 de la fenetre opaque `Palisades Ambient Overlay` n'etait pas couverte par la zone client (decalee de 1 px sous le bord haut du HWND sous Windows) : bord haut remonte d'1 px dans `enforce_ambient_bottom_window`, aucun impact perf (meme taille client 1439 px, meme cout GPU/CPU).

## Correctif z-order overlay / Ambient au clic (0.3.29, 2026-12-25)

`focus_keyboard` renvoyait l'overlay sous l'Ambient opaque a chaque clic (raccourcis masques et clics avales jusqu'au tick de 2 s) ; l'Ambient est replace juste derriere l'overlay dans la meme operation. Aucun impact perf.

## Anti-patterns à refuser

- WebView / navigateur embarqué, runtime wgpu complet, runtime async lourd : voir ADR-001/002.
- Polling souris ou média à intervalle fixe court.
- Recharger/reparser la config à chaque frame.
- Logger en boucle au repos.
- Threads workers qui tournent sans travail (sleep interruptible propre à l'arrêt).
## Correctif Win+D / Show Desktop (0.3.31, 2026-12-25)

`stack_overlay_above_desktop` ne fait que quelques lectures de z-order et des `SetWindowPos` uniquement quand l'overlay n'est pas deja juste au-dessus du bureau (au demarrage, au retour de Win+D, au focus clavier/housekeeping). Le hook WinEvent `EVENT_SYSTEM_FOREGROUND` ne fait qu'un store atomique + le reveil UI existant (`PostMessage`) a chaque changement de fenetre au premier plan ; aucun timer ni polling supplementaire, housekeeping toujours a 2 s. Cout au repos inchange.
## Correctif RAM SMTC / icones (0.3.32, 2026-12-25)

Le worker SMTC n'enchaine plus les `RequestAsync` en boucle sur timeout : une seule operation en vol, attente bloquee sans polling (thread parque via `pollster`), retry uniquement sur echec immediat avec backoff 2->60 s. Supprime la creation d'un thread WinRT/RPC toutes les ~3,5 s (769 threads / ~4463 handles / +82 Mo WS / +190 Mo prives apres ~45 min) et les ecritures de log toutes les 15 s. Icones extraites en 96 px au lieu de 128 (-44 % de pixels par texture). Aucun polling ni reveil ajoute.