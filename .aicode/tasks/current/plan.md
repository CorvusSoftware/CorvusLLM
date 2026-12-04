# Moteur de conversation Rust

Objectif : machine d'état avec routeur réel, messages partiels, annulation, erreurs, limite mémoire et rejet des événements périmés. Périmètre core/chat, workspace, lockfile, tests, docs. Aucun réseau ni pont natif. Critères : 12 tests ciblés, régression Rust/Flutter, lockfile, format/lint/build, revue. Risque : événements étrangers, arrêt coopératif et mémoire bornée.
