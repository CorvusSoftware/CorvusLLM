# Troisième fournisseur : Anthropic Claude

Incrément fusionné (PR #17), prototype Linux. Chat propose Claude dans le choix explicite de fournisseur au moment de la confirmation du message. Le modèle exact et la clé sont fournis par l'utilisateur ; utiliser une clé développeur limitée à un espace de travail. Pas de sélection de workspace, de découverte de modèles, de fallback ou de clé prédéfinie. Le compte Secret Service anthropic est séparé des comptes openai et mistral.

## Contrats

Sources officielles consultées le 2026-12-05 : [API overview](https://platform.claude.com/docs/en/api/overview), [API versions](https://platform.claude.com/docs/en/api/versioning?version=2023-06-01), [Streaming messages](https://platform.claude.com/docs/en/build-with-claude/streaming). Version stable 2023-06-01 volontairement épinglée ; authentification x-api-key toujours documentée. Certaines clés récentes exigent un identifiant de workspace : celles-ci ne sont pas prises en charge.

- `core/providers/src/openai/request.rs` : PreparedRequest::new_anthropic valide lieu Remote, mode non Local, allowlist exacte, capacité Text et préfixe anthropic:. Destination fixe https://api.anthropic.com/v1/messages. `transport.rs` : en-tête x-api-key marqué sensible et anthropic-version, un seul message user, stream=true et max_tokens=1024. Pas de paramètres OpenAI/Mistral, historique, outils, images, instruction système ou appel bêta. Réutilise les bornes, délais, annulation et refus de proxy/redirection/retry existants.
- `core/providers/src/anthropic.rs` : machine d'état Messages API indépendante, alimentée par le lecteur SSE borné existant (type JSON, pas interprétation du champ event). Exige message_start assistant, blocs text indexés séquentiellement, deltas text_delta, fermeture des blocs et raison d'arrêt reconnue suivie de message_stop. Ping accepté ; end_turn/stop_sequence terminent, max_tokens indique limite avec texte partiel conservé. Erreur serveur générique, événement inconnu, outils, raisonnement, incohérence d'index ou flux tronqué refusés. Aucun événement d'outil exécuté ni diagnostic privé affiché.
- `core/security/src/lib.rs` et `core/bridge/src/bin/cloud.rs` : identité Anthropic distincte ; enveloppe JSON provider=anthropic existante étendue par enum, consentement et données validés avant accès au coffre. L'ancien format sans fournisseur reste OpenAI exclusivement. La clé n'est pas retournée à Dart.
- `apps/flutter/lib/features/chat/provider_picker.dart`, `cloud_consent_dialog.dart` et `features/credentials/credential_settings_page.dart` : sélection et libellés de destination/clé/suppression spécifiques EN/FR. Changement de fournisseur efface modèle, clé saisie et option coffre. L'identité anthropic:modèle est conservée dans la provenance des tours, sans preuve de facturation.

## Validation

Sept tests nouveaux : cinq dans `core/providers/src/openai/tests/anthropic.rs` (HTTP loopback réel, authentification/version/corps, flux incomplet ou désordonné, outils/raisonnement/erreur, limite, préfixes croisés et Local) ; un dans `core/bridge/tests/credentials.rs` (consentement et fournisseur avant accès au coffre) ; un widget dans `apps/flutter/test/cloud_consent_test.dart`. Le test Secret Service isolé existant couvre désormais trois comptes et leur séparation. Aucune clé réelle, aucun appel public ni frais. Les tests existants et la CI restent obligatoires ; pas de nouvelle dépendance. Les runs [push 47508357749](https://github.com/CorvusSoftware/CorvusLLM/actions/runs/47508357749) et [PR 47508373739](https://github.com/CorvusSoftware/CorvusLLM/actions/runs/47508373739) sur 75eacfb sont entièrement verts. Revue indépendante non confirmée.

## Limites

Support texte uniquement, pas de raisonnement étendu, citations structurées, outils, images, cache, fichiers, comptage des tokens d'entrée, coûts, workspace explicite ou multi-tour. Le choix du modèle est manuel, sans découverte ni preuve de compatibilité publique. Une erreur de flux est conservatrice et peut refuser un nouveau type d'événement légitime. Les politiques de rétention du fournisseur s'appliquent. Coffre Linux et packaging mobile restent limités comme auparavant. Suite : Gemini, puis DeepSeek, xAI et OpenRouter ; catalogue distant, budgets et Auto avant les usages autonomes.

Le premier run 47508287394 valide le verrou Cargo et la taille des sources, puis signale des écarts rustfmt. Les diffs exacts de rustfmt sont repris ; les deux runs finaux sont verts.

Le [profil Google Gemini](GEMINI_PROVIDER.md) en revue utilise un parseur GenerateContent distinct.
