# Constats

PR #5 fusionnée, runs 47359848468 et 47359885866 verts. C ABI synchrone et callbacks d'octets ; stop potentiellement multithread. Le module FFI doit être seul à utiliser unsafe, callback Mutex et arrêt atomique ; la bibliothèque doit être fiable et ne conserver aucun pointeur. Le SDK Rust local est absent. Le crate natif exige une bibliothèque Linux construite via CMake, pas de support mobile.
