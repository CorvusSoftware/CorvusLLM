# Stack polyglotte

Choix de conception ; Rust 1.85.1 validé en CI sur la première tranche. Flutter 3.29.3 proposé en CI pour le shell, validation à confirmer. Les autres toolchains restent à établir.

| Langage | Responsabilité | Outils cibles |
|---|---|---|
| Dart | Présentation, navigation, état UI, localisation | Flutter, état local initial, gen_l10n/ARB ; Riverpod si complexité justifiée |
| Rust | Domaine, streaming, routeur, providers, mémoire, permissions, orchestration, services | Cargo workspace, Tokio, Axum si HTTP serveur |
| C/C++ | Inference GGUF et audio natif, ABI C stable | llama.cpp, CMake ; whisper.cpp facultatif |
| SQL | Stockage et migrations | SQLite local ; PostgreSQL/pgvector serveur si justifié |
| TypeScript | Automatisation navigateur et extensions isolées | Playwright, runtime Node si nécessaire |
| Python | Outils IA spécialisés facultatifs | environnement et dépendances isolés |
| Kotlin | Ponts Android nécessaires | Gradle/SDK Android |
| Swift | Ponts iOS/macOS nécessaires | Xcode |
| WGSL/GLSL/Metal | Shaders seulement si besoin démontré | toolchains GPU spécifiques |

Rust est la source de vérité des règles métier. Flutter Rust Bridge/FFI est le pont candidat entre Dart et Rust, ABI C entre Rust et C++. Définir ownership, annulation, erreurs, threads, versions et types sérialisés ; pas de panic ni exception à travers l'ABI. Ne pas dupliquer le routeur dans Dart. Web : adaptateur réseau ou WASM évalué séparément, pas de promesse de compatibilité native.

Choisir versions épinglées après tests de compatibilité, enregistrer manifests et lockfiles adaptés. Limiter les dépendances ; vérifier licences, maintenance, vulnérabilités, taille, coût énergétique et support plateforme. Pas d'ajout de langage, framework ou service sans justification et ADR si impact architectural.
