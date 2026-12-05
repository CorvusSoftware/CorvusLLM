# Feuille de route CorvusLLM

Les cases cochées correspondent à un périmètre fusionné et vérifié. Elles ne signifient ni disponibilité sur mobile, ni validation en production. Les références indiquent les preuves et limites de chaque incrément. Pas de date promise ; les décisions d’architecture peuvent évoluer via ADR.

## Phase 0 — Fondation

- [x] Définir vision, stack, architecture cible, conventions, politique i18n et feuille de route.
- [x] Définir AGENTS.md et réserver les dossiers modulaires via marqueurs Git.
- [x] Adopter la licence AGPL-3.0-only et établir un README racine durable.
- [x] Initialiser le workspace Cargo, le verrou des dépendances, la CI Rust et les contrôles de taille des fichiers source. Voir [fondation Rust](../development/RUST_FOUNDATION.md) et [qualité](../development/QUALITY.md).
- [x] Initialiser le [shell Flutter](../development/FLUTTER_SHELL.md), la [bibliothèque native CMake/ABI C](../development/GGUF_NATIVE.md) et le [pont Rust/C++](../development/GGUF_RUST_BRIDGE.md).
- [ ] Vérifier l’outillage et les versions sur toutes les cibles prévues ; compléter les contrôles de taille des fonctions pour les autres langages.

## Phase 1 — MVP Chat

- [x] [Interface Flutter](../development/FLUTTER_SHELL.md) : Chat, navigation latérale, état du modèle, thèmes et localisation initiale anglais/français. Work et Companion ont des écrans d’attente, sans runtime.
- [x] [Streaming et annulation côté Rust](../development/CHAT_STREAM.md), avec [liaison Flutter locale](../development/FLUTTER_LOCAL_CHAT.md) et inférence GGUF CPU testée sous Linux.
- [x] [Historique Flutter](../development/FLUTTER_HISTORY.md) : sauvegarde, ouverture et suppression explicites des copies dans SQLite sous Linux. Pas de sauvegarde automatique.
- [x] [Catalogue local](../development/MODEL_CATALOG.md), [persistance et préférence](../development/CATALOG_PERSISTENCE.md), [essai de compatibilité native](../development/GGUF_COMPATIBILITY.md) et [gestionnaire de modèles Flutter](../development/FLUTTER_MODEL_MANAGER.md). Import GGUF avec checksum et référence de licence ; pas de téléchargement.
- [ ] **Android/iOS** : générer les projets natifs Flutter ; compiler et tester les paquets sur appareil ; adapter les ponts Rust et le stockage sécurisé aux deux plateformes. L’interface Dart existe ; aucun APK ni IPA n’est validé.
- [ ] Mesurer les limites de mémoire, vérifier l’inférence hors ligne (réseau coupé) sur les cibles et documenter le matériel et les modèles compatibles.
- [ ] Compléter la validation d’accessibilité et verrouiller les dépendances Flutter résolues.

## Phase 2 — Fournisseurs et routeur

- [x] Adaptateurs texte à destination fixe : [OpenAI](../development/API_PROVIDER.md), [Mistral AI](../development/MISTRAL_PROVIDER.md), [Anthropic](../development/ANTHROPIC_PROVIDER.md), [Google Gemini](../development/GEMINI_PROVIDER.md), [DeepSeek](../development/DEEPSEEK_PROVIDER.md), [xAI](../development/XAI_PROVIDER.md) et [OpenRouter](../development/OPENROUTER_PROVIDER.md). Dernier fournisseur fusionné dans la [PR #22](https://github.com/CorvusSoftware/CorvusLLM/pull/22).
- [x] Politique de routage Rust et [sélection Local/Cloud dans Chat](../development/FLUTTER_API_CHAT.md), avec consentement Cloud par message. Le mode Auto n’est pas encore proposé dans l’interface.
- [x] [Coffre système Linux](../development/SYSTEM_CREDENTIAL_VAULT.md) : clé distincte par fournisseur, usage explicite après consentement, sans repli sur une autre clé.
- [ ] Valider les appels authentifiés aux API publiques avec un budget autorisé ; aucun appel réel revendiqué par les tests de l’intégration OpenRouter.
- [ ] Compléter le mode Auto côté application, les profils, budgets et explications du routage ; adapter et valider les coffres sur les autres plateformes.
- [ ] Prendre en charge les endpoints personnalisés selon leurs contrats, le catalogue distant, les téléchargements et les benchmarks.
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

Le prototype de développement testé est Linux : interface Flutter et exécutables Rust pour le chat local et Cloud. La CI valide l’interface, le GGUF de test et le coffre Linux ; elle ne remplace ni les tests sur téléphone ni les essais API réels. Pour chaque changement, noter la preuve (PR, commit ou test), la plateforme et les limites.
