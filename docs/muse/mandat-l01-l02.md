# Mandat L-01/L-02 (prepare Muse 2026-12-29)
Base feat/lot1-core 6a7ab97, CI verte, 116 tests.
L-01 code couleur mort terminal.rs use_color toujours false,
incompatible sanitizer: supprimer code mort OU sanitizer avant
styles confiance, choix justifie, test permanent si couleur activee.
Aucune regression sanitizer, aucun ANSI litteral dans sorties.
L-02 variables/appels sans effet: outermost_id strat.rs,
let _ conflicts cpu.rs, let _ class os.rs, Level::rank model.rs.
Retirer ou justifier conservation documentee. Verifier etat actuel
au code, certains peuvent avoir disparu depuis audit 753f5ee:
rapport dit present/absent par item, aucun retrait aveugle.
fmt/clippy/tests --locked, CI verte cloture, rapport avant
commit/push, revue ChatGPT, GO distinct Rom. Main intacte.
