# Constats

PR #10 fusionnée et runs 47435650208/47435659974 verts. Le routeur exige disponibilité, capacités, contexte et autorisation. Le catalogue ne doit pas les inventer : enregistrement indisponible jusqu'à vérification explicite par adapter de confiance. ring 0.17.14 est déjà verrouillé. Import via copie et hard link sans remplacement ; fichier et ancêtres fiables, pas de sandbox, pas de validation complète GGUF ni de licence vérifiée.

CI 47437404809/47437412273 : erreur clippy::format_collect sur import.rs:124 ; même motif dans helper de test. Écriture directe préallouée, aucun lint désactivé. Tests d'import conservés.
