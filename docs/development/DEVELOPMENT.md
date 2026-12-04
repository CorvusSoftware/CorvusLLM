# Développement

## État réel
Dépôt initialement vide ; ce bootstrap crée documentation et réservations de dossiers. Aucun manifest, SDK, CI, application, test exécutable ou commande build validée à ce stade. Ne pas confondre architecture cible et code existant.

## Workflow
1. Confirmer dépôt, branche et état ; lire AGENTS et docs pertinentes.
2. Rechercher chemins exacts et symboles, lire sources et tests. Définir critères et périmètre.
3. Implémenter au plus petit niveau cohérent ; tests et documentation dans le même changement.
4. Vérifier format, lint, test, build selon manifests réels ; revoir diff, chemins et secrets.
5. Mettre à jour roadmap et ADR si nécessaire ; qualité PASS/PARTIAL/BLOCKED avec preuves.

## Outillage à établir
Flutter SDK/Dart, Rust/Cargo, compilateur C/C++/CMake, SDK Android, Xcode sur macOS ; Node/Python seulement si module actif. Versions et installations à définir après vérification. Créer manifests et lockfiles via outils officiels, enregistrer les commandes réellement exécutées ici ou dans une sous-page indexée. Les commandes standards de l'écosystème ne sont pas des commandes validées du dépôt.

Branches de travail après initialisation, commits atomiques en anglais, revue avant fusion. Pas de dépendance, publication ou modification d'environnement hors périmètre. Les éventuels fichiers de suivi agent ne dupliquent pas docs/.
