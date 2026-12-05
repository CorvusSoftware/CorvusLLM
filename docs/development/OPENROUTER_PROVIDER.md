# Septième fournisseur : OpenRouter

Incrément fusionné ([PR #22](https://github.com/CorvusSoftware/CorvusLLM/pull/22)), prototype Linux. Chat propose OpenRouter en français et en anglais, avec une clé ponctuelle ou un compte `openrouter` distinct dans le coffre système. Le consentement indique que le message part vers openrouter.ai et vers le fournisseur qu’OpenRouter sélectionne. Seul le message autorisé est transmis, sans historique. Changer de fournisseur efface le modèle, la clé saisie et le choix du coffre. Aucun envoi en mode Local.

## Contrat

- Profil dans `core/providers/src/openrouter.rs`. Transport HTTPS et analyse Chat Completions partagés ; endpoint fixe `https://openrouter.ai/api/v1/chat/completions`, sans proxy, redirection ni nouvelle tentative du client.
- Identifiant manuel `éditeur/modèle`, sans variante à suffixe, preset ni modèle sous `openrouter/*`. Le préfixe désigne l’éditeur du modèle, pas le fournisseur d’inférence. Le catalogue et la compatibilité des modèles ne sont pas vérifiés ici.
- Flux texte, `max_completion_tokens` demandé à 1 024. La requête demande `allow_fallbacks: false`, `require_parameters: true` et `data_collection: "deny"`. OpenRouter choisit la destination amont selon ses règles ; ces options ne constituent ni un plafond de coût ni une garantie de rétention nulle.
- Une trame finale d’usage sans texte peut suivre la fin du texte, avant `[DONE]`. Les métriques ne sont pas exploitées. Une erreur SSE, y compris sur HTTP 200, échoue sans exposer le diagnostic brut du serveur.

## Validation et limites

La [CI de la PR #22](https://github.com/CorvusSoftware/CorvusLLM/actions/runs/47519334454) a validé le coffre isolé Linux, l’analyse Flutter et les tests de widgets.

Les tests utilisent des clés fictives : requête HTTP sur boucle locale, refus avant consentement et accès au coffre, contrôle du flux et des erreurs, test du coffre Linux et dialogue Flutter. Aucun appel authentifié à l’API publique, aucun frais, pas de découverte des modèles, pas de pièces jointes, pas d’outils ni de packaging mobile validé ici.

Références : [Chat Completions](https://openrouter.ai/docs/api/api-reference/chat/create-a-chat-completion), [routage amont](https://openrouter.ai/docs/guides/routing/provider-selection) et [flux SSE](https://openrouter.ai/docs/api_reference/streaming).
