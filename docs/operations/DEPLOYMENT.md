# Déploiement et exploitation

Architecture prévue, aucun service en production ni procédure de déploiement validée.

Application locale : modèles et données dans emplacements privés adaptés à l'OS ; packages signés, mises à jour et sauvegardes testées. Android/iOS et desktop ont leurs propres contraintes d'inférence, permissions, mémoire, GPU et distribution. Web utilise un adaptateur réseau/WASM si validé.

Companion/Work permanents : service Rust optionnel, scheduler durable, stockage, workers isolés ; déploiement auto-hébergé ou cloud avec consentement. Authentification, TLS, isolation par utilisateur, limites ressources et coût, journaux redigés, arrêt d'urgence, backups/restauration, migrations et supervision. Notifications respectent permissions et fuseau horaire. Ne pas lancer un conteneur privilégié pour un agent.

Avant toute release : matrice plateformes réellement testées, respect de l'AGPL-3.0-only (dont code source correspondant selon les obligations applicables), [licences modèles/dépendances](../legal/LICENSING.md), SBOM, signature, rollback, migration, test de restauration et guide d'installation basé sur commandes exécutées. Documenter les procédures et limitations au fur et à mesure ; ne pas déployer sur un compte distant sans autorisation.
