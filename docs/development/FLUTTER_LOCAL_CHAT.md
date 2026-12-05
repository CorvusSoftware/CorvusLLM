# Première liaison Flutter → Rust → GGUF

Incrément fusionné (PR #7), prototype de développement Linux uniquement. Le chemin local utilise un exécutable Rust, non un serveur HTTP ni un appel cloud. Le routeur Rust reste la source de vérité ; chaque processus exécute un tour en mode Local, avec un seul modèle gguf:configured, sans historique transmis ni chat template. Les tours visibles dans Flutter ne sont pas persistés.

## Contrat et configuration

- `core/bridge/src/main.rs` : exécutable corvus-local, compilé avec la feature native. Un argument : chemin absolu du modèle GGUF de confiance ; le prompt UTF-8 arrive via stdin, terminé par EOF (64 KiB maximum). Aucun prompt ni clé en argv, pas de shell.
- `core/bridge/src/lib.rs` : JSON Lines v1, delta avec text UTF-8, puis exactement un terminal done, limit ou error ; stdout dédié au protocole, une ligne flushée par événement. Erreurs génériques, aucun texte interne ni chemin affiché. Limites initiales 512 tokens de contexte, 64 tokens générés, 2 threads ; ne pas confondre avec mémoire RAM ou capacité réelle du modèle.
- `apps/flutter/lib/features/chat/local_process.dart` : uniquement Linux et configuration explicite par environnement ; runner, modèle et bibliothèque doivent être des fichiers de confiance, chemins absolus ; pas d'héritage des variables d'environnement, sauf LD_LIBRARY_PATH explicitement défini. Entrée et sortie bornées, décodage UTF-8, ordre des événements, fin et exit code contrôlés. Écriture stdin flushée avant EOF. Arrêt sur annulation par SIGKILL du processus enfant ; la Future d'annulation attend le nettoyage du worker, délai de 120 s ; les fragments déjà affichés restent visibles. Pas de garantie de sandbox OS, de protection contre un fichier remplacé ou de nettoyage en cas de crash brutal du parent.
- `chat_session.dart` : état de présentation et abonnement aux événements, rejet des événements périmés, annulation et reset. L'écran garde sa navigation minimaliste ; bouton envoyer/arrêter partagé, historique et messages d'état localisés en/fr. Le mode cloud n'est pas exposé, et l'envoi reste désactivé sans configuration. Companion et Work inchangés.

## Commandes

Construire la bibliothèque partagée comme dans [Pont Rust/C++](GGUF_RUST_BRIDGE.md). Depuis la racine :

```sh
export CORVUS_LLAMA_LIB_DIR=/absolute/path/to/build
export LD_LIBRARY_PATH="$CORVUS_LLAMA_LIB_DIR"
cargo build --locked -p corvus-bridge --features native --bin corvus-local
export CORVUS_LOCAL_RUNNER="$PWD/target/debug/corvus-local"
export CORVUS_LOCAL_MODEL=/absolute/path/to/trusted.gguf
cd apps/flutter
flutter pub get
flutter gen-l10n
CORVUS_REQUIRE_LOCAL_TEST=1 flutter test --no-pub
```

Les chemins absolus ci-dessus sont des paramètres. Les plateformes Flutter natives n'ont pas encore été générées ; cette étape ne livre pas un exécutable Flutter empaqueté. En CI, le test Flutter lance le binaire Rust réel sur la fixture vérifiée de llama.cpp. Les tests de widgets injectent un flux contrôlé, uniquement pour vérifier l'affichage/arrêt/reset, et ne sont pas des réponses IA réelles. Deux tests Rust du protocole, deux tests de widgets et trois tests Dart du transport dont deux sur le véritable GGUF (génération et annulation suivie d'un nouveau worker). Le test réel exige la configuration dans la CI ; sans configuration locale, il est explicitement ignoré comme preuve de runtime.

## Limites

Choix transitoire de transport local : [ADR](../architecture/decisions/0002-local-process-bridge.md). Cargo.lock généré par Cargo dans le run 47368751431, récupéré à l'identique ; écart rustfmt corrigé, CI locked restaurée. Revue sécurité et CI finale à confirmer. Pas encore d'API reliée à l'interface, pas d'import de modèles, de SQLite, de clés sécurisées, de packaging Linux, de FFI mobile, de GPU, de contexte multi-tour ou d'isolation OS. Ne pas annoncer une application distribuable avant les preuves correspondantes.

## Diagnostic CI
Les runs [push 47369285084](https://github.com/CorvusSoftware/CorvusLLM/actions/runs/47369285084) et [PR 47369299502](https://github.com/CorvusSoftware/CorvusLLM/actions/runs/47369299502) sur 0e7ff65 ont validé Rust, CTest, pont Rust/C++, compilation du processus, analyse Dart, trois tests du transport (dont génération et annulation GGUF réelles) et cinq tests du shell. Deux tests de widgets de chat expirent après dix minutes. L'attente de StreamController.close() dans la zone FakeAsync après annulation est l'hypothèse commune ; fermer sans attente bloquante, démonter le widget et pomper les microtâches. Toutes les assertions sont conservées ; timeout des deux tests réduit à 30 secondes pour signaler rapidement une régression. La nouvelle CI doit confirmer le diagnostic.

## Preuves et évolution
Les runs [push 47374003277](https://github.com/CorvusSoftware/CorvusLLM/actions/runs/47374003277) et [PR 47374017200](https://github.com/CorvusSoftware/CorvusLLM/actions/runs/47374017200) sont verts sur 24e24b4. Les deux tests de widgets ont été corrigés sans retirer leurs assertions ; génération GGUF et annulation réelles réussies. Le [pont API Flutter](FLUTTER_API_CHAT.md) réutilise le transport et reste en revue. Les limitations mobiles et de sécurité restent ouvertes.

Le [gestionnaire de modèles](FLUTTER_MODEL_MANAGER.md) en revue ajoute une sélection enregistrée avec revalidation et identifiant exact ; le chemin historique reste un mode de développement.
