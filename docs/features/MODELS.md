# Modèles, fournisseurs et routage

## Catalogue
GGUF via llama.cpp : modèles compatibles selon architecture, quantification, tokenizer, contexte et backend. Import local et téléchargement de sources autorisées, checksum, licence, taille, progression et annulation. Aucun poids dans Git. Mesurer RAM/VRAM, tokens/s, chauffe, batterie et contexte. Ne pas déduire la compatibilité du seul suffixe .gguf.

API : adaptateurs distincts pour OpenAI, Anthropic, Google Gemini, Mistral, DeepSeek, xAI, OpenRouter ; endpoints compatibles OpenAI, Ollama, LM Studio, llama-server et vLLM selon contrats réellement testés. Un endpoint sur LAN n'est pas équivalent à une inférence dans l'appareil. Clés sécurisées ; timeout, retry borné, rate limits, SSE, erreurs et usage normalisés. Modèles et prix proviennent de configuration vérifiée, pas de valeurs inventées.

## Routeur
Le [premier incrément Rust](../development/RUST_FOUNDATION.md) introduit une politique de sélection pure et déterministe ; budgets, scoring avancé, transport et exécution des modèles restent à développer.
Modes Local (appareil uniquement, réseau IA interdit), Cloud (fournisseurs autorisés), Auto (politique explicite), choix manuel. Profils facultatifs rapide, économique, raisonnement approfondi. Filtrer d'abord permissions et capacités (texte, vision, outils, contexte), puis disponibilité, ressources, latence, qualité évaluée et budget. L'interface indique modèle sélectionné, lieu et motif ; permettre override. Un profil de raisonnement ne garantit aucune capacité qu'un modèle ne possède pas.

Fallback uniquement vers modèles autorisés, compatible avec confidentialité et budget ; pas d'envoi de mémoire locale vers le cloud sans accord. Pas de retry de tool call non idempotent sans contrôle. Tester erreurs, annulation, capacité manquante, budget, modèles indisponibles et fuite réseau. Le [premier adaptateur API](../development/API_PROVIDER.md) est fusionné (tests loopback). Le [moteur natif GGUF](../development/GGUF_NATIVE.md) est fusionné ; le [pont Rust/C++](../development/GGUF_RUST_BRIDGE.md) est fusionné ; la [liaison Flutter locale](../development/FLUTTER_LOCAL_CHAT.md) est fusionnée ; aucun support utilisateur de modèles réels via l'interface n'est encore validé.

La liaison locale est fusionnée (PR #7). La [liaison API Flutter](../development/FLUTTER_API_CHAT.md) propose un choix Local/Cloud et un identifiant fournisseur saisi par l'utilisateur, sans catalogue confirmé ni persistance de clé. Le mode Auto reste à intégrer.

Le [catalogue partagé et import GGUF](../development/MODEL_CATALOG.md) fusionné distingue enregistrement et vérification, avec identifiants par checksum ou fournisseur, copie locale contrôlée et consentement inchangé. La [persistance du catalogue](../development/CATALOG_PERSISTENCE.md) fusionnée conserve les inscriptions et une préférence, jamais la disponibilité ni le consentement. La [vérification native](../development/GGUF_COMPATIBILITY.md) fusionnée effectue un essai local réel avant de retourner une disponibilité éphémère. Le [gestionnaire Flutter](../development/FLUTTER_MODEL_MANAGER.md) fusionné importe et sélectionne les GGUF et revalide avant chaque génération. Le [coffre système](../development/SYSTEM_CREDENTIAL_VAULT.md) en revue permet la clé OpenAI Linux avec consentement par message inchangé. Catalogue distant, téléchargement, Auto, autres fournisseurs et autres coffres restent ouverts.

Le [coffre Linux](../development/SYSTEM_CREDENTIAL_VAULT.md) est fusionné PR #15. Le [fournisseur Mistral AI](../development/MISTRAL_PROVIDER.md) en revue partage le streaming borné avec OpenAI, mais sépare les identités, la requête et les clés. Aucun catalogue Mistral persistant ni capacités vérifiées par découverte à ce stade.

[Mistral AI](../development/MISTRAL_PROVIDER.md) est fusionné PR #16. [Anthropic Claude](../development/ANTHROPIC_PROVIDER.md) fusionné ajoute la Messages API native, avec clé et destination séparées et parseur de texte strict. Les modèles distants restent saisis manuellement.

[Google Gemini](../development/GEMINI_PROVIDER.md) en revue ajoute la GenerateContent API native, avec validation du nom dans le chemin et compte de coffre séparé. Aucun modèle distant préconfiguré.
