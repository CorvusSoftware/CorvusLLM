# ADR 0002 — Pont de développement Linux par processus local

Date : 2026-12-04. Statut : proposé.

Pour valider la chaîne Flutter/Rust/C++ sans attendre les plateformes mobiles, utiliser un exécutable local Rust lancé sans shell, un prompt via stdin et JSON Lines version 1 sur stdout. Un processus par tour offre une durée de vie bornée et un arrêt dur par le parent. Le domaine, la politique Local et llama.cpp restent inchangés.

Alternatives : FFI Dart directe (plus de risques de pointeurs, lifecycle et packaging à traiter simultanément), HTTP loopback (port, authentification et exposition réseau inutiles pour cette preuve). Le processus local ne remplace pas le pont FFI cible Android/iOS. Garder l'interface Dart LocalEngine remplaçable sans dupliquer la politique du routeur. Le protocole est interne et versionné, pas une API publique stable.

Conséquences : chargement du modèle à chaque tour, aucun contexte multi-tour, Linux seulement, configuration de développement explicite, pas de sandbox OS. Aucun choix de moteur cloud implicite. Ne pas permettre la configuration de l'exécutable par un contenu de conversation. Le futur pont mobile devra prouver ownership, annulation, erreurs, threading et confidentialité avant distribution.
