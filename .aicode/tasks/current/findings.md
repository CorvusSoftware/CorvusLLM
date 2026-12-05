# Constats

PR #12 fusionnée ; CI 47444109066 et 47444131767 vertes. Les inscriptions restaurées sont indisponibles jusqu'à vérification native. PreparedLocal fournit déjà un chemin d'inférence testé ; un catalogue provisoire ne doit jamais quitter le probe. Un résultat est éphémère et n'est pas une preuve de qualité, de contexte entraîné ni de sécurité du poids. Rust/Flutter absents localement. Pas d'arrêt global du chargement ou sandbox OS.

Sur a3214bd, les runs 47450111886 et 47450134132 valident Rust/natif/import et 3/4 tests probe. Le cas GGUF invalide échoue sur stderr non vide avant le contrôle JSON. Le fichier amont ggml/src/gguf.cpp au commit épinglé contient des fprintf(stderr, ...) directs. Contrat parent : stderr non fiable à jeter, stdout JSON seul. Test invalide reproduit ce transport et vérifie refus exact, inscription/préférence inchangées. Silence toujours testé sur les autres cas. Pas de modification moteur. CI finale à confirmer.

Sur 2a2182e, 4/4 probes verts, analyse Dart verte, 16/17 Flutter. Broken pipe lors du premier save réel. Hypothèse collision de binaires Cargo après test --features native, à confirmer par readelf. Reconstruction explicite de corvus-history sans native et contrôle JSON en env vide avant Flutter ; test réel conservé.
