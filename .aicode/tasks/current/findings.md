# Constats

PR #8 fusionnée, runs 47421741403 et 47421784435 verts. corvus-chat expose Turn, modèle, état et lieu sans credential. Snapshot séparé, conversion Streaming→Interrupted. Révision globale évite ABA après recréation. Stockage fichier limité Unix dans répertoire privé de confiance ; pas de chiffrement ni garantie d'effacement physique. Choix rusqlite 0.32.1 bundled à auditer avant release.
