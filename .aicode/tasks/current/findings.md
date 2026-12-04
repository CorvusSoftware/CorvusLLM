# Constats

PR #6 fusionnée et runs 47361499497/47361536063 verts. Le pont C++ fonctionne sur Linux. Le processus local permet une preuve avant le packaging/FFI mobile. Configuration explicite de confiance, aucun shell ni réseau prévu, pas de persistance ni contexte multi-tour. Flutter SDK et Cargo non confirmés localement ; CI requise. L'arrêt de processus n'est pas une sandbox OS.

Sur 0e7ff65, CI push/PR rouge uniquement pour les deux widgets chat : timeout 10 minutes ; les vrais tests GGUF et l'analyse Dart passent. Hypothèse : attente de fermeture du StreamController dans FakeAsync. Correction ciblée du teardown, timeout court ; validation à confirmer.
