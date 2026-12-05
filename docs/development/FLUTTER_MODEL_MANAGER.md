# Gestionnaire de modèles Flutter

Incrément fusionné (PR #14), prototype Linux. Dans Chat, ouvrir le panneau de modèle puis Gérer les modèles. Le catalogue liste les inscriptions GGUF persistées, leur identifiant canonique SHA-256, taille et référence de licence ; une préférence enregistrée reste à vérifier. Aucun téléchargement, sélection automatique au démarrage ni activation distante par cette page. La saisie du chemin absolu remplace provisoirement le sélecteur natif de fichiers. Ne choisir que des poids de confiance.

## Contrats

- `core/bridge/src/catalog_protocol.rs` et `src/bin/catalog.rs` : corvus-catalog indépendant du natif, JSON v1 via stdin (16 KiB) et stdout, base privée et répertoire géré en arguments de configuration. list, import (path/checksum/license) et prefer (id GGUF exact). Champs supplémentaires et versions non reconnues refusés, erreurs génériques. Les métadonnées API sont filtrées côté page, aucun secret ni autorisation enregistré. L'import vérifie le digest fourni indépendamment, copie les poids et inscrit les métadonnées ; un échec entre copie et inscription peut laisser des poids orphelins. Pas de suppression automatique des poids ni d'inscription par récupération d'orphelin.
- `apps/flutter/lib/features/models/` : repository, processus borné (120 s, 1 MiB de stdout, pas d'environnement hérité, stderr drainé et jeté), formulaire EN/FR et page du catalogue. Sélection : appelle corvus-probe puis enregistre la préférence et retourne un moteur local identifié. Le choix précédent reste inchangé si la sélection échoue. La préférence ne déclenche pas d'exécution ou d'autorisation au redémarrage. L'identifiant exact apparaît dans le panneau de modèle ; provenance des futurs tours via IdentifiedEngine. Aucun envoi automatique de l'historique.
- `core/bridge/src/main.rs` : mode historique à un argument chemin GGUF conservé pour développement. Nouveau mode `corvus-local --registered <database> <managed-directory> <id>` : relecture de l'inscription, contrôle des octets et essai synthétique natif à chaque génération, puis routage Local exact et génération réelle (512 tokens de contexte, 64 nouveaux tokens au maximum, 2 threads). Le prompt arrive sur stdin, jamais argv. Si inscription/poids/compatibilité manquent, renvoie error sans fallback. Les deux modes ne doivent pas être confondus : le chemin historique n'est pas une inscription vérifiée.
- Sélection interdite pendant une génération. L'import et la vérification s'exécutent hors UI, avec indicateur de travail ; retour verrouillé pendant une opération. Délai du parent et arrêt forcé, pas de progression par octets ni annulation coopérative de l'import. Un arrêt brutal peut laisser un fichier temporaire ou une inscription déjà validée ; actualiser la liste avant de réessayer. Pas de mémoire persistante d'autorisation ni clé API concernée.

## Configuration et validation

Construire llama.cpp et les binaires natifs selon [GGUF_RUST_BRIDGE](GGUF_RUST_BRIDGE.md), puis :
```sh
cargo build --locked -p corvus-bridge --features native --bin corvus-local --bin corvus-probe
cargo build --locked -p corvus-bridge --no-default-features --bin corvus-catalog --bin corvus-history
export CORVUS_LOCAL_RUNNER="$PWD/target/debug/corvus-local"
export CORVUS_PROBE_RUNNER="$PWD/target/debug/corvus-probe"
export CORVUS_CATALOG_RUNNER="$PWD/target/debug/corvus-catalog"
catalog_dir="$(mktemp -d)"
chmod 700 "$catalog_dir"
mkdir -m 700 "$catalog_dir/managed"
export CORVUS_CATALOG_DB="$catalog_dir/catalog.sqlite3"
export CORVUS_MANAGED_MODELS="$catalog_dir/managed"
```
CORVUS_LLAMA_LIB_DIR doit pointer vers la bibliothèque native construite ; CORVUS_LOCAL_MODEL reste optionnel pour le chemin historique. Utiliser un répertoire privé stable pour un catalogue durable, et un répertoire de test distinct en CI. Le test réel exige CORVUS_LOCAL_MODEL (fixture épinglée) et CORVUS_REQUIRE_MODEL_TEST=1. La CI construit les processus autonomes après les tests natifs pour éviter de remplacer un binaire sans feature par une version liée à llama.cpp.

Deux tests Rust de contrat, un test Dart de bout en bout avec trois processus réels (checksum erroné, import, réouverture, probe, génération et refus après retrait des poids) et un widget de sélection (préférence non activée, échec puis réussite et envoi). Les tests existants sont conservés. Aucun changement de dépendance externe ou du verrou Cargo. Les runs [push 47461519165](https://github.com/CorvusSoftware/CorvusLLM/actions/runs/47461519165) et [PR 47461538342](https://github.com/CorvusSoftware/CorvusLLM/actions/runs/47461538342) sur 3f336a5 sont entièrement verts. Revue indépendante non confirmée.

## Limites

Pas encore de picker natif, téléchargement, renommage, oubli depuis l'UI, catalogue distant, clé persistante, mode Auto ni packaging Android/iOS. Double chargement natif par génération (probe puis inférence) et relecture intégrale du GGUF : coût réel à mesurer ; limite stricte de mémoire OS et sandbox manquantes. La base et le répertoire doivent être fiables et stables ; checksum ne garantit ni origine ni licence ni sécurité. Préférence sans statut de disponibilité persistant. Companion et Work réutiliseront le même service Rust lorsqu'ils auront un runtime ; seuls les envois Chat sont branchés à ce stade.

Le premier run 47461420564 valide le lockfile et la taille des sources, puis signale des écarts rustfmt. Les corrections ci-dessous reprennent les diffs exacts de rustfmt ; nouvelle CI à confirmer.

Le transport JSON a été mutualisé dans features/process/json_worker.dart pour le [coffre système](SYSTEM_CREDENTIAL_VAULT.md) en revue ; contrat catalogue inchangé.
