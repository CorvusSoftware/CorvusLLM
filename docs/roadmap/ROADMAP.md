# Feuille de route CorvusLLM

Pas de dates promises. Les cases ne sont cochées qu'après preuve ; un dossier présent ne signifie pas que son module est implémenté. Statuts : prévu, en cours, bloqué, validé. Les étapes peuvent évoluer via ADR.

## Phase 0 — Fondation
- [x] Définir vision, stack, architecture cible, conventions, politique i18n et roadmap dans docs/.
- [x] Définir AGENTS.md et réserver les dossiers modulaires via marqueurs Git.
- [x] Adopter la licence AGPL-3.0-only et établir un README racine durable.
- [ ] Vérifier outils et versions compatibles sur plateformes cibles.
- [ ] Initialiser Flutter, Cargo workspace, CMake/FFI ; établir commandes réelles, CI et garde-fous de taille.

## Phase 1 — MVP Chat
- [ ] UI minimaliste Chat, menu latéral, sélecteur et historique SQLite.
- [ ] Anglais et français (catalogues, accessibilité, tests).
- [ ] Contrat Rust streaming/annulation, API compatible OpenAI via faux serveur et test autorisé.
- [ ] Inférence GGUF locale via llama.cpp, import, limites mémoire, test hors ligne.
- [ ] Build/test sur Android et iOS ; documenter matériel et modèles compatibles.

## Phase 2 — Fournisseurs et routeur
- [ ] Adaptateurs fournisseurs et endpoints personnalisés selon tests.
- [ ] Modes Local/Cloud/Auto, profils, budget, consentement et motif du routage.
- [ ] Gestion catalogue/download/checksum/licence, erreurs, benchmarks.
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
État initial : fondation documentaire ; aucune application fonctionnelle, aucune intégration fournisseur, aucun test de build exécuté. Les phases 1–5 ne sont pas démarrées. Pour chaque changement, noter résultat vérifié, lien commit/PR si disponible, limites et prochain jalon ; pas de pourcentage fictif.
