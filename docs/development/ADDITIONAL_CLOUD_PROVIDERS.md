# DeepSeek, xAI et OpenRouter

Ces trois fournisseurs utilisent le flux texte Chat Completions existant. L'application n'envoie que le message en cours, après autorisation explicite. Le mode Local n'effectue aucune requête cloud. Chaque clé, ponctuelle ou dans le coffre système Linux, est associée à un seul fournisseur. Aucun secret ni contenu des erreurs distantes n'est affiché.

| Fournisseur | Endpoint HTTPS | Particularités |
| --- | --- | --- |
| [DeepSeek](https://api-docs.deepseek.com/api/create-chat-completion/) | `api.deepseek.com/chat/completions` | `max_tokens` borné à 1 024, mode thinking désactivé |
| [xAI](https://api.x.ai/api-docs/openapi.json) | `api.x.ai/v1/chat/completions` | `max_completion_tokens` borné à 1 024 |
| [OpenRouter](https://openrouter.ai/docs/api/api-reference/chat/send-chat-completion-request) | `openrouter.ai/api/v1/chat/completions` | Modèle explicite `éditeur/modèle`, sans routeur automatique ni suffixe de variante. L'intermédiaire choisit le fournisseur amont ; la demande refuse les fallbacks et les fournisseurs déclarés collecteurs de données. Le plafond demandé est de 1 024 tokens. |

Le routage OpenRouter reste celui de l'intermédiaire, pas un envoi direct au créateur du modèle ni une garantie de rétention nulle. L'interface l'indique au moment du consentement. Les options de filtrage peuvent rendre certains modèles indisponibles. L'application n'active ni outils, ni recherche, ni pièces jointes, ni repli silencieux.

Les tests utilisent des requêtes de boucle locale et des clés fictives, et couvrent les destinations, le consentement, le format des modèles, le flux et la séparation des clés du coffre. Aucun appel vers les trois API publiques ni test facturé n'est effectué. La compatibilité avec un modèle réel, les tarifs et les quotas ne sont pas validés. Le catalogue distant, les limites de coût et le mode Auto restent hors périmètre.
