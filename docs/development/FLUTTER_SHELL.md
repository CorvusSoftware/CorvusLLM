# Première interface Flutter

Incrément fusionné dans main (PR #2) : sources Flutter, catalogues ARB et tests de widgets, sans runtime IA. Le point d'entrée est `apps/flutter/lib/main.dart`, le shell dans `apps/flutter/lib/app/shell.dart`, les fonctionnalités dans `apps/flutter/lib/features/`. La navigation est latérale, sans barre inférieure. L'écran Chat permet de rédiger un brouillon ; l'envoi est désactivé, le sélecteur indique qu'aucun modèle n'est connecté. Companion et Work signalent l'absence de runtime. Langue système ou sélection en/fr, thèmes système/clair/sombre, préférences en mémoire pour l'instant.

## Outillage et preuves

Le manifest Flutter `apps/flutter/pubspec.yaml` vise Flutter 3.29.3 (version initiale épinglée pour reproductibilité, non présentée comme la plus récente), Dart >= 3.6.0 et intl 0.19.0. CI : SDK officiel Linux contrôlé par le SHA-256 du manifeste de distribution, pub get, gen-l10n, analyse et tests. Depuis apps/flutter :

```sh
flutter pub get
flutter gen-l10n
flutter analyze --no-pub
flutter test --no-pub
```

Le SDK n'est pas installé dans l'environnement local de création ; consulter les checks de la PR. Le verrou Flutter doit encore être récupéré depuis une résolution réelle. Les plateformes natives ne sont pas encore générées : ne pas annoncer un APK, une IPA ou une application distribuable. Pas de pont FFI, SQLite, historique, API, GGUF, pièce jointe ni voix. Aucun texte IA simulé.

## Matrice

`apps/flutter/test/shell_test.dart` couvre le chat minimal et l'envoi désactivé, le panneau modèle, la navigation Companion/Work, les changements de thème/langue et la locale française. Les catalogues `apps/flutter/lib/l10n/app_en.arb` et `app_fr.arb` ont les mêmes clés ; sortie gen-l10n ignorée. L'accessibilité complète, RTL, tailles extrêmes et tests appareils restent ouverts.

## Suite

Générer Android/iOS via Flutter SDK, verrouiller les dépendances résolues, définir le contrat de streaming Rust et l'intégration FFI. Ne pas dupliquer le routeur dans Dart. Le noyau Rust reste couvert par sa CI ; le lockfile initial est vérifié par régénération Cargo et commandes --locked.

## Diagnostic CI
Les runs 47353589839 et 47353619461 confirment Rust locked, installation Flutter, résolution des dépendances, gen-l10n et analyse Dart sans erreur. Deux tests de widgets échouent : le finder par tooltip retourne un Tooltip et non un IconButton ; le test de langue renseigne localeTestValue au lieu de localesTestValue, liste utilisée par la résolution Flutter. Corrections ciblées des tests : prédicat typé pour vérifier onPressed, liste de locales simulée et restauration après test. Assertions conservées. Les runs [push 47354068144](https://github.com/CorvusSoftware/CorvusLLM/actions/runs/47354068144) et [PR 47354079409](https://github.com/CorvusSoftware/CorvusLLM/actions/runs/47354079409) sur 145d82e ont réussi : 11 tests Rust, 5 tests Flutter, analyse sans erreur, lockfile Cargo vérifié. La revue indépendante et le verrou Flutter restent non confirmés.

## Évolution
Le shell de la PR #2 était sans moteur. La [liaison Flutter locale](FLUTTER_LOCAL_CHAT.md) introduit un flux GGUF configuré explicitement, en revue. Le comportement sans configuration reste identique.
