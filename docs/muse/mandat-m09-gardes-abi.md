# Mandat M-09 gardes ABI unsafe (prepare par Muse 2026-12-29)
Base feat/lot1-core b2fa742, CI verte, 114 tests.
Source: M-09 audit 753f5ee, probe/disk.rs, probe/os.rs.
1. Offsets: ajouter assertions compile-time offset_of! sur champs
   utilises Statvfs et UtsName, en plus des size_of 112/390.
2. musl: arbitrer honnetement. Soit prouver ABI musl (layout
   documente + test) et corriger commentaires, soit ajouter
   target_env="gnu" a la garde et musl passe INCONNU. Aucune
   activation par analogie. Rapport doit justifier le choix.
3. Message erreur disk.rs:51 code en dur bionic/Termux: rendre
   exact selon cible reelle, jamais affirmer desactive si actif.
Tests permanents, fmt/clippy/tests debug+release --locked, CI verte
exigee pour cloture. Rapport avant commit/push, revue ChatGPT,
GO distinct Rom. Aucun autre perimetre, main intacte, lots 2-4 hors.
