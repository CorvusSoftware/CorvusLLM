# ADR 0001 — Local-first et architecture polyglotte

Date : 2026-12-04. Statut : décision initiale de conception ; implémentation et choix de versions à valider.

## Contexte
Une interface minimaliste mobile/desktop doit servir des modèles GGUF locaux et plusieurs API, avec Chat, Companion et Work. Companion doit pouvoir survivre à la fermeture de l'application si un runtime permanent est configuré.

## Décision
Flutter/Dart pour UI ; Rust pour domaine et services ; C/C++ pour moteurs natifs via ABI C. SQL pour persistance. Extensions Python/TypeScript et ponts Kotlin/Swift facultatifs. Local-first, cloud explicite, routeur commun, modules indépendants, documentation dans docs/.

## Alternatives
Flutter seul : moins de frontières mais logique et orchestration difficilement réutilisables côté serveur. Application native séparée par plateforme : intégration fine mais duplication UI. Backend distant obligatoire : incompatible avec l'objectif local-first.

## Conséquences
Complexité FFI, packaging et tests multi-plateformes ; besoin de contrats versionnés et de mesures matérielles. Web nécessite un transport adapté. Runtime permanent facultatif pour Companion. La disponibilité des moteurs et fournisseurs doit être prouvée avant déclaration de support.
