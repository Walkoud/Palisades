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

## Règles (non négociables)

1. Repaint à la demande uniquement : evento, drag, animation explicite avec fin prévue. Interdit : boucle de repaint à 60 fps au repos.
2. Timers gadget seulement si le gadget est visible : horloge 1 s, sysmon 1 s max. SMTC : events, jamais de polling.
3. Réseau : workers dédiés, timeouts courts, backoff exponentiel, pas de retry agressif. Erreur réseau = état propre dans l'UI.
4. Icônes : extraction à la demande, textures réduites à la taille d'affichage, cache borné (nombre max + éviction LRU). Jamais toutes les icônes en pleine taille en RAM.
5. Images gadget (crests, pochettes) : cache disque borné, décodage hors thread UI, purge par taille.
6. Aucun chargement au démarrage au-delà de la config et de l'overlay : gadgets réseau paresseux (première ouverture).
7. Profil release : LTO fat, codegen-units 1, panic abort, strip (voir Cargo.toml).

## Anti-patterns à refuser

- WebView / navigateur embarqué, runtime wgpu complet, runtime async lourd : voir ADR-001/002.
- Polling souris ou média à intervalle fixe court.
- Recharger/reparser la config à chaque frame.
- Logger en boucle au repos.
- Threads workers qui tournent sans travail (sleep interruptible propre à l'arrêt).
