# ADR 0003 — Coffre système des credentials

Date : 2026-12-05. Statut : proposé (en revue).

## Contexte

Le prototype saisit une clé par message. Les futurs fournisseurs, Companion et Work ont besoin d'un contrat commun pour retrouver des credentials sans les placer dans l'historique, le catalogue, les configurations ou les prompts. La conservation ne peut valoir consentement.

## Décision

Introduire CredentialVault dans core/security, adossé au coffre du système d'exploitation ; commencer par Linux Secret Service avec le backend keyring épinglé et échange chiffré sélectionné. Ne pas inventer de chiffrement applicatif ou de mot de passe maître ni créer de fichier de clés. Un emplacement par fournisseur approuvé, gestion explicite par l'utilisateur, aucune lecture de clé via le protocole de présentation. Les processus d'exécution résolvent le secret après vérification de leur propre autorisation, puis ne le transmettent qu'à la destination fournisseur fixe prévue. Aucun fallback de coffre. Les cibles non prises en charge refusent le stockage.

## Conséquences

La disponibilité dépend d'un service système de confiance et d'une session locale ; environnement vide sauf adresse D-Bus explicitement autorisée pour ce chemin. Les clés et la politique de consentement restent séparées. Secret Service et les permissions du système ne protègent pas nécessairement contre d'autres processus du même UID. Audit et isolation restent requis ; les futurs ponts mobiles devront utiliser Keychain/Keystore ou coffre serveur explicite sans affaiblir les contrats. Le coût de dépendance D-Bus est accepté pour éviter des fichiers de clés et un sous-processus de gestion des secrets supplémentaire. Voir [contrat et validation](../../development/SYSTEM_CREDENTIAL_VAULT.md).
