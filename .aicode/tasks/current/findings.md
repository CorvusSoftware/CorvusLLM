# Constats

Le HEAD de départ ne contenait que documentation et marqueurs. rustc, cargo, flutter et dart sont absents de l'environnement de création ; le clonage GitHub local échoue à la résolution DNS. Le connecteur GitHub permet de créer une branche et des objets Git. Les tests distants doivent être consultés avant de considérer la tâche validée.

Les deux événements push et pull_request échouent au fetch par SHA (exit 128). Le retry ne résout pas le problème. Le checkout par référence nommée, suivi d'une vérification stricte de SHA, isole cette hypothèse sans masquer une divergence.
