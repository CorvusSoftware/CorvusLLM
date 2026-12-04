# Moteur de conversation Rust

Incrément fusionné dans main (PR #3) : crate corvus-chat, sans dépendance externe. Le transport et l'inférence ne sont pas encore connectés. L'interface Flutter ne simule aucune réponse.

## Contrat interne

- `core/chat/src/conversation.rs` : Conversation détient les tours en mémoire, accepte une requête texte et réutilise select_model avant toute insertion. Un seul flux actif par conversation ; entrée vide, limite mémoire, capacité texte absente ou erreur de routeur ne modifient pas l'historique.
- `core/chat/src/generation.rs` : Generation opaque clonable, identifiant séquentiel local et signal atomique coopératif. L'identité privée empêche une génération d'une autre conversation (même numéro) de modifier un tour. Le runtime doit sérialiser les événements et consulter le signal d'arrêt.
- `core/chat/src/turn.rs` : texte utilisateur, réponse accumulée, modèle et lieu sélectionnés, état Streaming / Completed / Cancelled / Failed. Le contenu n'est pas Debug-printable. Erreurs structurées sans texte fournisseur ni secrets.

```text
start -> Streaming -> Delta(s) -> Streaming
                 -> Finished -> Completed
                 -> Failed -> Failed
                 -> cancel -> Cancelled
```

Un dépassement de sortie arrête le flux, conserve la réponse partielle et retourne OutputLimit ; aucune troncature de fragment UTF-8. Échec, annulation et destruction de conversation active signalent le worker. Tout événement tardif ou étranger est rejeté ; aucun fallback implicite. La terminaison est irréversible. L'arrêt coopératif ne garantit pas encore l'interruption réseau/native, et les adapters devront vérifier à nouveau destination, consentement et données au moment de l'envoi. Le contexte en tokens reste fourni par l'appelant, pas déduit de ces limites.

## Limites initiales

64 KiB par entrée, 256 KiB par réponse, 128 tours par conversation (plafond de contenu texte d'environ 40 MiB, hors métadonnées et allocations). Choix conservateur initial, à mesurer sur mobile ; pas de troncature silencieuse ni suppression automatique de l'historique. Ces limites ne constituent pas une estimation de tokens, un budget de coût ou une protection globale contre tous les usages mémoire. Pas de stockage SQLite, pièces jointes, outils, sérialisation/ABI stable, concurrence de plusieurs flux, ni réseau.

## Vérification

12 tests dans `core/chat/tests/conversation.rs` : Unicode, provenance, routage autorisé/refusé, entrées invalides, double lancement, annulation, événements tardifs/étrangers, états terminaux, erreur partielle, dépassement, historique et destruction. Les commandes de CI existantes incluent cargo fmt, Clippy, cargo test --locked --workspace --all-targets et cargo build --locked --workspace. Le lockfile est confronté à la régénération Cargo. CI push 47355629280 et PR 47355643602 vertes sur 28b3c12 : 23 tests Rust, 5 Flutter, format/lint/build réussis. Revue indépendante non confirmée. L'adaptateur suivant introduit le transport, sans interface reliée.

Suite : [premier fournisseur API](API_PROVIDER.md), contrôle d'annulation côté adaptateur et pont Flutter/Rust, avec tests d'intégration. Générer les plateformes natives et capturer le verrou Flutter via SDK.
