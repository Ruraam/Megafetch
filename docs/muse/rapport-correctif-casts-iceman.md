# Correctif casts disk.rs local (Iceman relaye par Rom 2026-12-29)
Seul fichier disk.rs, 4 casts as u64 retires lignes 176/178/180/181,
diff exact transmis, aucune ABI/Statvfs/unsafe.
fmt/clippy OK, 114/114 debug+release --locked.
Git: M disk.rs seul, HEAD 002debb, main intacte, aucun commit/push.
Commit+push sur GO distinct Rom.
