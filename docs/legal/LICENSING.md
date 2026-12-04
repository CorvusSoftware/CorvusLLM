# Licence et composants tiers

## Licence du projet

Le code original de CorvusLLM est placé sous la **GNU Affero General Public License, version 3 uniquement (AGPL-3.0-only)**, conformément au choix du mainteneur. Le texte intégral de référence figure dans [LICENSE](../../LICENSE). Il n'est ni traduit ni modifié.

Les identifiants SPDX des nouveaux fichiers source originaux doivent être `AGPL-3.0-only` lorsqu'un en-tête de licence est approprié au format. Ne pas remplacer les avis de licence des fichiers tiers. Toute modification du régime de licence du projet nécessite une décision explicite du mainteneur.

## Distribution et services réseau

Préserver avis de copyright, mentions de licence et obligations de fourniture du code source correspondant. Pour les versions modifiées avec lesquelles des utilisateurs interagissent à distance par un réseau, respecter notamment l'obligation de mise à disposition du code source correspondant prévue à l'article 13. Prévoir un moyen d'accès au code source approprié à la distribution ou au service concerné ; vérifier les obligations avant toute publication ou mise en service.

La licence autorise notamment l'utilisation commerciale sous réserve de respecter ses conditions ; elle ne dispense pas de celles applicables aux composants tiers. Le texte de LICENSE fait foi, pas ce résumé.

## Dépendances et modèles

- Examiner les licences et la compatibilité des dépendances, du code importé, des bibliothèques liées, des assets et des outils avant intégration ou distribution.
- Conserver les avis et mentions obligatoires des composants tiers ; produire un inventaire et une SBOM avant publication.
- Les poids GGUF, tokenizers, datasets, modèles téléchargés, API distantes et contenus générés ne deviennent pas automatiquement AGPL-3.0-only. Vérifier leurs licences, restrictions de redistribution et conditions d'utilisation séparément.
- Ne pas redistribuer de poids sans autorisation et ne pas inclure de clés API ni de données personnelles.
- Documenter les incompatibilités et les décisions dans docs/ ; bloquer une intégration dont la compatibilité est incertaine jusqu'à résolution.

## Source du texte

Le texte de LICENSE provient du [modèle AGPL-3.0 de Choose a License](https://github.com/github/choosealicense.com/blob/gh-pages/_licenses/agpl-3.0.txt), dont seules les métadonnées YAML propres au site ont été retirées. La [Free Software Foundation](https://www.gnu.org/licenses/agpl-3.0.html) publie le texte de la licence.
