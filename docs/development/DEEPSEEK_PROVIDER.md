# Fournisseur DeepSeek

Prototype Cloud texte, avec sélection explicite dans Flutter (FR/EN). Seul le message autorisé est transmis, sans historique. La clé ponctuelle ou celle du coffre Linux est propre au fournisseur. Aucun envoi en mode Local, aucun repli vers un autre fournisseur par CorvusLLM.

## Contrat
- `POST https://api.deepseek.com/chat/completions`, clé Bearer, identifiant de modèle explicite.
- Flux Chat Completions, `max_tokens` à 1 024, `thinking.type=disabled`.

## Validation
- `deepseek_sends_one_bounded_request_without_thinking` contrôle la destination, le refus sans consentement, le corps et le flux attendus sur HTTP local.
- Le test Flutter du consentement DeepSeek et le test Linux du coffre vérifient le parcours et l’isolation de la clé.

## Limites
Les preuves de cette tranche sont des tests automatisés avec clés fictives, pas des essais sur l’API publique. Pas de catalogue dynamique, d’outils, de pièces jointes, de budgets de compte ni de packaging mobile validé ici.

[Documentation officielle DeepSeek](https://api-docs.deepseek.com/api/create-chat-completion/)
