# Architecture cible

Architecture cible ; les contrats de modèle et le routeur pur sont introduits dans le workspace Rust initial. Le module chat introduit une machine d'état de conversation et un contrat de flux interne ; le premier adaptateur HTTPS/SSE dans core/providers est fusionné ; la bibliothèque native GGUF et son ABI C sont fusionnées ; le [pont Rust/C++](../development/GGUF_RUST_BRIDGE.md) est fusionné ; un [pont local Flutter](../development/FLUTTER_LOCAL_CHAT.md) par processus est fusionné pour Linux ; [liaison API Flutter](../development/FLUTTER_API_CHAT.md) fusionnée ; [stockage SQLite](../development/SQLITE_HISTORY.md) fusionné ; [historique Flutter](../development/FLUTTER_HISTORY.md) fusionné ; [catalogue partagé](../development/MODEL_CATALOG.md) fusionné ; [persistance du catalogue](../development/CATALOG_PERSISTENCE.md) fusionnée ; [vérification native GGUF](../development/GGUF_COMPATIBILITY.md) fusionnée ; [gestionnaire Flutter](../development/FLUTTER_MODEL_MANAGER.md) en revue. Voir [GGUF natif](../development/GGUF_NATIVE.md). Les autres modules restent prévus. Voir [fournisseur API](../development/API_PROVIDER.md). Voir [Moteur de conversation](../development/CHAT_STREAM.md). Domaine Rust indépendant de Flutter, des fournisseurs et du stockage concret. Voir [Première tranche Rust](../development/RUST_FOUNDATION.md).

```text
Flutter UI (Chat / Companion / Work)
        |
        | processus local (prototype Linux), FFI ou HTTP/SSE (cibles)
        v
Rust application services --> domain contracts
        |                         ^
        v                         |
router / orchestration --> ports (inference, tools, storage)
        |                         |
        +--> adapters GGUF / API / MCP / database
        |
        +--> runtime permanent optionnel (scheduler / sandbox)
```

## Frontières et contrats à formaliser
- Messages typés, rôle, pièces jointes, capacités, provenance, usage et erreurs structurées. Flux asynchrone d'événements : début, delta, outil, usage, fin ou erreur ; annulation propagée et backpressure. Versionner contrat et fixture avant de l'exposer.
- Routeur : reçoit politique de confidentialité, capacités requises, budget, disponibilité et préférences ; retourne modèle, fournisseur, lieu et motif. Autorisation réseau avant exécution ; pas de fallback implicite vers cloud.
- Mémoire : persistance séparée du contexte immédiat, provenance, portée utilisateur/projet/agent, rétention, export et suppression. RAG facultatif avec isolation des espaces.
- Agents : état de mission durable, transitions explicites, lease, retry borné, idempotence, journal des actions, approbation et arrêt. Companion utilise runtime permanent si configuré, Work exécute missions bornées. Pas de scheduler dupliqué dans l'UI.
- Outils : adaptateurs MCP et outils natifs derrière port de permissions ; sorties non fiables, délais et quotas. Séparer lecture et écriture.
- Données : SQLite local ; PostgreSQL serveur uniquement si nécessaire, migrations versionnées et sauvegardes. Aucun secret brut en base de conversation.
- C ABI : handles opaques, buffers avec longueur et ownership explicite, libération documentée, pas de fuite d'exception ; tests ABI et concurrence.
- UI : rendu/état de présentation uniquement. API/FFI partagent les mêmes contrats métier ; état d'erreur et capacités exposés à l'utilisateur.

Les noms de types, fichiers source et protocoles précis seront établis dans le code et documentés au fur et à mesure ; ne pas les présenter comme existants.

Le catalogue partagé se situe en amont du routeur, sans dépendance de production vers le routeur ou les adapters. La vérification de capacité appartient aux adapters et le runtime doit contrôler l'autorisation à l'exécution. Chat, Companion et Work réutiliseront ce même registre.

Le [coffre système](../development/SYSTEM_CREDENTIAL_VAULT.md) en revue introduit CredentialVault dans core/security ; le processus cloud résout le secret après validation de l'enveloppe. Les UI n'ont pas de lecture de clé ni de permission persistée. Voir [ADR 0003](decisions/0003-system-credential-vault.md).

Le [coffre système](../development/SYSTEM_CREDENTIAL_VAULT.md) fusionné est étendu par le [profil Mistral AI](../development/MISTRAL_PROVIDER.md) en revue ; le transport Chat Completions partagé conserve un choix fermé de destination et de format, avec clés séparées.

Le [profil Anthropic](../development/ANTHROPIC_PROVIDER.md) en revue réutilise le transport HTTP et le lecteur SSE borné mais possède une machine d'état Messages API séparée du parseur Chat Completions.

Le [profil Gemini](../development/GEMINI_PROVIDER.md) en revue partage le transport et les bornes, mais utilise un parseur GenerateContent dédié, sans URL libre.
