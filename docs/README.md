# Documentation CorvusLLM

État : fondation Rust et interface Flutter fusionnées ; moteur de conversation fusionné ; premier adaptateur API fusionné ; moteur natif GGUF fusionné ; pont Rust/C++ fusionné ; liaison Flutter locale fusionnée ; liaison API Flutter fusionnée ; stockage SQLite fusionné ; historique Flutter fusionné ; catalogue partagé et import GGUF fusionnés ; persistance du catalogue fusionnée ; vérification native GGUF fusionnée ; gestionnaire de modèles Flutter fusionné ; coffre système des clés fusionné ; Mistral AI en revue. Ce répertoire est la source de vérité documentaire ; les manifests et le code restent les preuves de l'état réel.

## Index
- [Vision et expérience utilisateur](product/VISION.md)
- [Internationalisation](product/LOCALIZATION.md)
- [Architecture et contrats](architecture/ARCHITECTURE.md)
- [Langages et stack](architecture/STACK.md)
- [Arborescence et frontières](architecture/REPOSITORY.md)
- [Décision initiale](architecture/decisions/0001-local-first-polyglot.md)
- [Chat, Companion et Work](features/EXPERIENCES.md)
- [Modèles GGUF, API et routeur](features/MODELS.md)
- [Sécurité et confidentialité](security/SECURITY.md)
- [Guide de développement](development/DEVELOPMENT.md)
- [Première tranche Rust](development/RUST_FOUNDATION.md)
- [Première interface Flutter](development/FLUTTER_SHELL.md)
- [Moteur de conversation Rust](development/CHAT_STREAM.md)
- [Premier fournisseur API](development/API_PROVIDER.md)
- [Moteur natif GGUF](development/GGUF_NATIVE.md)
- [Pont Rust/C++ GGUF](development/GGUF_RUST_BRIDGE.md)
- [Liaison Flutter locale](development/FLUTTER_LOCAL_CHAT.md)
- [Liaison API Flutter](development/FLUTTER_API_CHAT.md)
- [Persistance SQLite](development/SQLITE_HISTORY.md)
- [Historique Flutter](development/FLUTTER_HISTORY.md)
- [Catalogue et import GGUF](development/MODEL_CATALOG.md)
- [Persistance du catalogue](development/CATALOG_PERSISTENCE.md)
- [Vérification native GGUF](development/GGUF_COMPATIBILITY.md)
- [Gestionnaire de modèles Flutter](development/FLUTTER_MODEL_MANAGER.md)
- [Coffre système des clés](development/SYSTEM_CREDENTIAL_VAULT.md)
- [Fournisseur Mistral AI](development/MISTRAL_PROVIDER.md)
- [Décision coffre système](architecture/decisions/0003-system-credential-vault.md)
- [Décision pont local](architecture/decisions/0002-local-process-bridge.md)
- [Qualité, refactorisation et tests](development/QUALITY.md)
- [Déploiement et exploitation](operations/DEPLOYMENT.md)
- [Licence et composants tiers](legal/LICENSING.md)
- [Feuille de route](roadmap/ROADMAP.md)

Documentation initiale en français ; identifiants techniques en anglais. Conserver un index unique et des liens relatifs valides. Une fonctionnalité prévue n'est pas une fonctionnalité disponible. Les changements de contrat, décisions, commandes vérifiées et limites doivent être documentés dans la section appropriée.
