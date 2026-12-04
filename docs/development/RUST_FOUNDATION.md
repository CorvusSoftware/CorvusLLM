# Première tranche Rust

Statut : implémentation initiale sur la branche de développement, validation CI et revue à confirmer. Aucun runtime d'inférence, client HTTP, Flutter, FFI ou agent permanent n'est fourni par cette tranche.

## Contrats réels
- `core/domain/src/model.rs` : `Model`, `ExecutionLocation` (Device/Remote), `Capability` (Text/Vision/Tools).
- `core/router/src/policy.rs` : `ExecutionMode` et `RoutingRequest`. Le consentement distant est une allowlist d'identifiants exacts pour la requête ; un identifiant doit distinguer fournisseur et modèle. Local interdit Remote même si autorisé ; Cloud n'autorise jamais implicitement le réseau.
- `core/router/src/selection.rs` : `select_model`, `Selection`, `SelectionReason`, `RoutingError`. Filtre disponibilité, contexte et capacités. Auto préfère Device ; au sein d'un lieu, ordre explicite du catalogue. Sélection manuelle sans fallback, doublons d'identifiants et contexte nul rejetés.

Le routeur est pur : il ne télécharge rien, ne lance pas un modèle et ne réalise aucune requête réseau. Il ne garantit pas la confidentialité du transport futur : l'adaptateur doit vérifier à nouveau autorisation, destination, données et modèle au moment de l'envoi. Le catalogue et le coût doivent être fiables ; budgets, estimations, profil de raisonnement, endpoints LAN distincts et streaming restent à implémenter.

## Outillage et commandes
Le workspace racine contient deux crates Rust sans dépendance externe ; toolchain initiale épinglée à 1.85.1, édition 2021. Cette version est un choix de démarrage, non une preuve de compatibilité mobile.

Commandes configurées dans `.github/workflows/ci.yml` (à exécuter depuis la racine) :

```sh
python3 tools/check_source_size.py
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings -D clippy::too_many_lines
cargo test --workspace --all-targets
cargo build --workspace
```

Le contrôle physique des fichiers Rust versionnés sous core/ applique 500 lignes maximum ; Clippy limite les fonctions selon sa propre métrique (80), qui n'est pas équivalente à une mesure physique. Les contrôles physiques des fonctions et des autres langages sont à ajouter avant validation complète des garde-fous. Cargo générera son lockfile : le versionner après génération vérifiée, puis passer la CI en mode locked.

## Matrice de tests
`core/router/tests/routing.rs` : 11 cas couvrant mode Local, Auto local prioritaire, consentement distant exact, sélection distante autorisée, Cloud, choix manuel, disponibilité, contexte/capacités, doublons et entrées invalides.

Preuves requises : format, lint, tests et build Cargo ; contrôle de taille. Aucun de ces tests Rust n'a été exécuté dans la session de création : rustc, cargo et Flutter absents, réseau de clonage indisponible. Consulter les checks de la pull request pour les résultats distants. La revue indépendante reste requise. Les cases de roadmap ne doivent être validées qu'après preuve.

## Prochain incrément
Après CI verte et revue : générer les manifests et plateformes Flutter via SDK, brancher l'interface au moteur Rust par un contrat testé, puis introduire le streaming et les adaptateurs réels. Ne pas simuler de réponse IA ni de support GGUF.

### Diagnostic CI
Les runs 47351400407 (deux tentatives) et 47351422055 ont échoué au checkout : Git ne trouve pas la référence SHA demandée (code 128), avant tout test Rust. Correction proposée : checkout explicite de la référence de l'événement et vérification stricte de HEAD contre github.sha ; en cas de référence déplacée, échec explicite plutôt que validation du mauvais code. Résultat du nouveau run à confirmer.

Les runs 47352143675 et 47352150761 ont isolé la cause : `fatal: mismatched algorithms: client sha1; server sha256`. L'initialisation explicite de Git sélectionne SHA-1 (40 caractères) ou SHA-256 (64 caractères) selon l'identifiant attendu, récupère la référence de l'événement et vérifie strictement HEAD. Le dépôt étant public, aucun jeton n'est nécessaire pour cette lecture. Le résultat CI reste à confirmer.

Le run 47352351260 confirme checkout, toolchain et contrôle de taille réussis ; rustfmt signale une expression à répartir sur plusieurs lignes dans core/router/src/selection.rs. Correction conforme au diff rustfmt, sans changement logique. Test local du checkout sur dépôts temporaires SHA-1 et SHA-256 réussi pour les deux formats.
