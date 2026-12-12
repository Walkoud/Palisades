# Gadgets — spécifications

Chaque gadget implémente un trait commun (draw dans un contexte egui, tick à intervalle déclaré, réception d'events worker). Config par instance persistée dans la config Rust. Règles perf transverses : docs/PERF.md.

## Horloge (phase 3)
Affichage heure/date. Tick 1 s uniquement si visible. Zéro réseau.

## Monitor système (phase 3)
CPU/RAM via compteurs natifs Windows (pas de lib de monitoring lourde). Tick 1 s si visible.

## Post-it (phase 3)
Note texte éditable, persistance dans la config (correspond aux Notes legacy). Mode sombre prévu au même titre que le reste du thème.

## Dynamic Island (phase 3)
Fenêtre pill séparée hébergeant n'importe quel gadget. Règles : pagination au scroll, expand au clic et survol temporisé, épinglage barre de tâches ou libre, ALT+drag pour déplacer, thème/rayon/opacité configurables. Le contenu n'est rendu que pour le widget courant.

## Now Playing (phase 4)
Source : SMTC Windows (Windows.Media.Control). Events de session : titre, artiste, état lecture, pochette. Thread STA dédié (platform/smtc). Rendu : layouts compact/classique/barre taskbar, couleur d'accent dérivée de la pochette, auto-hide plein écran, source auto ou épinglée persistée. Discord Rich Presence en option : même source, pipe IPC Discord, réglage vie privée (masquer titre/artiste/app), priorité par app avec fallback. Import des réglages legacy : docs/IMPORT.md.

## Radio (phase 5)
Source : Radio Browser (gratuit, sans clé API, 40k+ stations). Recherche et favoris dans un worker réseau (net/radio_browser) ; lecture audio dans le thread audio dédié. Dépendance audio à choisir par ADR en phase 5 (candidat : rodio) en pesant RAM/CPU de décodage. Volume, prev/next favori, statut explicite, cache métadonnées borné.

## Football (phase 5)
Scores en direct, fixtures, résultats, crests des équipes (cache images disque borné, docs/PERF.md règle 5), clubs suivis persistés, deux styles de cartes, détail au clic. Worker réseau dédié, polling borné (30-60 s) uniquement gadget visible, erreurs affichées sans crash.
