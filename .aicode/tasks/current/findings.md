# Constats

PR #13 fusionnée, runs 47460316837/47460321841 verts. Le processus autonome doit être reconstruit sans native après les tests natifs. Le probe retourne une preuve éphémère, pas une autorisation ; la nouvelle génération depuis inscription refait la vérification et utilise le digest exact. Choix UI explicitement validé, aucun modèle préféré activé automatiquement. Import et inscription distincts, orphelins possibles ; pas de sandbox, mémoire OS ni annulation coopérative.
