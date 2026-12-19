# AGENTS.md — règles dev (IA uniquement)

Ce projet est développé exclusivement par des agents IA, en plusieurs sessions. Ces règles garantissent la continuité entre sessions.

## Avant de coder (obligatoire)

1. Lire TODO.md — première tâche non cochée de la phase en cours.
2. Lire ATTEMPTS.md — ne jamais retenter une approche qui y est consignée.
3. Lire docs/DECISIONS.md — décisions structurantes déjà prises.
4. Si le dossier est un dépôt git : git status, ne pas écraser de travail non commité.

## Pendant le travail

- Une phase à la fois, dans l'ordre de TODO.md. Pas de feature hors phase.
- Changement minimal qui fait avancer la tâche cochée. Pas de refactor gratuit.
- Jamais d'IO bloquante sur le thread UI : réseau, décodage audio, COM SMTC vivent dans des threads workers qui communiquent par channels.
- Jamais de polling : voir les règles repaint/intervalle dans docs/PERF.md.
- Aucune dépendance nouvelle sans ADR dans docs/DECISIONS.md (justifier : taille, RAM, maintenance).
- Windows 10/11 x64 uniquement. Pas de portabilité Linux/macOS visée.

## Après chaque tâche

1. cargo build (réparer avant de continuer).
2. Test manuel ciblé selon la définition de "fait" de la phase dans TODO.md.
3. Cocher la tâche dans TODO.md et la partie livrée dans la section « Suivi par parties » de TODO.md (une case par partie livrée : codé + check/tests verts ; validation runtime dans la partie dédiée).
4. Mettre à jour CHANGELOG.md si comportement visible.
5. Si une décision change : nouvel ADR dans docs/DECISIONS.md (numéro suivant, jamais réécrire un ADR passé, le superseder).
6. Échec rencontré : consigner immédiatement dans ATTEMPTS.md (format dans le fichier), puis changer d'approche.

## Journal anti-boucle

ATTEMPTS.md est la mémoire partagée des échecs. Règle héritée du projet .NET d'origine : avant toute résolution de problème, le lire ; après tout échec, y écrire date, méthode tentée, erreur, raison, piste suivante. Ne jamais proposer deux fois la même approche documentée.

## Style

- Code et commits en anglais ou français sobre, commentaires courts.
- Réponses à l'utilisateur courtes et factuelles : fait / vérifié / reste. Commencer par la case de la partie livrée (ex. `- [x] Partie N — ...`).
- Pas d'emoji, pas de promesse sur ce qui n'a pas été build ni testé.
