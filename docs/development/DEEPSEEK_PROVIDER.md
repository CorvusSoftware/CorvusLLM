# Cinquième fournisseur : DeepSeek

Incrément fusionné (PR #20), prototype Linux. Sélection explicite dans Chat (FR/EN) et clé ponctuelle ou compte `deepseek` du coffre. Seul le message autorisé est transmis, sans historique. Changer de fournisseur efface modèle, clé saisie et choix du coffre. Aucun envoi en mode Local ni repli silencieux.

## Contrat
- Le profil DeepSeek est dans `core/providers/src/deepseek.rs` ; il partage le transport et le parseur Chat Completions avec les fournisseurs compatibles.
- `POST https://api.deepseek.com/chat/completions`, clé Bearer et identifiant de modèle explicite.
- Flux texte Chat Completions, `max_tokens` borné à 1 024, `thinking.type=disabled`.

## Validation et limites
Les tests utilisent des clés fictives : requête HTTP locale et refus sans consentement, résolution de la clé DeepSeek par le pont, dialogue Flutter et test d’isolation du coffre Linux. Pas d’appel authentifié à l’API publique, de frais, de catalogue, d’outils, de pièces jointes ni de packaging mobile validé ici.

[Documentation officielle DeepSeek](https://api-docs.deepseek.com/api/create-chat-completion/)
