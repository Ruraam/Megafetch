# Qualification S24+ PRoot (rapport Iceman 2026-12-29, resume Muse)
Base aece429 worktree propre, binaire aarch64 gnu 723296 octets
SHA256 3b7ebe5b, rustc 1.85.1 LLVM19.1.7 Debian 13 trixie.
FFI PROUVEE aarch64: symboles statvfs/uname GLIBC_2.17, sondes
utilisees, uname repli procfs refuse 6.1.157-android14-11,
statvfs total 496469258240 free 150159294464.
JSON n=5 wall med 4334 us collect med 1791 render 45 rss interne
1800 KiB subprocess 0. Terminal med 3991 us 0 ANSI. AI 507/512.
Redaction fail-closed prouvee. Tests 116 debug+release.
Limites: modele S24+ declare non prouve guest, CPU model INCONNU,
rss externe cumulatif, schema valide parse+cles (validateur
ci/validate_schema.py non utilise par Iceman, a signaler revue).
Rapport complet dans le fil.
