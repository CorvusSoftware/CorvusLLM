# Sécurité et confidentialité

Menaces principales : fuite de conversations/clés, prompt injection, fichiers malveillants, SSRF, exécution de code, abus de permissions, consommation incontrôlée, erreurs natives et attaques supply chain.

## Exigences
- Local-first : aucune télémétrie ni transfert implicite ; consentement granulaire, destination et données expliquées. Mode Local strict, y compris embeddings/voix ; test réseau négatif.
- Secrets : Keychain/Keystore ou coffre serveur ; redaction des journaux, rotation, jamais en Git. Chiffrement transport distant et stockage sensible selon threat model ; export et suppression vérifiables.
- Outils : allowlist par agent/mission, principe du moindre privilège, confirmation avant envoi/publication/achat/suppression ou changement de droits, revue des paramètres. Les sorties de sites/fichiers/outils sont données non fiables.
- Isolation : sandbox non privilégiée, réseau et mounts limités, quotas CPU/RAM/disque/temps, aucun socket Docker/hôte exposé, nettoyage. Évaluer VM/microVM si adversaire non fiable ; conteneur seul ne constitue pas une garantie.
- Réseau : validation URL, DNS/IP et redirections, blocage metadata services et cibles privées par défaut côté serveur, exception explicite et bornée pour endpoints LAN utilisateur.
- GGUF/fichiers : vérifier format, taille, intégrité, licence, limites et chemin canonique ; pas d'extraction arbitraire, parser non fiable isolé si possible.
- Dépendances et releases : versions verrouillées, audit, SBOM, signatures et provenance à mettre en place ; procédure de divulgation à établir avant publication.

Les journaux d'audit contiennent métadonnées nécessaires et redaction, pas le contenu complet par défaut. Définir modèle de menaces détaillé par frontière avant activation des outils sensibles. Tester refus et chemins d'échec. Pas d'affirmation de conformité ou certification sans preuve.

## Prototype API Flutter
Voir [liaison API Flutter](../development/FLUTTER_API_CHAT.md) : consentement par message, clé éphémère via stdin, destination fixe et pas de stockage par le chemin éphémère. Le client et le processus doivent être fiables ; aucune authentification IPC, isolation OS ni effacement garanti des secrets en mémoire. Revue indépendante requise avant distribution.

## Historique local
Le [stockage SQLite](../development/SQLITE_HISTORY.md) fusionné ne contient aucun champ de credential ; le texte peut contenir des secrets saisis. Base non chiffrée, permissions privées Unix, révisions atomiques et suppression logique. Effacement physique, sauvegardes, rétention, consentement de conservation et audit restent ouverts. Le répertoire doit être fiable.

La [liaison historique Flutter](../development/FLUTTER_HISTORY.md) fusionnée enregistre seulement des copies explicites, avec avertissement de base non chiffrée. Aucun transfert des archives au fournisseur, aucune clé dans le protocole. Les messages peuvent contenir des secrets ; le processus et le répertoire doivent être fiables. Suppression logique confirmée par l'utilisateur, pas d'effacement physique garanti.

## Import GGUF
Voir [catalogue et import](../development/MODEL_CATALOG.md) : copie bornée, checksum attendu de source fiable, destination privée, publication sans écrasement. Un checksum ne prouve ni provenance cryptographique signée ni sécurité du parseur. Le registre ne déclare pas les capacités par défaut. Isolation, validation complète GGUF, quotas et audit restent requis.

La [persistance du catalogue](../development/CATALOG_PERSISTENCE.md) en revue ne restaure aucune autorisation ni vérification antérieure. Revalidation SHA-256 des poids locaux, répertoire de confiance, base privée non chiffrée, aucun champ de credential. Le digest ne suffit pas à établir la compatibilité ou la sécurité d'un modèle.

La [vérification native GGUF](../development/GGUF_COMPATIBILITY.md) ne manipule aucun message utilisateur et n'accorde aucune permission distante. Elle exige une inscription locale et un contrôle d'intégrité avant le chargement ; l'absence de sandbox et de limites mémoire OS reste une restriction importante.

Le [gestionnaire Flutter](../development/FLUTTER_MODEL_MANAGER.md) fusionné vérifie les inscriptions locales avant sélection et avant chaque génération. Pas de fallback cloud, pas d'autorisation persistée, chemins de configuration de confiance et stderr non fiable ignoré. Le chargement de poids non fiables reste interdit hors isolation adéquate ; sandbox et limites mémoire OS ouvertes.

## Coffre système
Le [coffre système des clés](../development/SYSTEM_CREDENTIAL_VAULT.md) en revue utilise uniquement Secret Service sous Linux, refuse les bus non locaux et n'expose aucune lecture au protocole UI. Les clés ne vont ni dans SQLite ni dans les prompts. Consentement cloud vérifié avant résolution, pas de fallback. Coffre système et session de confiance nécessaires ; même UID, mémoire runtime, révocation fournisseur, isolation et audit restent hors garantie.

Le [coffre système](../development/SYSTEM_CREDENTIAL_VAULT.md) est fusionné. Le [deuxième fournisseur](../development/MISTRAL_PROVIDER.md) en revue exige une destination fixe liée au fournisseur choisi et une clé de coffre séparée. Changer de fournisseur efface les champs précédents ; aucun fallback ni autorisation réutilisée. Les politiques de rétention distantes restent propres aux fournisseurs.

Le [profil Anthropic](../development/ANTHROPIC_PROVIDER.md) en revue conserve l'autorisation ponctuelle, la destination fixe et le compte de coffre distinct. Les événements d'outils/raisonnement sont refusés ; aucune clé ni erreur privée n'est affichée. Pas de fallback distant en Local.

Le [profil Gemini](../development/GEMINI_PROVIDER.md) en revue utilise un hôte fixe et un identifiant de modèle borné validé avant accès au coffre. Clé uniquement en en-tête sensible. Aucun outil ou raisonnement interprété, aucune réutilisation de consentement.
