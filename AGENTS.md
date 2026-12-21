# Scorchball

Sindri's local-multiplayer genre showcase: couch football for two to four
pads, ported from an earlier Unity project. It is where playing together on one
screen is proven: pads read by player slot, joining and leaving mid-game, and
players made from prefabs. Read README.md for the controls and how to run it.

- The game is scene data, prefabs, Weave UI and Decay in `assets/`. Keep
  gameplay there; the Rust crate is only the headless test harness and holds
  no game code.
- Build against the engine commit in `.sindri-engine`. Move it only with
  `python3 tools/pin_engine.py <commit>`, which updates Cargo.toml too.
- Before pushing, run `cargo test`, and with the engine's tools at the pinned
  commit, `decay-lsp --check .` and `sindri project check .` (see README.md).
- For engine behaviour, Decay and the scene format, read the engine's
  `AGENTS.md`, `docs/scripting.md` and `decay/LANGUAGE.md` at the pinned commit.
- A gap Scorchball finds is closed in vardirhq/sindri-engine, generally, never
  shaped around this game. Then move the pin.
