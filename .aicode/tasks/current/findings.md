# Constats

PR #9 fusionnée ; CI 47428993573 et 47429019602 vertes. Le stockage Rust accepte des snapshots et des révisions globales. La liaison ajoute un processus de confiance sans réseau prévu et une UI de copies distinctes. Les archives ne contiennent pas de clés dédiées ; texte sensible possible. Base non chiffrée et suppression logique. Le modèle enregistré est celui sélectionné, pas une preuve de consommation. Le prototype Linux reste non empaqueté.

Sur 99d48de, les deux runs échouent seulement sur les deux tests widgets d'ouverture/suppression (pumpAndSettle timed out aux lignes 97/112). _busy maintient le LinearProgressIndicator indéterminé pendant le dialogue de confirmation. Correction ciblée : _confirming masque l'indicateur, sans déverrouiller les actions. Assertions de non-régression ajoutées ; CI finale à confirmer.
