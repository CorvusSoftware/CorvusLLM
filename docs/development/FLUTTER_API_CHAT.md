# Liaison Flutter avec le fournisseur API

Incrément fusionné (PR #8), prototype Linux. Local reste le mode initial, même si le fournisseur API est configuré, et une nouvelle conversation revient en Local. Le panneau modèle propose le mode Cloud uniquement si le processus de confiance est configuré. Le bouton d'envoi ouvre alors un dialogue par message : texte exact, destination api.openai.com, identifiant du modèle fourni par l'utilisateur, clé masquée et avertissement de frais. Fermer le dialogue n'envoie rien. Aucun historique, fichier, outil, mémoire ou fallback automatique.

## Contrats

- `core/bridge/src/cloud.rs` valide une enveloppe JSON v1 bornée (mode cloud, consentement vrai, identifiant, clé et prompt). Les champs supplémentaires, consentement absent ou faux et données invalides sont refusés avant le réseau. L'enveloppe provient d'un client local de confiance ; ce n'est pas une authentification IPC.
- `core/bridge/src/bin/cloud.rs` utilise le routeur et PreparedRequest existants ; destination HTTPS fixe, une requête par processus et modèle exact, aucune redirection, proxy ni retry. Le plafond de contexte du catalogue est une limite de requête initiale, non une capacité vérifiée du fournisseur. Les limites et erreurs de l'adaptateur restent celles de [API_PROVIDER](API_PROVIDER.md).
- `apps/flutter/lib/features/chat/process_transport.dart` réutilise le transport borné et l'arrêt du processus pour les deux moteurs. L'enveloppe (clé incluse) passe par stdin, jamais argv, environnement, fichier ou journal. Les octets de l'entrée Dart sont écrasés après écriture ou nettoyage, sans garantie d'effacement des chaînes ou copies en mémoire des runtimes. Le chemin éphémère reste disponible ; le [coffre système](SYSTEM_CREDENTIAL_VAULT.md) fusionné ajoute une alternative explicitement choisie par message. Le processus et son chemin doivent être de confiance. La fin du processus n'annule pas les frais ni l'envoi déjà effectué.
- `apps/flutter/lib/features/chat/cloud_consent_dialog.dart` et `apps/flutter/lib/features/chat/chat_session.dart` séparent la sélection de mode de l'autorisation ponctuelle : un moteur cloud à usage unique est créé après confirmation. Le mode Local n'utilise jamais ce moteur. Annuler la confirmation conserve le brouillon. Aucun endpoint personnalisé ou catalogue de modèles vérifié.

## Configuration de développement

Depuis la racine : `cargo build --locked -p corvus-bridge --bin corvus-cloud`, puis `export CORVUS_CLOUD_RUNNER="$PWD/target/debug/corvus-cloud"`. Le prototype Flutter détecte cet exécutable uniquement sous Linux. Pour GGUF, conserver la configuration de [liaison locale](FLUTTER_LOCAL_CHAT.md). Aucun token n'est nécessaire pour les tests.

## Validation

Quatre tests Rust du parseur, un test du processus réel sans consentement, trois tests Dart (mode/autorisation, abandon et confirmation). Les tests UI injectent un moteur de test ; les tests du fournisseur existant utilisent un serveur HTTP loopback. Aucun appel API public, clé réelle ou coût engagé. La CI Rust/Flutter/native complète doit rester verte. Le verrou Cargo a été généré par Cargo dans le run 47421598419, repris exactement depuis sa sortie. Le bootstrap a signalé uniquement le verrou non versionné ; contrôles locked restaurés. Les runs [push 47421741403](https://github.com/CorvusSoftware/CorvusLLM/actions/runs/47421741403) et [PR 47421784435](https://github.com/CorvusSoftware/CorvusLLM/actions/runs/47421784435) sont verts sur fc240cb. Revue indépendante sécurité/transport non confirmée. Pas de preuve de connexion publique, de packaging mobile, de gestionnaire de secrets, de facturation/budgets, de catalogue vérifié ni de contexte multi-tour. Ces limites sont des jalons ouverts.

Le coffre système fusionné étend l'enveloppe sans supprimer le champ key historique : credential=vault est mutuellement exclusif et résolu par Rust uniquement après tous les contrôles de consentement. Voir [coffre système](SYSTEM_CREDENTIAL_VAULT.md).

Le [fournisseur Mistral AI](MISTRAL_PROVIDER.md) fusionné introduit le choix explicite de la destination et le compte de coffre correspondant, sans fallback.

Le [fournisseur Anthropic Claude](ANTHROPIC_PROVIDER.md) en revue utilise le même dialogue avec destination spécifique et une clé de coffre séparée.

Le [fournisseur Gemini](GEMINI_PROVIDER.md) en revue étend le choix explicite, le compte de coffre et le contrôle de l'identifiant de modèle avant transfert.
