# Quatrième fournisseur : Google Gemini

Incrément en revue, prototype Linux. Chat propose Google Gemini dans le dialogue de consentement Cloud. L'utilisateur fournit un identifiant de modèle nu (sans models/) et une clé API Google AI Studio, ou choisit le compte gemini du coffre système. Changer de fournisseur efface modèle, clé et choix de coffre. Aucun envoi de l'historique, fallback, découverte de modèles ou sélection automatique.

## Contrats

Source officielle : [GenerateContent](https://ai.google.dev/api/generate-content), consultée le 2026-12-05, redirige vers la référence Google AI Studio. L'adaptateur utilise l'API native v1beta streamGenerateContent, pas le protocole compatible OpenAI. Le choix du modèle est manuel, sans garantie de disponibilité publique.

- `core/providers/src/openai/request.rs` : PreparedRequest::new_gemini exige Remote, consentement exact, capacité Text et préfixe gemini:. L'URL est construite sur le seul hôte generativelanguage.googleapis.com, chemin /v1beta/models/{id}:streamGenerateContent et query fixe alt=sse. Identifiant ASCII de 1 à 128 octets, commence par lettre/chiffre, contient seulement alphanumériques, tiret, soulignement ou point. Pas de colon, slash, pourcentage, URL libre ou opération personnalisée. Le même contrôle Rust est appliqué avant résolution du coffre dans cloud.rs.
- `core/providers/src/openai/transport.rs` : x-goog-api-key marqué sensible, jamais en query ; corps contents user/parts/text, generationConfig candidateCount=1, maxOutputTokens=1024, sans outils ni historique. Les délais, bornes SSE, interdiction de proxy, redirection et retry restent partagés.
- `core/providers/src/gemini.rs` : parseur natif des candidats SSE. Accepte un seul candidat, index 0 ou absent, rôle model ou absent, parties text uniquement, métadonnées d'usage ignorées. Valide les parties et la raison d'arrêt avant émission du frame. Refuse blocage, outil, image, partie thought=true, index incorrect ou candidat multiple. Une signature de pensée textuelle peut être ignorée mais jamais conservée ni rejouée. STOP termine, MAX_TOKENS conserve texte partiel et signale limite, fin de flux sans raison explicite échoue. Erreur serveur générique. Aucun changement de politique de filtrage du fournisseur.
- `core/security/src/lib.rs`, `core/bridge/src/bin/cloud.rs` : compte gemini distinct, routage explicite, aucun secret exposé à Flutter ou enregistré dans SQLite. Le format historique sans provider reste OpenAI.
- `apps/flutter/lib/features/chat/` et `features/credentials/` : libellés EN/FR, destination Google précise, validation du modèle avant confirmation et démarrage du worker, clé séparée. Provenance gemini:modèle. Les futurs runtimes Companion et Work réutiliseront le moteur ; ils ne sont pas encore reliés.

## Validation et limites

Sept nouveaux tests : cinq tests de contrat HTTP/streaming/refus dans `core/providers/src/openai/tests/gemini.rs`, un test de validation avant accès coffre dans `core/bridge/tests/credentials/gemini.rs`, un widget dans `apps/flutter/test/gemini_consent_test.dart`. Le test système existant est isolé dans `core/bridge/tests/credentials/system_vault.rs`, conserve le nom exact de l'entrée CI et vérifie quatre comptes et leurs suppressions indépendantes. Les tests existants restent obligatoires ; aucune dépendance nouvelle. CI finale et revue indépendante à confirmer.

Texte seul, pas de Vertex AI, OAuth, fichiers, cache, images, streaming audio, outils, grounding, résumés de pensées ou contexte multi-tour. Les modèles qui renvoient des événements non pris en charge sont refusés ; aucune promesse sur les modèles actuels, coûts ou comptage des tokens. Les métadonnées d'usage ne sont pas exploitées. Pas de test API public, pas de clé réelle ni de frais. La politique de données Google s'applique. Coffre Linux et packaging mobile restent limités. Suite : DeepSeek, xAI, OpenRouter, puis catalogue distant, budgets et Auto.

Le premier run 47509261438 valide Cargo.lock et la taille des sources, puis signale des écarts rustfmt. Les diffs exacts de rustfmt sont repris ; nouvelle CI à confirmer.
