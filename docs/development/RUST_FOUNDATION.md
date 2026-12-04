# Première tranche Rust

Statut : première tranche fusionnée dans main, CI validée sur le commit ci-dessous, revue indépendante à effectuer. Aucun runtime d'inférence, client HTTP, Flutter, FFI ou agent permanent n'est fourni par cette tranche.

## Contrats réels
- `core/domain/src/model.rs` : `Model`, `ExecutionLocation` (Device/Remote), `Capability` (Text/Vision/Tools).
- `core/router/src/policy.rs` : `ExecutionMode` et `RoutingRequest`. Le consentement distant est une allowlist d'identifiants exacts pour la requête ; un identifiant doit distinguer fournisseur et modèle. Local interdit Remote même si autorisé ; Cloud n'autorise jamais implicitement le réseau.
- `core/router/src/selection.rs` : `select_model`, `Selection`, `SelectionReason`, `RoutingError`. Filtre disponibilité, contexte et capacités. Auto préfère Device ; au sein d'un lieu, ordre explicite du catalogue. Sélection manuelle sans fallback, doublons d'identifiants et contexte nul rejetés.

Le routeur est pur : il ne télécharge rien, ne lance pas un modèle et ne réalise aucune requête réseau. Il ne garantit pas la confidentialité du transport futur : l'adaptateur doit vérifier à nouveau autorisation, destination, données et modèle au moment de l'envoi. Le catalogue et le coût doivent être fiables ; budgets, estimations, profil de raisonnement, endpoints LAN distincts et streaming restent à implémenter.

## Outillage et commandes
La première tranche du workspace racine contient deux crates Rust sans dépendance externe ; toolchain initiale épinglée à 1.85.1, édition 2021. Cette version est un choix de démarrage, non une preuve de compatibilité mobile.

Commandes configurées dans `.github/workflows/ci.yml` (à exécuter depuis la racine) :

```sh
python3 tools/check_source_size.py
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings -D clippy::too_many_lines
cargo test --workspace --all-targets
cargo build --workspace
```

Le contrôle physique des fichiers Rust versionnés sous core/ applique 500 lignes maximum ; Clippy limite les fonctions selon sa propre métrique (80), qui n'est pas équivalente à une mesure physique. Les contrôles physiques des fonctions et des autres langages sont à ajouter avant validation complète des garde-fous. Le verrou Cargo initial a été confirmé par régénération et exécution --locked dans les runs de la PR #2.

## Matrice de tests
`core/router/tests/routing.rs` : 11 cas couvrant mode Local, Auto local prioritaire, consentement distant exact, sélection distante autorisée, Cloud, choix manuel, disponibilité, contexte/capacités, doublons et entrées invalides.

Preuves requises : format, lint, tests et build Cargo ; contrôle de taille. Exécution locale indisponible (rustc, cargo et Flutter absents, réseau de clonage indisponible). Les résultats GitHub Actions sont détaillés ci-dessous. La revue indépendante reste requise. Les cases de roadmap ne doivent être validées qu'après preuve.

## Prochain incrément
Après CI verte et revue : générer les manifests et plateformes Flutter via SDK, brancher l'interface au moteur Rust par un contrat testé, puis introduire le streaming et les adaptateurs réels. Ne pas simuler de réponse IA ni de support GGUF.

### Diagnostic CI et preuves
Les premiers runs ont échoué au checkout par SHA puis ont révélé un conflit SHA-1/SHA-256 (Git exit 128). Le checkout natif initialise le format Git selon l'identifiant attendu (40 ou 64 caractères), récupère la référence de l'événement et vérifie strictement HEAD. Reproduction locale réussie pour les deux formats sur dépôts temporaires. Une différence de rustfmt dans `core/router/src/selection.rs` a ensuite été corrigée sans changement logique.

Les runs [push 47352499110](https://github.com/CorvusSoftware/CorvusLLM/actions/runs/47352499110) et [PR 47352506042](https://github.com/CorvusSoftware/CorvusLLM/actions/runs/47352506042) sur `f9a4f08b01465e5395c9dfefb572533e9135de0191e60a6b55f90ecb2011c4f4` ont réussi : checkout exact, installation Rust 1.85.1, taille (6 sources), rustfmt, Clippy, 11 tests réussis / 0 échec, build Cargo. Le problème de CI est résolu sur ce commit. La revue indépendante n'est pas documentée ; le verrou Cargo initial a été vérifié en PR #2 et les validations FFI restent à faire ; le jalon global ne doit pas être coché.
