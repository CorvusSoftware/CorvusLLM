# Vérification native des modèles GGUF enregistrés

Incrément en revue. Le service Rust `core/bridge/src/model_probe.rs` exerce le véritable adaptateur natif sur une inscription locale du catalogue persistant. Il ne valide pas les modèles distants et ne déclenche aucun réseau. Il ne modifie ni la préférence SQLite ni les processus de chat existants.

## Contrat
- `verify_registered_local` recherche un identifiant exact dans CatalogStore, refuse les modèles distants, restaure l'inscription dans un catalogue éphémère avec contrôle SHA-256, permissions, taille et en-tête des poids. Aucun chemin arbitraire fourni par le contenu d'une conversation.
- Un routage provisoire strictement local, non exposé aux consommateurs, permet un essai synthétique via PreparedLocal : prompt fixe « Once upon a time », contexte demandé 512 tokens, 8 nouveaux tokens au maximum et deux threads CPU. La réponse doit contenir du texte non blanc et se terminer correctement ou atteindre la limite de sortie. Aucun message, mémoire, fichier utilisateur ou clé API n'est utilisé.
- Le contexte natif doit effectivement allouer au moins le contexte demandé (contrôle dans `inference/llama_cpp/src/decode.cpp`). Le résultat prouve seulement une courte génération dans cette configuration, pas la longueur maximale entraînée, les performances, le format de chat, la vision ou les outils.
- Après réussite, VerifiedLocal expose le modèle Device/Text et la correspondance locale, à utiliser sous la responsabilité d'un runtime de confiance. La disponibilité reste éphémère ; la préférence et l'inscription n'impliquent jamais de consentement. Le service doit revalider à l'utilisation et garder le fichier stable. Les erreurs ne produisent aucune disponibilité.
- `core/bridge/src/bin/probe.rs` : processus Linux option native, trois arguments de confiance (base .sqlite3, répertoire géré, identifiant exact), sortie JSON v1 avec résultat ou erreur structurée, sans prompt ni texte généré. Un succès indique model, context_tokens, capability=text et location=device. Erreurs invalid, storage, not_found, not_local, integrity, native. Le code de sortie signale une erreur d'écriture du protocole ; lire ok pour le résultat métier.

## Configuration et tests
Après construction de la bibliothèque native comme décrit dans [Pont Rust/C++](GGUF_RUST_BRIDGE.md), définir CORVUS_LLAMA_LIB_DIR, LD_LIBRARY_PATH et CORVUS_TEST_GGUF pour le test natif. Commandes prévues :
```sh
cargo build --locked -p corvus-bridge --features native --bin corvus-probe
cargo test --locked -p corvus-bridge --features native --test model_probe -- --test-threads=1
```
La CI exécute ces tests sur la fixture GGUF déjà épinglée. Quatre tests dans `core/bridge/tests/model_probe.rs` : compatibilité réelle et routage Local, refus distant/absent, fichier au digest correct mais non chargeable, permissions/fichier absent. Ils vérifient également le processus réel et l'absence de persistance d'un statut de disponibilité. Cargo.lock généré par Cargo dans le run 47450009638, repris depuis ses logs ; écarts rustfmt appliqués et vérifications locked restaurées. La validation finale et la revue indépendante restent à confirmer.

## Limites
L'essai charge le modèle et peut consommer beaucoup de mémoire ou durer longtemps. Le processus doit être lancé par un parent de confiance, avec limite de ressources et arrêt forcé si nécessaire ; le service synchrone ne fournit pas de délai global ni d'annulation pendant le chargement. Pas de sandbox OS, audit du parseur natif, protection contre un fichier remplacé par le même UID, benchmark matériel, preuve d'absence réseau au niveau OS ni vérification de licence juridique. Ne pas traiter des poids non fiables hors isolation. Le texte de vérification n'est pas affiché. Cette vérification conservative peut refuser un modèle qui génère uniquement un arrêt ou des espaces pour le prompt fixe. Le choix de modèle Flutter et l'exécution réelle à partir de la sélection du catalogue restent à réaliser.
