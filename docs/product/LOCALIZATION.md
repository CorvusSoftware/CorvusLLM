# Internationalisation (i18n)

Le terme multilingue couvre les langues humaines de l'interface et, séparément, les réponses des modèles. Les langages de programmation sont dans [STACK](../architecture/STACK.md).

## Catalogues cibles
| Phase | Locales BCP 47 | Langues |
|---|---|---|
| MVP | en, fr | anglais (source et fallback), français |
| Extension 1 | de, es, it, pt-BR, pt-PT | allemand, espagnol, italien, portugais brésilien et européen |
| Extension 2 | ru, zh-Hans, zh-Hant, ja, ko, ar, hi | russe, chinois simplifié/traditionnel, japonais, coréen, arabe, hindi |

Cette liste est une cible, pas une liste de traductions livrées. Ajouter d'autres locales sans modifier le domaine métier.

## Règles
Flutter gen_l10n/ARB et intl : clés sémantiques stables en anglais, métadonnées et placeholders typés, pluriels ICU, dates/heures/nombres locale-aware. Préférer locale système, choix manuel persistant et fallback en. Ne pas concaténer de fragments traduits, ni traduire identifiants, noms de modèles ou code. Les premiers catalogues en/fr se trouvent dans `apps/flutter/lib/l10n/app_en.arb` et `apps/flutter/lib/l10n/app_fr.arb` ; génération via gen-l10n. La sélection de langue est en mémoire, non persistée à ce stade. Voir [Première interface Flutter](../development/FLUTTER_SHELL.md).

UI RTL (ar), direction de texte mixte, texte long, polices compatibles, accessibilité et captures/tests de widgets. Tester parité des clés et placeholders, fallback, pluriels, RTL, pseudolocalisation ; révision humaine pour les traductions publiées. Un modèle n'est considéré compétent dans une langue qu'après évaluation ; la langue de réponse reste indépendante de la locale UI. Ne pas envoyer de texte à un traducteur distant sans consentement.
