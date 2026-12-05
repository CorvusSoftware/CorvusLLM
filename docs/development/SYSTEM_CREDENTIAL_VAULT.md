# Coffre système des clés API

Incrément fusionné (PR #15), prototype Linux. Dans Réglages → Clés API, l'utilisateur peut enregistrer/remplacer la clé OpenAI dans Secret Service, puis la supprimer après confirmation. Le dialogue de consentement Cloud propose de choisir explicitement la clé enregistrée au lieu d'en saisir une pour ce message. L'option n'est jamais présélectionnée. Le stockage d'une clé ne valide pas le fournisseur, ne sélectionne aucun modèle et n'autorise aucun transfert. Le mode Local n'utilise jamais ce chemin.

## Frontières et contrats

- `core/security/src/lib.rs` : Provider (OpenAi uniquement), CredentialVault (save/load/delete), SystemVault et erreurs structurées. Validation de clé ASCII graphique, 1–4096 octets. L'identité de service et le fournisseur sont fixes, pas de chemin/compte arbitraire. Backend indisponible sur les cibles non Linux.
- `core/security/src/secret_service.rs` : keyring 3.6.3 épinglé, fonctionnalités sync-secret-service, crypto-rust et vendored ; voir [documentation des fonctionnalités](https://docs.rs/crate/keyring/3.6.3/features). Sous Linux, Secret Service via D-Bus et service org.corvussoftware.corvusllm.api, compte openai. Exige DBUS_SESSION_BUS_ADDRESS explicitement local Unix, sans liste de transports. Aucun backend fichier, clé dans l'environnement, mock de production ou fallback. Le fournisseur de coffre doit être fiable ; il contrôle le chiffrement au repos, le déverrouillage et la politique d'accès. Remplacement dans le même emplacement, suppression idempotente si absence confirmée.
- `core/bridge/src/credentials.rs` / `src/bin/credentials.rs` : protocole JSON v1 stdin borné 32 KiB, provider=openai, confirmed=true, op=save (key) ou delete. Aucun read/export de clé. stdout uniquement résultat générique {v,ok[,error]}. Les erreurs détaillées de la bibliothèque ne sont pas journalisées. Le protocole est réservé au parent local de confiance, pas une authentification IPC.
- `core/bridge/src/cloud.rs` : conserve le format v1 avec key éphémère, accepte alternativement credential="vault" (sans key). Vérifie mode cloud, consentement vrai, identifiant exact et prompt avant d'appeler le coffre. Absence, invalidité ou erreur du coffre = error, sans appel API ni fallback vers une autre clé. Le secret reste dans le processus Rust d'envoi et la pile TLS, jamais renvoyé vers Dart. Les autorisations restent à usage unique et par message.
- `apps/flutter/lib/features/credentials/` : repository sans méthode de lecture et page de réglages EN/FR avec saisie masquée, remplacement explicite et confirmation de suppression. Le processus reçoit seulement l'adresse du bus de session, sans environnement parent hérité. Une clé fournie par l'utilisateur passe sur stdin, pas argv. Le transport JSON borné a été déplacé de models vers `features/process/json_worker.dart` pour réutilisation ; délai 30 s pour gestion de clé, 120 s pour catalogue. Les octets de requête sont écrasés au nettoyage dans la mesure du possible ; aucune garantie de zéroïsation des chaînes, copies ou mémoire runtime.
- Le processus cloud à clé sauvegardée est créé seulement après confirmation et résout la clé au moment de la génération. Si une rotation intervient entre la confirmation et la résolution, c'est la clé présente au moment de la lecture qui est utilisée. Supprimer la clé locale ne la révoque pas chez le fournisseur et n'arrête pas les requêtes déjà parties.

## Configuration et preuve

Cible Linux avec Secret Service accessible et coffre déverrouillé. Depuis la racine :
```sh
cargo build --locked -p corvus-bridge --no-default-features --bin corvus-credentials --bin corvus-cloud
export CORVUS_CREDENTIALS_RUNNER="$PWD/target/debug/corvus-credentials"
export CORVUS_CLOUD_RUNNER="$PWD/target/debug/corvus-cloud"
```
Le bus local doit provenir de la session système ; pas de secret dans ces variables. Si la configuration est absente, l'UI de coffre n'est pas proposée et la saisie éphémère existante reste disponible. Si le coffre est configuré mais indisponible, l'opération explicite échoue, sans fallback. La clé de l'utilisateur n'est pas nécessaire pour les tests.

CI : workspace fmt/Clippy/test/build, tests natifs et Flutter conservés. Deux tests de validation Rust, trois tests de contrat/refus dont deux processus réels sans bus, un test Secret Service réel avec rotation et suppression, deux tests widgets. Le test du vrai coffre ne doit être lancé qu'en session D-Bus isolée, HOME et XDG dédiés temporaires, clé factice ; la CI installe D-Bus/GNOME Keyring, lance le daemon dans cette session et exige le test. Ne jamais activer CORVUS_REQUIRE_VAULT_TEST=1 sur le coffre personnel : il modifie l'emplacement OpenAI. Aucun appel API public, coût ni clé réelle. Cargo.lock produit par Cargo dans le run 47475935083 et repris exactement depuis ses logs ; écarts rustfmt appliqués, vérifications locked restaurées. Les runs [push 47476015155](https://github.com/CorvusSoftware/CorvusLLM/actions/runs/47476015155) et [PR 47476034011](https://github.com/CorvusSoftware/CorvusLLM/actions/runs/47476034011) sur e16e9ed sont entièrement verts. Revue indépendante non confirmée.

## Limites

Secret Service protège selon la politique du système ; il ne constitue pas une isolation des applications du même utilisateur ou d'un hôte compromis. Pas de preuve de résistance aux logiciels malveillants, d'effacement physique, de zéroïsation complète, de protection anti-dump ou de sandbox. Pas de comptes multiples, contrôle de révocation fournisseur, expiration, budget, attestation, coffre mobile ou multi-fournisseurs actifs. Audit de dépendances, licence tierce, test desktop réel, Keychain/Keystore et revue indépendante requis avant distribution. Ne pas utiliser une vraie clé dans les tests. Les identifiants de service et fournisseurs sont à traiter comme métadonnées non secrètes.

Le [deuxième fournisseur Mistral](MISTRAL_PROVIDER.md) fusionné étend ce contrat avec un compte distinct et une résolution par fournisseur ; les restrictions de cet incrément OpenAI restent applicables à la nouvelle frontière.

Le [profil Anthropic](ANTHROPIC_PROVIDER.md) en revue ajoute un troisième compte distinct, sans extension des permissions ni lecture de clé côté UI.
