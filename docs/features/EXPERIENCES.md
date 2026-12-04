# Chat, Companion et Work

## Chat
Conversations, historique local, streaming et annulation, modèles manuels ou Auto, fichiers et multimodalité selon capacités. Préserver messages et erreurs ; pas d'outil non autorisé. Projets regroupent conversations, fichiers et instructions.

Le [contrat de conversation Rust](../development/CHAT_STREAM.md) introduit les tours en mémoire, événements et arrêt coopératif, sans inférence ni persistance.

## Companion
Assistant personnel persistant, configurable (nom, identité visuelle propre, objectif, mémoire, règles, modèles, outils). Planifie et reprend des missions via scheduler ; notifications, journal d'activité et écran pause/arrêt. État visible : actif, en attente, en cours, bloqué, suspendu. Délégation contrôlée à Work/sous-agents avec budget partagé et limites de profondeur. Permissions par ressource/action, confirmation pour opérations sensibles, durée et coût plafonnés. Mémoire modifiable/supprimable avec provenance. Un Companion local peut agir lorsque le runtime est en cours ; sur mobile fermé, un service permanent auto-hébergé ou cloud explicitement configuré est nécessaire pour un fonctionnement continu. Pas de promesse 24/7 sans runtime.

## Work
Missions bornées, plan, étapes, outils, sandbox de code/navigateur, fichiers et livrables. Critères d'acceptation, reprise, annulation, traces, rapport des preuves et des échecs. Pas de boucle agentique illimitée ni de publication externe non autorisée.

## Critères
Chat, Companion et Work utilisent les mêmes politiques et routeur. Les actions sont attribuées à leur agent, permissions et modèle. Tests : reprise après crash, double déclenchement, annulation, budget, refus d'approbation, accès hors périmètre, mode Local sans réseau et erreurs des outils. Toutes ces capacités restent à implémenter.
