# Workflow IA — protocole de session

Projet développé uniquement par IA, sessions successives sans mémoire partagée autre que ce dépôt. Ce protocole rend le relais fiable.

## Début de session

1. Lire AGENTS.md, TODO.md, ATTEMPTS.md, docs/DECISIONS.md.
2. Vérifier l'état : git status si dépôt, cargo build doit être vert avant de toucher quoi que ce soit. Si rouge, corriger en premier (et consigner dans ATTEMPTS.md si échec non trivial).
3. Choisir la première tâche non cochée de la phase en cours dans TODO.md. Ne pas sauter de phase.

## Pendant la tâche

- Implémenter le minimum qui satisfait la tâche. S'inspirer des patterns des phases précédentes plutôt que d'inventer.
- Toute nouvelle dépendance = ADR dans docs/DECISIONS.md avant de l'ajouter à Cargo.toml.
- Toute approche qui échoue deux fois : arrêt, consignation dans ATTEMPTS.md, changement de méthode. Jamais de troisième tentative identique.
- Perf : relire docs/PERF.md avant tout code de boucle, timer ou worker.

## Fin de tâche / fin de session

1. cargo build vert. Pour phases avec UI : test manuel selon la définition de fait de TODO.md.
2. Cocher TODO.md. Mettre à jour CHANGELOG.md si visible utilisateur.
3. Si décision structurante : ADR.
4. Si échec en cours non résolu : entrée ATTEMPTS.md complète.
5. Résumé court à l'utilisateur : fait (avec preuve build/test), reste, risques nouveaux.

## Format de handoff entre sessions

Si une session s'arrête en plein milieu d'une tâche, laisser dans TODO.md sous la tâche concernée une ligne "En cours (session AAAA-MM-DD) : ... blocage éventuel ..." pour que la session suivante reprenne exactement au même point.

## Commit (quand git sera initialisé)

Messages courts type conventional (feat:, fix:, docs:, chore:), un sujet par commit. Ne pas committer de fichiers générés (/target/ est ignoré) ni de config utilisateur réelle.
