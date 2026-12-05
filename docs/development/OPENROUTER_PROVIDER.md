# Fournisseur OpenRouter

Prototype Cloud texte, avec sélection explicite dans Flutter (FR/EN). Seul le message autorisé est transmis, sans historique. La clé ponctuelle ou celle du coffre Linux est propre au fournisseur. Aucun envoi en mode Local, aucun repli vers un autre fournisseur par CorvusLLM.

## Contrat
- `POST https://openrouter.ai/api/v1/chat/completions`, clé Bearer, modèle concret `éditeur/modèle`. Les routeurs automatiques et les variantes à suffixe sont refusés.
- Flux Chat Completions, `max_completion_tokens` demandé à 1 024. OpenRouter choisit le fournisseur amont : l’écran de consentement l’indique.
- La requête demande `allow_fallbacks=false`, `data_collection=deny` et `require_parameters=true`. Ces filtres peuvent rendre des modèles indisponibles et ne garantissent pas une rétention nulle.

## Validation
- `openrouter_sends_one_bounded_request_without_provider_fallback` contrôle la destination, le consentement, le flux et les paramètres de routage sur HTTP local.
- `openrouter_accepts_usage_tail_but_does_not_hide_midstream_error` distingue les métadonnées de fin d’une erreur de flux.
- Les tests du pont et Flutter refusent les routes automatiques ou identifiants invalides ; le test Linux du coffre vérifie l’isolation de la clé.

## Limites
Les preuves de cette tranche sont des tests automatisés avec clés fictives, pas des essais sur l’API publique. Pas de catalogue dynamique, d’outils, de pièces jointes, de budgets de compte ni de packaging mobile validé ici.

[Documentation officielle OpenRouter](https://openrouter.ai/docs/api/api-reference/chat/send-chat-completion-request)
