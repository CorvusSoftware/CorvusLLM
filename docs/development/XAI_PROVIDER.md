# Sixième fournisseur : xAI

Incrément fusionné (PR #21), prototype Linux. Sélection explicite dans Chat (FR/EN) et clé ponctuelle ou compte `xai` du coffre. Seul le message autorisé est transmis, sans historique. Changer de fournisseur efface modèle, clé saisie et choix du coffre. Aucun envoi en mode Local ni repli silencieux.

## Contrat
- Profil dans `core/providers/src/xai.rs`, avec le transport et le parseur Chat Completions partagés.
- `POST https://api.x.ai/v1/chat/completions`, clé Bearer et identifiant de modèle explicite.
- Flux texte Chat Completions, `max_completion_tokens` demandé à 1 024. Il borne le texte visible, pas les tokens du raisonnement interne de xAI ; ce n’est pas un budget de coût. Le client ne réaffiche pas les champs de raisonnement.

## Validation et limites
Les tests utilisent des clés fictives : requête HTTP locale et refus sans consentement, flux sans exposition du raisonnement, résolution de la clé xAI par le pont, dialogue Flutter et test d’isolation du coffre Linux. Pas d’appel authentifié à l’API publique, de frais, de catalogue, d’outils, de pièces jointes ni de packaging mobile validé ici. OpenRouter reste un jalon distinct.

[Spécification officielle xAI](https://api.x.ai/api-docs/openapi.json)
