# Qualité et refactorisation

## Limites du code maintenu
| Métrique | Cible | Limite dure |
|---|---:|---:|
| Fichier source | 300 lignes | 500 lignes |
| Fonction/méthode | 50 lignes | 80 lignes |

Lignes physiques, blancs/commentaires inclus. Au-delà de la cible : revue et refactorisation si complexité ou croissance ; au-delà de la limite : refactorisation obligatoire avant validation d'une modification concernée. Complexité, duplication ou responsabilités multiples déclenchent un refactor même sous le seuil. Découpage par responsabilité, tests de régression, API préservées. Exceptions justifiées dans docs/ (généré, vendored, données déclaratives indivisibles, contrainte approuvée) ; pas de contournement. Les limites ne s'appliquent pas aux documents Markdown. Objectif : automatiser contrôles de taille avec analyseurs adaptés aux langages ; la CI Rust initiale configure un contrôle physique des fichiers et un seuil Clippy de fonction (métrique distincte) ; le contrôle physique s'étend aux fichiers Dart, C et C++ ; les preuves et contrôles physiques des fonctions restent à compléter. Voir [Première tranche Rust](RUST_FOUNDATION.md).

## Matrice de tests cible
| Frontière | Preuve |
|---|---|
| Dart | widgets, navigation, accessibilité, locales, erreurs de streaming |
| Rust | tests unitaires, contrats, annulation, concurrence, permissions |
| FFI/C++ | ownership, invalid input, libération, stress, sanitizers si possibles |
| Providers | fixtures synthétiques, faux serveurs SSE, rate limit, timeout |
| Persistance | migrations, sauvegarde/reprise, suppression, isolation |
| Companion/Work | reprise, scheduler, idempotence, budgets, approbations, sandbox |
| Intégration | GGUF réel léger autorisé, API simulées, local sans réseau |
| E2E | appareils/OS cibles, UI, performance et crash recovery |

Les tests réseau réels sont opt-in avec secrets de test et budgets ; aucun secret dans fixtures. Mesurer les performances avec matériel, modèle, quantification, paramètres et versions notés. Comparer baseline avant optimisation.

## Quality Gate
PASS : critères et tests requis effectivement satisfaits, revue sans risque critique connu. PARTIAL : preuve importante inaccessible, expliquer ce qui manque. BLOCKED : critère essentiel absent, test requis échoué ou vulnérabilité critique non résolue. Rapporter commande exacte, statut, preuve et limites ; jamais annoncer un succès inventé. Pour la fondation documentaire, contrôler fichiers, liens, arborescence et absence de prétention fonctionnelle. CI Rust initiale : format/lint/test/build et taille fichier ; extension future aux autres stacks, mesure physique des fonctions, sécurité et vérification des liens.
