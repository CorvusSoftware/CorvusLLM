# Moteur natif GGUF

Objectif : bibliothèque CPU llama.cpp épinglée et ABI C, test de complétion réelle avec fixture vérifiée, contrôle des options et arrêt. Risque DEEP : code natif, modèle non fiable, ownership et limites. Pas de pont Rust, téléchargement utilisateur, GPU ni plateforme mobile. P0 CTest contrat et inférence ; P1 CI Rust/Flutter et taille ; revue sécurité avant distribution.
