# Fournisseur xAI

Prototype Cloud texte, avec sélection explicite dans Flutter (FR/EN). Seul le message autorisé est transmis, sans historique. La clé ponctuelle ou celle du coffre Linux est propre au fournisseur. Aucun envoi en mode Local, aucun repli vers un autre fournisseur par CorvusLLM.

## Contrat
- `POST https://api.x.ai/v1/chat/completions`, clé Bearer, identifiant de modèle explicite.
- Flux Chat Completions, `max_completion_tokens` demandé à 1 024. Ce paramètre borne la sortie visible, pas les tokens de raisonnement du fournisseur.

## Validation
- `xai_sends_one_bounded_request_to_its_fixed_destination` contrôle la destination, le refus sans consentement, le corps et le flux attendus sur HTTP local.
- Le test Flutter du consentement xAI et le test Linux du coffre vérifient le parcours et l’isolation de la clé.

## Limites
Les preuves de cette tranche sont des tests automatisés avec clés fictives, pas des essais sur l’API publique. Pas de catalogue dynamique, d’outils, de pièces jointes, de budgets de compte ni de packaging mobile validé ici.

[Spécification officielle xAI](https://api.x.ai/api-docs/openapi.json)
