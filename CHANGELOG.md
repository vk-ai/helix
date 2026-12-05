# Changelog

All notable changes to Helix are documented here. Format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
Helix versions follow [SemVer](https://semver.org/).

## [Unreleased]

### Added

- CLI `helix plot commit|list|rewind|status` for content-addressed plot snapshots under `plots/<id>/.helix/commits/` (backed by helix-memory).

- CLI `helix atlas list|pin|unpin|verify` for digest-pinned tools in `atlas/pins.json`.
  `helix hands run` classifies modules: trusted pins run unrestricted (unless fuel is set);
  unsigned or drifted tools are marked untrusted and receive the default fuel cap.

- CLI `helix hands run` wires the Wasmtime Hands host (plot-scoped FS only,
  deny-by-default WASI, optional fuel). Guest sees only `/plot`. (helix-hands
  crate already existed.)

- CLI `helix token issue|attenuate|verify|show` talks to helixd for shrink-only
  capability tokens. Rights can only be reduced on attenuate; daemon MAC key is
  ephemeral. (helix-cap crate and /v1/tokens endpoints already existed.)

- Committed `Cargo.lock` for reproducible workspace builds (repo hygiene).

- Workshop-only Apprentice (`helix-apprentice`): `helix apprentice propose|execute|select|status`
  ranks a fixed sandbox (echo, count_words, upper), runs it without a host shell,
  and writes the selected note under `memory/tools/`. Hearthside and desk are refused.
  Reliquary is never opened.

- Browser adapter (`helix-browser`): dedicated profile under `~/Helix/browser/profile`,
  loopback pane at `/browser`, `helix browser open|resume|status|pane`. Challenge
  URLs pause for a human; there is no CAPTCHA solver in core
- Loopback desk page (`helix-desk`): helixd serves `/desk` and `/v1/desk` for
  Ask banners, Reliquary names (never values), and Chronicle tail
- First plot-scoped file adapter: `helix files ls|read|write|delete` operates only
  under the active plot (same root Hands preopens at `/plot`); rejects `..`,
  absolute paths, and `.helix`; no host shell

### Fixed

- CI: `cargo fmt --check` on `helix-cli` Hands run path (map_err chain wrapping)

- CI: `cargo fmt --check` in `helix-browser` (challenge status line and pane assertion wrapping)

- CI: `cargo fmt --check` across workspace crates after the desk slice
- Clippy `-D warnings`: needless `return` in `helix-cap`, redundant `matches!` in loom tests
- `plot_resolve` rejects absolute paths (e.g. `/etc/passwd`) before stripping separators

## [0.1.0] - 2026-09-13

### Added

- Workspace crates: `helixd`, `helix-cli`, `helix-protocol`, `helix-charter`, `helix-memory`
- `helix init`, `helix status`, `helix ask`, `helix charter`
- Loopback-only HTTP daemon (`127.0.0.1:7420`)
- Charter packs: hearthside, desk, workshop
- Home layout under `~/Helix`
- File-based memory directories (episodes, playbooks, tools, prefs)
- Ollama generate path when a local runtime is available
