# Constats

PR #11 fusionnée ; CI 47439249282/47439254939 vertes. Le catalogue en mémoire distingue inscription et vérification. La persistance doit préserver cette frontière : aucune disponibilité ni autorisation sauvegardée. Réutilisation des protections de core/memory, base séparée et modèle revalidé avant reconstruction ; pas de sandbox ni de signature. Les SDK locaux Rust/Flutter sont indisponibles.
