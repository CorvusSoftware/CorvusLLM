# Pont Rust/C++ GGUF

Objectif : crate native opt-in, C ABI v1, liaison conversation/routage, UTF-8, arrêt et erreurs. Risque DEEP : FFI, callbacks, durée de vie, modèle fiable. P0 tests UTF-8, CTest, Rust→GGUF réel, permission, état terminal et panic ; P1 format/lint/build Rust et Flutter. Aucun changement UI, aucune nouvelle dépendance externe Rust. Générer Cargo.lock via CI, restaurer locked. Revue indépendante requise.
