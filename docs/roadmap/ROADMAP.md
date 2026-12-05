# Feuille de route CorvusLLM

Pas de dates promises. Les cases ne sont cochées qu'après preuve ; un dossier présent ne signifie pas que son module est implémenté. Statuts : prévu, en cours, bloqué, validé. Les étapes peuvent évoluer via ADR.

## Phase 0 — Fondation
- [x] Définir vision, stack, architecture cible, conventions, politique i18n et roadmap dans docs/.
- [x] Définir AGENTS.md et réserver les dossiers modulaires via marqueurs Git.
- [x] Adopter la licence AGPL-3.0-only et établir un README racine durable.
- [ ] Vérifier outils et versions compatibles sur plateformes cibles.
- [ ] Initialiser Cargo workspace, CI Rust et premiers garde-fous de taille (PR #1 fusionnée, CI verte ; verrou Cargo vérifié en PR #2 ; revue indépendante non confirmée).
- [ ] Initialiser Flutter (shell et 5 tests fusionnés), CMake natif fusionné, FFI Rust/C++ fusionnée et plateformes ; compléter les garde-fous de taille multi-langages.

## Phase 1 — MVP Chat
- [ ] UI minimaliste Chat, menu latéral et état modèle (shell fusionné) ; liaison Flutter locale et historique en mémoire fusionnés PR #7 ; sélection Local/Cloud et consentement ponctuel fusionnés PR #8 ; crate SQLite fusionné PR #9 ; historique Flutter explicite fusionné PR #10 ; catalogue Rust fusionné PR #11, persistance des inscriptions et préférence fusionnées PR #12, gestionnaire GGUF et sélection UI fusionnés PR #14.
- [ ] Anglais et français (catalogues et tests initiaux verts, PR #2 fusionnée ; accessibilité complète restante).
- [ ] Contrat Rust streaming/annulation (machine d'état fusionnée et 12 tests verts en PR #3) ; premier adaptateur Chat Completions et 10 tests loopback/contrat fusionnés en PR #4 ; test API externe autorisé restant.
- [ ] Inférence GGUF locale via llama.cpp (bibliothèque CPU/ABI C et tests fusionnés en PR #5 ; pont Rust fusionné en PR #6), import local vérifié par checksum fusionné PR #11 ; essai de compatibilité native fusionné PR #13 ; limites mémoire réelles et test hors ligne OS restant à faire.
- [ ] Build/test sur Android et iOS ; documenter matériel et modèles compatibles.

## Phase 2 — Fournisseurs et routeur
- [ ] Adaptateurs fournisseurs et endpoints personnalisés selon tests (premier adaptateur OpenAI fusionné ; Mistral AI fusionné PR #16 ; Anthropic Claude fusionné PR #17 ; Google Gemini fusionné PR #18 ; [DeepSeek](../development/DEEPSEEK_PROVIDER.md) fusionné PR #20 ; [xAI](../development/XAI_PROVIDER.md) fusionné PR #21 ; [OpenRouter](../development/OPENROUTER_PROVIDER.md) en revue).
- [ ] Modes Local/Cloud/Auto, profils, budget, consentement et motif du routage (première politique pure Rust fusionnée ; sélection Local/Cloud et autorisation par message fusionnées PR #8 ; coffre Linux OpenAI fusionné PR #15 ; extension Mistral fusionnée PR #16 ; Anthropic fusionné PR #17 ; Gemini fusionné PR #18 ; DeepSeek fusionné PR #20 ; xAI fusionné PR #21 ; OpenRouter en revue ; Auto, autres coffres et budgets restants).
- [ ] Gestion catalogue/download/checksum/licence, erreurs, benchmarks (catalogue Rust et import local fusionnés PR #11 ; persistance et préférence fusionnées PR #12 ; essai GGUF fusionné PR #13, gestionnaire Flutter fusionné PR #14 ; téléchargement et catalogue distant restent ouverts).
- [ ] Projets, fichiers, export/suppression et réglages de confidentialité.

## Phase 3 — Outils, mémoire et multimodal
- [ ] Mémoire persistante contrôlée, RAG, embeddings autorisés.
- [ ] MCP et permissions par outil, provenance, défense prompt injection.
- [ ] Voix STT/TTS et images selon capacités, tests d'accessibilité.

## Phase 4 — Work et Companion
- [ ] Work : missions bornées, plan, sandbox, fichiers, rapport de preuves.
- [ ] Companion : objectifs, mémoire, scheduler durable, reprise/idempotence, approbation, délégation et notifications.
- [ ] Runtime permanent auto-hébergeable et option cloud explicite ; tests de redémarrage, quotas et arrêt d'urgence.

## Phase 5 — Extension et distribution
- [ ] Desktop Windows/macOS/Linux et Web adapté ; vérifier matrice de capacités.
- [ ] Locales extension 1 puis 2 (voir [LOCALIZATION](../product/LOCALIZATION.md)), RTL et révision humaine.
- [ ] Durcissement sécurité, audit dépendances, SBOM, signatures, benchmarks, restauration.
- [ ] Releases versionnées, documentation utilisateur et procédures de mise à jour.

## Suivi
État : première tranche Rust fusionnée ; voir [preuves et limites](../development/RUST_FOUNDATION.md). [Shell Flutter](../development/FLUTTER_SHELL.md) fusionné ; [contrat conversation Rust](../development/CHAT_STREAM.md) fusionné ; [premier fournisseur API](../development/API_PROVIDER.md) fusionné ; [moteur natif GGUF](../development/GGUF_NATIVE.md) fusionné ; [pont Rust/C++](../development/GGUF_RUST_BRIDGE.md) fusionné ; [liaison Flutter locale](../development/FLUTTER_LOCAL_CHAT.md) fusionnée ; [liaison API Flutter](../development/FLUTTER_API_CHAT.md) fusionnée ; [persistance SQLite](../development/SQLITE_HISTORY.md) fusionnée ; [historique Flutter](../development/FLUTTER_HISTORY.md) fusionné ; [catalogue et import GGUF](../development/MODEL_CATALOG.md) fusionnés ; [persistance du catalogue](../development/CATALOG_PERSISTENCE.md) fusionnée ; [vérification native GGUF](../development/GGUF_COMPATIBILITY.md) fusionnée ; [gestionnaire de modèles Flutter](../development/FLUTTER_MODEL_MANAGER.md) fusionné ; [coffre système des clés](../development/SYSTEM_CREDENTIAL_VAULT.md) fusionné ; [Mistral AI](../development/MISTRAL_PROVIDER.md) fusionné ; [Anthropic Claude](../development/ANTHROPIC_PROVIDER.md) fusionné ; [Google Gemini](../development/GEMINI_PROVIDER.md) fusionné, sans packaging natif. Les jalons applicatifs restent ouverts. Pour chaque changement, noter résultat vérifié, lien commit/PR si disponible, limites et prochain jalon ; pas de pourcentage fictif.
