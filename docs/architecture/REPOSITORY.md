# Organisation du dépôt

La structure initiale réserve des zones par responsabilité. Les .gitkeep sont des marqueurs de dossier, à supprimer dès l'arrivée de contenu réel. Les premiers manifests Cargo et sources existent dans core/domain/, core/router/, core/chat/ et core/providers/. Le module inference/llama_cpp/ contient maintenant CMake, un header C, des sources C++ et des tests C fusionnés ; inference/llama_cpp/rust/ contient le crate de liaison natif fusionné ; core/bridge/ contient le crate de protocole et les exécutables local/cloud fusionnés ; core/memory/ contient le crate de stockage conversationnel et ses migrations fusionnés ; apps/flutter/lib/features/history/ contient la présentation et le transport d'archives fusionnés ; core/catalog/ contient le registre partagé et l'import local fusionnés ; la persistance des inscriptions et préférences dans core/memory/ est en revue. Les autres réservations ne sont pas des implémentations.

| Zone | Rôle |
|---|---|
| apps/flutter/ | application Flutter, plateformes et ressources i18n |
| core/domain/ | types et contrats métier indépendants |
| core/chat/ | conversations et streaming |
| core/companion/ | objectifs et agent persistant |
| core/work/ | missions et orchestration bornées |
| core/router/ | sélection de modèle et politique de routage |
| core/providers/ | adaptateurs API |
| core/catalog/ | registre de modèles et import local |
| core/memory/ | stockage SQLite des conversations et inscriptions de modèles, mémoire et RAG futurs |
| core/mcp/ | outils et connecteurs |
| core/security/ | politiques, autorisations, secrets |
| core/bridge/ | ponts Dart/Rust et transports |
| inference/llama_cpp/ | adaptation native GGUF |
| inference/llama_cpp/rust/ | liaison Rust/C++ et adaptateur local |
| inference/whisper_cpp/ | audio natif optionnel |
| inference/gpu/ | backends/optimisations justifiés |
| services/companion_runtime/ | exécution persistante |
| services/scheduler/ | tâches planifiées et reprise |
| services/browser/ | navigateur contrôlé |
| services/sandbox/ | isolation et exécution d'outils |
| extensions/python/ | extensions spécialisées |
| extensions/typescript/ | extensions navigateur et outils |
| tests/integration/ | tests inter-modules et contrats |
| tests/e2e/ | scénarios utilisateur et plateformes |
| tests/fixtures/ | données synthétiques légères |
| tests/benchmarks/ | mesures reproductibles |
| infrastructure/ | déploiement, CI auxiliaire et provisionnement |
| tools/ | scripts de maintenance vérifiés |
| docs/ | documentation canonique indexée |

Les tests unitaires restent près du package selon la convention de son langage (Flutter test/, Rust tests intégrés ou tests/ du crate). core/domain/, core/router/, core/chat/ et core/providers/ sont les premières crates du workspace Cargo racine ; les autres dossiers core pourront devenir crates quand leurs frontières seront stabilisées. Pas de crate vide. Les manifests, lockfiles, configs et AGENTS locaux nécessaires peuvent vivre au niveau concerné. Les répertoires spécifiques Flutter sont générés par l'outil officiel après choix des plateformes. Ne pas maintenir deux arbres de localisation.

Dépendances : UI → bridge → services métier → domaine/ports ; adaptateurs implémentent les ports. Les services permanents réutilisent core sans dépendre de l'UI. Éviter les imports transversaux directs et cycles ; tests peuvent dépendre des modules testés, jamais l'inverse. Les nouveaux dossiers sont ajoutés à ce document avec leur responsabilité. Noms exacts vérifiés par outils avant lecture ou modification.

Le [gestionnaire de modèles](../development/FLUTTER_MODEL_MANAGER.md) fusionné ajoute `apps/flutter/lib/features/models/` et le protocole de catalogue dans `core/bridge/src/catalog_protocol.rs` ; les services réutilisent core/catalog et core/memory.

Le [coffre système](../development/SYSTEM_CREDENTIAL_VAULT.md) en revue remplace le marqueur de core/security par un crate Rust ; apps/flutter/lib/features/credentials/ contient la gestion de présentation et features/process/ le transport JSON commun.
