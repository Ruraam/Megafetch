<p align="center">
  <img src="assets/megafetch-logo.svg" width="420" alt="MegaFetch logo">
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Rust-stable-D98E4A?style=flat-square&logo=rust&logoColor=white" alt="Rust">
  <img src="https://img.shields.io/badge/Dependencies-zero-E8B25A?style=flat-square" alt="Zero dependencies">
  <img src="https://img.shields.io/badge/License-GPL--3.0-B87333?style=flat-square" alt="GPL-3.0">
  <img src="https://img.shields.io/badge/Release-v0.1.1-D98E4A?style=flat-square" alt="v0.1.1">
  <img src="https://img.shields.io/badge/Network-none-E8B25A?style=flat-square" alt="No network">
</p>

---

*English | [Français](README.fr.md)*

**Every layer. No invented numbers.**
**M**easured · **S**tacked · **G**uaranteed · **A**gent-ready

MegaFetch is a **stratigraphic system explorer**. It maps the real layers of a machine
— host, kernel, nested environments (PRoot, UML, Termux, containers, VMs), shell,
terminal — as a proven graph, with provenance attached to every reported field.

Not another fetch:

- **Stratigraphy**: layers and relationships are proven, not guessed. What the
  current process cannot observe stays explicitly unknown.
- **Provenance**: every field carries a level — `MESURÉ` (measured), `LU` (read),
  `DÉCLARÉ` (declared), `INCONNU` (unknown) — plus its source, method, and limits.
- **Contradictions are shown**, never silently arbitrated.
- **Self-sobriety**: MegaFetch measures its own cost (time, subprocesses, memory)
  and reports it. Standard collection uses zero subprocesses.
- **Agent-ready**: versioned JSON, bounded AI context (`--ai --budget`), and
  fail-closed allowlist redaction (`--redact`).

## Status

**Gate 0 frozen on 2026-12-23.** Concept, architecture, and sequencing are fixed in
[docs/porte-0.md](docs/porte-0.md) (French).

**Lot 1 (stratigraphic core) delivered for v0.1.0.** Lot 1 implements `/proc`/`/sys`/env/`statvfs`
probes (0 subprocesses in standard collection), a provenance model (`MESURÉ/LU/DÉCLARÉ/INCONNU`)
with explicit state (`known/unknown/conflict`), a multi-layer stratigraphic graph, explicit conflicts,
a visibility boundary, self-sobriety, terminal/JSON/`--ai --budget` output, and fail-closed
allowlist `--redact`.

**Platform scope (lot 1, targeted qualification):** Linux GNU x86_64 and aarch64 (gnu ABI guard).
Observed in targeted qualification on Debian x86_64 (i7-860) and Debian under PRoot/Termux (S24+).
**Native Termux (Bionic) is not supported by lot 1:** on unqualified targets (musl/bionic/native Termux),
`statvfs`/`uname` FFI calls are disabled by ABI guards and affected fields remain `UNKNOWN` with an
explicit reason (no guessed values, no activation by analogy). **UML/PRoot:** observed in targeted
qualification, not qualified as guaranteed support; the visibility boundary remains explicit.

JSON schema: [docs/schema-v1.md](docs/schema-v1.md). Qualification/limits:
[docs/lot1-bis-qualification.md](docs/lot1-bis-qualification.md) and
[docs/audits-muse/](docs/audits-muse/).

Frozen decisions: stable Rust, zero external Cargo dependencies, root never required,
no network, no telemetry. Targets (5 ms / 1 MiB RSS / 0 subprocesses) are measured
goals, not promises.

## Build & usage

```sh
cargo build --release --locked -p megafetch-cli
./target/release/megafetch
./target/release/megafetch --json
./target/release/megafetch --ai --budget 900
./target/release/megafetch --redact envelope,system.os_name,kernel.name
./target/release/megafetch --lang en
```

Terminal output language is auto-detected (`LC_ALL` > `LC_MESSAGES` > `LANG`, `fr_*` => French, otherwise English) and can be forced with `--lang fr|en`.

Color policy: ANSI styles are emitted only on a TTY when `TERM` is not `dumb`; `NO_COLOR` disables styles only when it is present and non-empty (an absent or empty `NO_COLOR` does not disable colors).

## License

GPL-3.0 — see [LICENSE](LICENSE).
