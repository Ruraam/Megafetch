# Mandat lot design + i18n MegaFetch (Muse 2026-12-29)
Base main 9bd88c3 v0.1.0, branche feat/design-i18n.
Design terminal: couleurs sobres, sanitizer donnees AVANT styles
confiance, NO_COLOR et TERM=dumb respectes, non-tty sans couleur,
alignement propre, logo stratigraphique sobre, aucune animation,
cout rendu mesure autosobriete preservee.
i18n: sortie terminal langue systeme LC_ALL/LANG, fr si fr_*,
anglais sinon, catalogues FR/EN dans code zero dependance,
option --lang fr|en explicite. JSON/AI cles anglaises stables
inchangees, schema inchange, redact inchange.
Tests permanents: sanitizer+styles, NO_COLOR, non-tty, fr/en,
valeurs hostiles neutralisees, aucun ANSI litteral donnees.
fmt/clippy/tests --locked CI verte, rapport avant commit/push,
revue ChatGPT, GO distincts Rom fusion puis v0.1.1.
