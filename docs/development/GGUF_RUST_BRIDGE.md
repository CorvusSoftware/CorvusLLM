# Pont Rust/C++ pour GGUF

Incrément fusionné (PR #6) : crate corvus-llama dans inference/llama_cpp/rust/, feature native opt-in. Linux uniquement pour cette première liaison. Le moteur Rust de conversation peut recevoir les fragments d'une complétion native sans réseau ; La [liaison Flutter locale](FLUTTER_LOCAL_CHAT.md) est en revue.

## Contrat et frontières

- LocalModel associe un identifiant gguf: au chemin absolu .gguf fourni par le catalogue de confiance. Ce n'est pas une procédure d'import sécurisée ; le fichier et son répertoire doivent être fiables et immuables pendant l'appel.
- PreparedLocal vérifie le tour actif exact, le lieu Device, le mode non Cloud, le modèle et les capacités texte, puis les limites de contexte, tokens et threads. Un seul message courant est transmis, sans historique ni chat template. La génération n'est réclamée qu'une fois ; pas de retry, fallback ni requête réseau.
- Le code Rust unsafe est confiné à src/ffi.rs. Les autres crates conservent l'interdiction workspace ; le crate applique deny(unsafe_code) et deny(unsafe_op_in_unsafe_fn), avec exception locale pour les pointeurs C. Contrat C ABI v1 vérifié au démarrage de l'appel, durée de vie synchrone, Mutex pour le callback d'émission, signal de stop thread-safe, catch_unwind pour ne pas propager de panic au C++. La sûreté dépend de la bibliothèque native de confiance qui ne conserve pas de pointeur après retour. Ne jamais charger une bibliothèque fournie par un utilisateur non fiable.
- Utf8Buffer réassemble les fragments incomplets, refuse les octets invalides, conserve uniquement la fin d'un caractère entre fragments réussis. Une fin incomplète en cas de succès natif est une erreur. Limite de sortie native et Chat Engine préservée.
- La fin native OK produit Finished ; une limite de sortie produit Failed(OutputLimit) avec fragments conservés ; les erreurs de chargement/contexte/décodage deviennent Failed(Transport) avec erreur LocalError spécifique ; aucun message de bibliothèque ou chemin privé n'est exposé par ces erreurs. L'annulation relève du propriétaire de la conversation et est coopérative ; le chargement n'est pas interruptible. Le sink doit sérialiser les événements et ne pas réentrer dans le moteur. Un sink en erreur est responsable de l'état de conversation.
- CMake conserve la bibliothèque statique par défaut et propose CORVUS_BUILD_SHARED=ON pour Linux. Le build Rust natif exige CORVUS_LLAMA_LIB_DIR et la bibliothèque libcorvus_llama.so ; pas de téléchargement ou recherche implicite.

## Validation

La CI compile la bibliothèque C++ partagée avec la fixture épinglée décrite dans [GGUF natif](GGUF_NATIVE.md), exécute CTest, puis :

```sh
export CORVUS_LLAMA_LIB_DIR=/absolute/path/to/build
export CORVUS_TEST_GGUF=/absolute/path/to/stories260K.gguf
export LD_LIBRARY_PATH="$CORVUS_LLAMA_LIB_DIR"
cargo clippy --locked -p corvus-llama --features native --all-targets -- -D warnings -D clippy::too_many_lines
cargo test --locked -p corvus-llama --features native -- --test-threads=1
```

Les chemins sont des paramètres, non des chemins prétendus existants. Trois tests UTF-8 indépendants du natif et sept tests d'intégration native (réponse GGUF réelle dans Conversation, politique, erreurs, annulation, double exécution, identité, panic). Les tests natifs sont sérialisés car le moteur C++ autorise une seule génération. Les tests de la workspace sans feature native restent indépendants de CMake. Cargo.lock a été généré par Cargo dans le run 47361347226 et repris exactement depuis sa sortie. Le run de bootstrap a volontairement échoué sur le verrou non versionné et signalé des écarts rustfmt ; les corrections sont appliquées et les checks locked restaurés. Les runs [push 47361499497](https://github.com/CorvusSoftware/CorvusLLM/actions/runs/47361499497) et [PR 47361536063](https://github.com/CorvusSoftware/CorvusLLM/actions/runs/47361536063) sont verts sur 4111c66 ; 36 tests Rust standard, 10 tests Rust avec feature native, 2 CTest et 5 Flutter. Revue indépendante non confirmée.

## Reste ouvert

Revue indépendante de la FFI, sanitizers/stress et isolation OS, import et provenance du modèle, contexte et mémoire réels, compatibilité Android/iOS, GPU, chat templates, intégration Flutter et gestion des clés. Aucun support mobile ni application utilisateur connectée n'est déclaré.

Le [service de vérification native](GGUF_COMPATIBILITY.md) en revue réutilise PreparedLocal pour une complétion synthétique et exige que le contexte demandé soit effectivement alloué. Aucun nouveau code unsafe ni changement ABI.
