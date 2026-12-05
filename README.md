# Helix

**A local-first personal agent OS.**

Helix runs on your machine. A frozen language model plans; tools run only with
capabilities you issued; secrets stay in the OS keychain; memory is files you
can open, edit, and delete. The model never sees API keys or passwords.

> Status: **early slice**. Daemon, CLI, charter packs, Loom, memory write,
> preferences, Reliquary, Ask grants, capability tokens (CLI + daemon),
> Switch, Hands, Atlas, plot commits, plot files, mail, desk page, and browser
> profile pane work today. Workshop Apprentice is optional and off the default path (workshop pack only).

[Architecture](docs/ARCHITECTURE.md) · [Threat model](docs/THREAT-MODEL.md) ·
[Install](#install) · [Security](SECURITY.md) · [Contributing](CONTRIBUTING.md)

Clone and build from source (`cargo install --path crates/helix-cli` and
`crates/helixd`). Run `helix init`, start `helixd` on loopback, then `helix status`.

Capability tokens (shrink-only; start helixd first):

```bash
helix token issue --rights plot.read,local.model --ttl 3600
# copy the JSON token
helix token attenuate '<json>' --keep plot.read
helix token verify '<json>' --require plot.read
helix token show '<json>'
```

Plot commits (content-addressed snapshots of the active plot):

```bash
helix init
helix plot commit -m "note v1"
helix plot list
helix plot status
helix plot rewind <12-char-prefix>
```

Hands (Wasmtime host; plot-scoped FS only, deny-by-default WASI):

```bash
helix init
helix hands run path/to/module.wasm --plot default
# optional: --fuel 1000000
# guest sees only /plot; no network, no ambient env, no $HOME
```

Workshop Apprentice (workshop pack only; sandbox tools; no Reliquary):

```bash
helix charter set workshop
helix apprentice propose "count words in a note"
helix apprentice execute count_words --input "one two three"
helix apprentice select count_words
helix apprentice status
```

Notes land in `~/Helix/memory/tools/`. Hearthside and desk refuse the command.

Browser adapter (desk+ packs only; no CAPTCHA solver):

```bash
helix charter set desk
helix browser open "https://example.com/notes"
helix browser open "https://example.com/login?captcha=1"
helix browser resume
helix browser status
helix browser pane
```

Profile files live under `~/Helix/browser/profile`. The pane is
`http://127.0.0.1:7420/browser`. Dual-licensed MIT OR Apache-2.0.
