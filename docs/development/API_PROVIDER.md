# Premier fournisseur API Rust

PR en préparation : adaptateur texte Chat Completions sur HTTPS (endpoint fixe api.openai.com/v1/chat/completions). Aucun compte ni appel payant utilisé par les tests. Le module n'est pas encore relié à Flutter.

## Contrat et sécurité

`core/providers/src/openai/request.rs` construit un PreparedRequest à partir du tour actif et de son identité opaque Generation. Le mode Local, un modèle non distant ou l'absence de consentement exact sont rejetés avant préparation. Le modèle sélectionné doit être préfixé openai: et la capacité requise doit être texte seulement. Le caller fiable doit fournir l'autorisation de transfert pour cette requête et ce message ; pas de consentement durable ni d'autorisation d'historique implicite. La requête ne contient que le dernier message utilisateur approuvé (pas de mémoire/historique). Une génération ne peut être exécutée qu'une fois ; le signal d'arrêt est vérifié avant l'envoi et entre les lectures. Pas de fallback ni retry.

`core/providers/src/openai/transport.rs` utilise reqwest 0.12.28 (MIT/Apache-2.0) avec rustls et serde_json (MIT/Apache-2.0), fonctionnalités minimales. Aucun proxy système, redirection ou retry. La clé est fournie à l'exécution, pas stockée dans la conversation ni affichée dans les erreurs. Aucun endpoint arbitraire en production. La méthode interne à destination paramétrable est utilisée uniquement pour l'endpoint fixe et les fixtures de test. L'audit complet des dépendances transitives et la gestion sécurisée des clés par l'application restent nécessaires.

Le POST demande stream=true, store=false, n=1 et max_completion_tokens=1024. Ce plafond initial n'est ni un budget financier ni une preuve de comptage du contexte. store=false ne constitue pas une garantie de non-rétention par le fournisseur. Les erreurs HTTP conservent uniquement le code ; le contenu fournisseur n'est pas journalisé.

`core/providers/src/sse.rs` limite une ligne et un événement à 64 KiB, le flux brut à 4 MiB. `core/providers/src/openai/protocol.rs` accepte les fragments texte Unicode SSE (LF/CRLF), refuse les réponses malformées, choix multiples, outils et types non pris en charge ; exige finish_reason=stop suivi de [DONE]. EOF prématuré, longueur maximale ou erreur préservent les fragments déjà acceptés et terminent le tour en erreur. Une limite de 30 secondes est configurée pour les opérations HTTP bloquantes, un délai de flux de 120 secondes vérifié entre lectures ; le signal ne peut pas interrompre instantanément une opération bloquante ni annuler des données déjà envoyées. Le runtime devra exécuter hors thread UI et sérialiser les événements. En cas d'annulation, l'état Cancelled est appliqué par le propriétaire de la conversation.

## Validation

Tests de contrat et HTTP loopback dans `core/providers/src/openai/tests.rs` : consentement, identité active, requête réelle sur serveur de test, Unicode, EOF, HTTP 429, arrêt, double exécution et limites. Pas de clé réelle. La résolution initiale de Cargo.lock est effectuée par Cargo en CI et doit être récupérée exactement avant la validation locked ; resolver 3 respecte la MSRV au mieux. Une vérification de format et la CI Rust/Flutter existante restent obligatoires.

Références : [protocole Chat Completions](https://developers.openai.com/api/reference/resources/chat/subresources/completions/methods/create), [événements SSE](https://developers.openai.com/api/reference/resources/chat/subresources/completions/streaming-events/), [reqwest](https://docs.rs/reqwest/0.12.28/reqwest/).

## Suite

Faire valider la CI, revue sécurité et licences transitives. Ensuite : gestion de secrets, UI et pont Rust, autres endpoints compatibles avec politiques distinctes, historique opt-in, annulation asynchrone, budgets réels, GGUF. Aucun support de modèle spécifique, exécution mobile ou connexion API publique n'est encore démontré.
