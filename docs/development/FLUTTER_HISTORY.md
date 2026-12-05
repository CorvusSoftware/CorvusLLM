# Historique local dans Flutter

Incrément fusionné (PR #10, prototype Linux). Aucune sauvegarde automatique : l'utilisateur choisit Historique des conversations dans le menu latéral, puis Enregistrer la conversation pour créer une copie locale distincte. L'ouverture d'une copie avertit du remplacement du chat et brouillon actuels ; la suppression exige confirmation et ne supprime pas le chat encore ouvert en mémoire. Le mode Local est restauré après ouverture. Aucun historique restauré n'est envoyé automatiquement comme contexte à un modèle. Pas de mise à jour implicite, de synchronisation, de reprise de génération ou d'écrasement d'une copie.

## Contrat et stockage

- `core/bridge/src/bin/history.rs` : exécutable corvus-history, sans shell ni réseau prévu, chemin absolu SQLite en argument, une requête JSON UTF-8 v1 via stdin, une réponse JSON sur stdout. Le chemin doit provenir d'une configuration de confiance. Le processus ouvre la base avec HistoryStore et ses protections existantes.
- `core/bridge/src/history/mod.rs` et `record.rs` : opérations list (identifiants uniquement), save (création sans écrasement), load (révision et tours), delete (révision exacte). Statuts interrompu, terminé, annulé, limite et erreurs. Limite 128 tours, 1 MiB de texte total par copie, 8 MiB d'enveloppe JSON. Clé ou champs non prévus rejetés ; aucun credential ni handle de génération. Le modèle sélectionné et lieu demandé sont conservés (gguf:configured pour le moteur local, openai:identifiant pour l'API ; unknown pour moteurs sans identité) : ce n'est pas une preuve d'exécution ou de facturation. Une copie contient le texte éventuellement sensible saisi par l'utilisateur.
- `apps/flutter/lib/features/history/history_repository.dart` : contrat de présentation et validation. `history_process.dart` : adaptateur Linux, processus sans environnement hérité, timeout 15 secondes, lecture/écriture bornées, erreurs génériques. `history_dialog.dart` : choix explicites, liste par identifiant horodaté, messages EN/FR, confirmation. Le menu est absent si aucun processus de confiance n'est configuré. L'accès est refusé pendant une génération.
- `apps/flutter/lib/features/chat/chat_session.dart` : restauration d'un snapshot immuable, annulation des abonnements périmés et mode Local. Une erreur de stockage ne vide pas le chat. Les autres espaces Companion et Work ne sont pas modifiés.
- La base reste non chiffrée, dans un répertoire privé Unix. Le processus ne garantit ni sandbox OS, ni effacement physique, ni confidentialité contre le même UID. Les copies sauvegardées ne changent pas lors de l'ouverture ou d'une modification du chat. Les copies ne sont pas une sauvegarde externe ou un export. Les opérations interrompues après commit peuvent avoir réussi ; rouvrir l'historique pour vérifier. Pas de quota global disque, de titre personnalisé ou de recherche.

## Configuration et tests

Depuis la racine :

```sh
cargo build --locked -p corvus-bridge --bin corvus-history
export CORVUS_HISTORY_RUNNER="$PWD/target/debug/corvus-history"
history_dir="$(mktemp -d)"
chmod 700 "$history_dir"
export CORVUS_HISTORY_DB="$history_dir/history.sqlite3"
cd apps/flutter
flutter pub get
flutter gen-l10n
CORVUS_REQUIRE_HISTORY_TEST=1 flutter test --no-pub
```

Le répertoire temporaire sert uniquement à la validation ; pour conserver des copies durablement, choisir un répertoire privé stable, sans partage avec un tiers. La CI crée un répertoire distinct hors dépôt et exige le test réel, avec données synthétiques. Trois tests Rust de contrat, trois tests Dart (restauration et deux widgets), un test Dart de bout en bout avec plusieurs processus Rust et un véritable fichier SQLite. Régression native/Flutter et lockfile doivent rester verts. Cargo.lock a été généré par Cargo dans le run 47434551707 et repris depuis ses logs ; écarts rustfmt appliqués, vérifications locked restaurées. CI finale verte sur le correctif ci-dessous. Pas de preuve de redémarrage d'une application empaquetée, ni de chiffrement, de coffre système, d'export ou de revue indépendante. 

## Diagnostic CI
Les runs [push 47434712695](https://github.com/CorvusSoftware/CorvusLLM/actions/runs/47434712695) et [PR 47434741309](https://github.com/CorvusSoftware/CorvusLLM/actions/runs/47434741309) sur 99d48de valident Rust, CTest, pont natif, analyse Dart, test SQLite réel et 15 tests Flutter sur 17. Les deux tests widgets d'ouverture/suppression expirent dans pumpAndSettle après ouverture de la confirmation (lignes 97 et 112). Le dialogue garde _busy vrai pendant l'attente de confirmation et affiche un LinearProgressIndicator indéterminé. Correction : distinguer attente utilisateur et I/O avec _confirming ; garder les actions verrouillées pendant la confirmation, masquer uniquement l'animation de chargement et rétablir l'état en finally. Les tests existants conservent leurs assertions et vérifient explicitement l'absence de progression animée lors des confirmations. Les runs [push 47435650208](https://github.com/CorvusSoftware/CorvusLLM/actions/runs/47435650208) et [PR 47435659974](https://github.com/CorvusSoftware/CorvusLLM/actions/runs/47435659974) sur eb380d1 sont entièrement verts. Les limitations et la revue indépendante restent ouvertes.

## Régression de liaison native (PR #13)

Les runs [push 47457399639](https://github.com/CorvusSoftware/CorvusLLM/actions/runs/47457399639) et [PR 47457402560](https://github.com/CorvusSoftware/CorvusLLM/actions/runs/47457402560) sur 2a2182e valident les quatre tests de probe et toutes les étapes jusqu'aux tests Flutter. Seul history_process_test.dart échoue (Broken pipe sur stdin, premier save), 16/17 tests réussissent. Hypothèse principale : cargo test -p corvus-bridge --features native --test model_probe reconstruit les autres binaires du package, dont corvus-history, avec la feature native. Le processus historique Flutter est lancé avec un environnement vide et peut alors échouer au chargement de la bibliothèque native. Les logs ne contiennent pas le diagnostic du chargeur ; la cause précise reste à confirmer par readelf avant/après. La CI reconstruit explicitement corvus-history sans feature native après les tests natifs et vérifie le processus réel avec un environnement vide et une base SQLite privée temporaire. Le test Dart de sauvegarde/réouverture/suppression reste obligatoire et inchangé ; aucun ajout de LD_LIBRARY_PATH au processus historique, aucun retry. Nouvelle CI à confirmer.

Les runs 47460316837 et 47460321841 sur 3930ded valident la reconstruction et le smoke test du processus autonome ainsi que les 17 tests Flutter. Le nouveau processus catalogue est également reconstruit sans native après les tests natifs ; voir [gestionnaire](FLUTTER_MODEL_MANAGER.md).
