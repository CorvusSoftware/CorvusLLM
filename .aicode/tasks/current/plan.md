# Premier adaptateur API

Objectif : appel HTTPS fixe, texte seul, consentement par tour, identité active, une exécution par génération, limites SSE, erreurs et arrêt coopératif. Tests P0 consentement, HTTP loopback, protocole malformé, annulation, double exécution, limites ; P1 régression Rust/Flutter et lockfile. Risque DEEP (réseau, secrets, coûts). Pas d'appel réel ni pont natif. Générer Cargo.lock via CI puis restaurer contrôle locked. Revue sécurité et licences requise.
