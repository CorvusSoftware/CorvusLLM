# Développement

## État réel
Le dépôt comprend maintenant un workspace Rust initial et des tests de routage. La CI Rust a réussi sur le premier incrément ; voir les preuves dans le guide ci-dessous. Une première interface Flutter est fusionnée et le moteur de conversation Rust est fusionné (voir [contrat](CHAT_STREAM.md)) ; Le premier adaptateur API est fusionné (voir [fournisseur API](API_PROVIDER.md)). CMake natif est fusionné (voir [GGUF natif](GGUF_NATIVE.md)) ; [pont Rust/C++](GGUF_RUST_BRIDGE.md) fusionné, [liaison Flutter locale](FLUTTER_LOCAL_CHAT.md) fusionnée ; [liaison API Flutter](FLUTTER_API_CHAT.md) en revue ; plateformes natives à initialiser. Voir [Première interface Flutter](FLUTTER_SHELL.md). Voir [Première tranche Rust](RUST_FOUNDATION.md) pour les commandes, contrats et limites. Ne pas confondre architecture cible et code existant.

## Workflow
1. Confirmer dépôt, branche et état ; lire AGENTS et docs pertinentes.
2. Rechercher chemins exacts et symboles, lire sources et tests. Définir critères et périmètre.
3. Implémenter au plus petit niveau cohérent ; tests et documentation dans le même changement.
4. Vérifier format, lint, test, build selon manifests réels ; revoir diff, chemins et secrets.
5. Mettre à jour roadmap et ADR si nécessaire ; qualité PASS/PARTIAL/BLOCKED avec preuves.

## Outillage à établir
Rust/Cargo : toolchain initiale 1.85.1 épinglée. Flutter 3.29.3 est la version initiale proposée en CI. Restent compilateur C/C++/CMake, SDK Android, Xcode sur macOS ; Node seulement si module actif. Python 3 sert au contrôle de taille. Versions et installations à définir après vérification. Créer manifests et lockfiles via outils officiels, enregistrer les commandes réellement exécutées ici ou dans une sous-page indexée. Les commandes standards de l'écosystème ne sont pas des commandes validées du dépôt.

Branches de travail après initialisation, commits atomiques en anglais, revue avant fusion. Pas de dépendance, publication ou modification d'environnement hors périmètre. Les éventuels fichiers de suivi agent ne dupliquent pas docs/.

Le [stockage SQLite](SQLITE_HISTORY.md) introduit un crate Rust fusionné ; ses tests s'exécutent avec le workspace Cargo, sans moteur GGUF ni UI.

Voir [historique Flutter](FLUTTER_HISTORY.md) pour le processus local et son test de réouverture SQLite.

Le [catalogue partagé](MODEL_CATALOG.md) ajoute des tests Rust d'import contrôlé et de routage ; le test CI de fixture réelle utilise le GGUF déjà épinglé, sans poids dans Git.

La [persistance du catalogue](CATALOG_PERSISTENCE.md) ajoute des tests SQLite et une revalidation des poids sur la fixture épinglée ; la liaison Flutter reste à réaliser.
