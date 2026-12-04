# Persistance locale SQLite

Incrément fusionné (PR #9) : crate Rust corvus-memory, indépendant de Flutter et des transports. La [liaison Flutter](FLUTTER_HISTORY.md) en revue propose des copies enregistrées explicitement.

## Contrat

`core/memory/src/store.rs` expose HistoryStore::open (fichier Unix) et in_memory, save, load, list_ids et delete. Le client fournit un identifiant opaque ASCII (1–128 caractères, lettres/chiffres/tiret/souligné). save insère si la révision attendue est None, ou remplace atomiquement les tours si elle correspond à la révision courante. Une révision monotone à l'échelle de la base empêche les écritures/suppressions périmées, même après suppression et recréation d'un identifiant. Les lectures de snapshot utilisent une transaction cohérente. Suppression par révision et cascade SQL ; aucune suppression implicite. Erreurs structurées sans texte SQL ni données sensibles.

`core/memory/src/record.rs` définit StoredTurn et Snapshot : texte utilisateur/réponse, identifiant modèle, lieu Device/Remote et statut terminal. Le mapping depuis corvus_chat::Turn convertit Streaming en Interrupted, sans restaurer un handle de génération ni reprendre automatiquement un appel réseau. Les fragments sont conservés. Aucun champ de clé API, credential, autorisation cloud, mémoire d'agent, fichier ou outil. Un utilisateur peut néanmoins saisir un secret dans le texte d'un message ; aucune détection automatique n'est revendiquée.

Limites : 1000 conversations, 128 tours par conversation, 64 KiB par entrée, 256 KiB par réponse, identifiant modèle 256 octets. L'énumération retourne seulement des identifiants triés, pas de texte. Pas de quota global disque, chiffrement, pagination, recherche ou rétention automatique.

## Schéma et sécurité

`core/memory/migrations/0001_history.sql` crée trois tables STRICT et une contrainte de clé étrangère. `core/memory/src/schema.rs` vérifie application_id et user_version, initialise atomiquement une base vide et refuse les autres schémas ou une version inconnue. Paramètres SQL liés, clés étrangères, secure_delete, trusted_schema OFF et délai de verrou 3 secondes. secure_delete ne garantit pas l'effacement physique des journaux, sauvegardes, SSD ou snapshots.

`core/memory/src/private_file.rs` exige sous Unix un chemin absolu .sqlite3 dans un répertoire privé existant, créé et maîtrisé par l'appelant. Le fichier est créé en 0600, les liens symboliques/physiques du fichier et accès groupe/autres sont refusés ; SQLite ouvre sans URI ni suivi du lien final. Le répertoire et ses ancêtres doivent rester fiables, non remplaçables ; pas de défense complète contre un adversaire du même UID ou un système de fichiers hostile. Sur les autres cibles, le stockage fichier est refusé pour cet incrément. SQLite est fourni par rusqlite 0.32.1 (feature bundled, choix initial pour build reproductible, pas une version revendiquée à jour). Audit des dépendances et vulnérabilités avant distribution ; stockage chiffré et politique de rétention restent ouverts.

## Validation

Neuf tests dans `core/memory/tests/history.rs` et `core/memory/tests/private_disk.rs` : Unicode, provenance, révisions et recréation, rollback logique, suppression/cascade, état interrompu, fichier réel/réouverture, schéma inconnu, permissions/liens et deux connexions. Commandes : cargo test --locked -p corvus-memory ; CI workspace fmt/Clippy/test/build, CTest, pont natif et Flutter conservés. Le lockfile a été généré par Cargo dans le run 47428856724 et récupéré exactement depuis ses logs ; écarts rustfmt appliqués et contrôles locked restaurés. Les runs [push 47428993573](https://github.com/CorvusSoftware/CorvusLLM/actions/runs/47428993573) et [PR 47429019602](https://github.com/CorvusSoftware/CorvusLLM/actions/runs/47429019602) sont verts sur 1414dfb. Pas encore de preuve UI, export utilisateur ou revue indépendante.

Suite : [historique Flutter](FLUTTER_HISTORY.md), choix de conservation, liste/reprise/suppression explicites. Aucun enregistrement automatique.
