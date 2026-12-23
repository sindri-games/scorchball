<p align="center">
  <a href="https://sindri-games.github.io/scorchball/"><img src="assets/art/title.png" alt="Scorchball — play in your browser" width="100%"></a>
</p>

<h1 align="center">Scorchball</h1>

<p align="center">
  <strong>Arcade football for one couch, four controllers and a very loud crowd.</strong><br>
  First to three wins. Steal the ball, bank it off the boards or set up a teammate.
</p>

<p align="center">
  <a href="https://sindri-games.github.io/scorchball/"><strong>▶ Play in your browser</strong></a>
  &nbsp; · &nbsp; <a href="#kickoff">Controls</a>
  &nbsp; · &nbsp; <a href="#match-modes">Modes</a>
  &nbsp; · &nbsp; <a href="#meet-the-strikers">Strikers</a>
  &nbsp; · &nbsp; <a href="#development">Development</a>
</p>

<p align="center">
  <img src="docs/assist.gif" width="720" alt="Four players at Sunset Bay. Bolt passes down the wing to Rex, who shoots across goal and scores for Blue."><br>
  <em>Sunset Bay · Bolt finds Rex on the wing. One touch to settle it, then straight through the gap.</em>
</p>

## Kickoff

**Playing together?** Choose **Local Multiplayer**. Press **A** or **Start** on each controller to join. P1 and P3 defend the blue goal on the left. P2 and P4 defend red on the right. Pick a striker with **↑ ↓** and press **Y** when ready. The countdown starts as soon as two players are ready.

**Playing solo?** Choose **Play vs Bot** with **X**, **Enter** or a tap. On desktop, you can also hold the mouse button to run toward the cursor and release to shoot.

**On a phone or tablet**, turn to landscape and tap **Play vs Bot**. Drag your left thumb to steer. Hold the blue chevrons to sprint. Tap the gold ball for a quick shot or hold to charge and release on gold. The arrow returns to the title. After a match, tap the left half to play again or the right half for the menu.

The mobile browser build requests a landscape lock. Where the browser declines, rotating upright pauses play until you turn back. Local multiplayer still uses controllers.

| On the pitch | Controller | Solo keyboard |
| --- | --- | --- |
| Move and steal | Left stick or D-pad | WASD or arrows |
| Sprint | Hold LB | Hold left Shift |
| Shoot | Tap A or RB | Tap Space |
| Charge a shot | Hold A or RB, then release | Hold Space, then release |
| Aim and bend | Right stick before and just after release | Steer up or down before release |
| Pass to a teammate | X | Local teams only |
| Rematch | Y | R |
| Return to menu after a match | A or Start | Enter |

> **Release on gold.** The sweet spot is 65–88% charge. A well-timed shot beats a full hold for most strikers. Watch the bar under the ball, especially with Bolt.

**Give and go.** Press **X** in possession to lead the nearest available teammate. A defender can intercept the pass. If your teammate is burning or already carrying a ball, you keep possession. Bots look for open runners ahead of them, too.

**Short a player?** Press **Select** in the lobby to add a bot, up to one per side. Press **B** to back out. Players can also join mid-match with **A** and ready up with **Y**.

## Match modes

Tap a setting on the title screen or use **LB / RB** to cycle modes, **← →** for arenas and **↑ ↓** for strikers. On a keyboard, **Z / C** change modes.

| Mode | How to win |
| --- | --- |
| **Classic** | First to three goals. Watch for falling power-ups and play rebounds off the posts. |
| **Chaos** | Adapt every six seconds as Turbo Run, Super Bounce, Rocket Shots and Giant League take turns. |
| **Multiball** | Three balls, one per player at a time. When one goes in, it returns to its own lane and the other two stay live. |
| **Bomb Ball** | First touch lights a six-second fuse. Passes and steals keep it ticking. Hold it at zero and the other team scores. A loose ball explodes harmlessly. |
| **Tournament** | Win three matches to lift the cup. Start at your chosen arena, then rotate through Classic, Multiball, Bomb Ball, Chaos and a Multiball decider if needed. |

| ![Four strikers choosing abilities on Rooftop](docs/lobby.jpg) | ![Bomb Ball countdown on the lava pitch at Inferno](docs/bomb-ball.jpg) |
| :---: | :---: |
| **Rooftop** · Local lobby | **Inferno** · Bomb Ball |
| ![Giant League active in the Temple arena](docs/chaos.jpg) | ![Tournament match with a cup scoreboard on Frost Lake](docs/cup.jpg) |
| **Temple** · Chaos | **Frost Lake** · Tournament |

Every match ends with a breakdown of goals, kicks and steals. Taking a ball directly from an opponent counts as a steal. Picking up a loose ball doesn’t. Rematches keep your striker picks and reset the stats.

<details>
<summary><strong>What just fell onto the pitch?</strong> Four power-ups explained</summary>

Follow the growing shadow and wait for the sign to land. You have ten seconds to collect it. Classic drops a sign every 5–15 seconds. Chaos speeds up to one every four seconds after the first drop. Multiball and Bomb Ball skip power-ups.

| Pickup | Effect for the next 20 seconds |
| --- | --- |
| Enlarger | Grow bigger and reach farther for the ball. |
| Push Boost | Kick farther, even on a tap. |
| Wind | Blow the ball and players toward the opposing goal. |
| Fireball | The ball bounces off everyone. Opponents it touches run wild for five seconds. |

Hard shots also make the ordinary ball glow. Only the Fireball pickup can set a player alight.

</details>

## Meet the strikers

Every ability works automatically. Humans and bots use the same movement, possession and shooting rules.

| | Striker | Ability | Best used for |
| :---: | --- | --- | --- |
| ![Jet](docs/strikers/jet.png) | **Jet** | 10% faster sprint | Chasing down a breakaway |
| ![Ace](docs/strikers/ace.png) | **Ace** | Four extra speed units below 25% charge | Finishing before a defender closes in |
| ![Bolt](docs/strikers/bolt.png) | **Bolt** | 22% less time to full charge | Hitting gold in tight spaces |
| ![Orbit](docs/strikers/orbit.png) | **Orbit** | 14% less drag on shots | Shooting from deep |
| ![Rex](docs/strikers/rex.png) | **Rex** | Twelve extra speed units at 95% charge or higher | Holding for a big finish |
| ![Bloom](docs/strikers/bloom.png) | **Bloom** | 0.24 extra units of loose-ball reach | Sweeping up rebounds |
| ![Fang](docs/strikers/fang.png) | **Fang** | 0.16 extra units of stealing reach | Pressing the ball carrier |
| ![Pixel](docs/strikers/pixel.png) | **Pixel** | Quicker starts, stops and turns | Changing direction at the last moment |
| ![Nova](docs/strikers/nova.png) | **Nova** | 12% faster with the ball | Dribbling past the last defender |
| ![Echo](docs/strikers/echo.png) | **Echo** | 32% speed boost on the first hard rebound | Banking a shot around a crowded goal |

## Development

[![Scorchball CI](https://github.com/sindri-games/scorchball/actions/workflows/ci.yml/badge.svg)](https://github.com/sindri-games/scorchball/actions/workflows/ci.yml)

Scorchball is a [Sindri](https://github.com/vardirhq/sindri-engine) game. The playable project lives in [assets](assets/). The Rust crate runs the same project headlessly with simulated controllers.

| To change | Start here |
| --- | --- |
| Pitch, cameras, scoreboards and ball lanes | [Scene](assets/scorchball.scene) |
| Title layout, player sprites and match recap | [Weave styles](assets/ui.weave) · [Prefabs](assets/prefabs/) |
| Lobby, mode rotation and scoring | [Match](assets/scripts/match.decay) · [Party](assets/scripts/party.decay) |
| Movement, passing, bot decisions and abilities | [Player](assets/scripts/player.decay) · [Strikers](assets/scripts/strikers.decay) |
| Possession, collisions, pickups and shot heat | [Ball](assets/scripts/ball.decay) · [Power-ups](assets/scripts/powerup.decay) |
| End-of-match statistics | [Recap](assets/scripts/recap.decay) |
| Controller and bot regression tests | [Match tests](tests/a_match_is_played.rs) · [Bot tests](tests/a_bot_plays.rs) |

<details>
<summary><strong>Run the checks locally</strong></summary>

From the repository root, run the headless matches and check the project with the engine revision in [the pin file](.sindri-engine).

```sh
cargo fmt --check
cargo clippy --all-targets
cargo test

git clone https://github.com/vardirhq/sindri-engine ../sindri-engine
git -C ../sindri-engine checkout "$(cat .sindri-engine)"
cargo run -q --manifest-path ../sindri-engine/Cargo.toml -p decay-lsp -- --check .
cargo run -q --manifest-path ../sindri-engine/Cargo.toml -p sindri-cli -- project check .
```

To reproduce the Pages export, run `python3 tools/export_web.py dist --base /scorchball/` with the pinned `sindri-export` on your path. Add the browser player to `dist/pkg` as in [CI](.github/workflows/ci.yml). The page selects a mobile or desktop scene at startup. Both use the same WebAssembly player.

Use `python3 tools/pin_engine.py <commit>` to update the engine revision and Cargo dependencies together. Pull requests run against the pin. Merges to `main` deploy to [GitHub Pages](https://sindri-games.github.io/scorchball/). A nightly build checks compatibility with the engine’s latest `main`.

</details>

<details>
<summary><strong>Origins, art and sound</strong></summary>

Scorchball began as a Unity game. Its earlier Sindri history lives under `games/scorchball` in [vardirhq/sindri-engine](https://github.com/vardirhq/sindri-engine). This repository carries those commits.

The title illustration and arena backgrounds use generated artwork. Original vector drawings supply the striker sprites, pitch markings, goals and match graphics. A [crowd shader](assets/art/crowd.wgsl) animates fans and camera flashes. Power-up signs, shadows and two sound effects came from the Unity project. The original music was omitted because its reuse terms are unverified. See the [texture notes](art/README.md) for provenance.

</details>

<p align="center"><a href="https://sindri-games.github.io/scorchball/"><strong>▶ Play Scorchball</strong></a></p>
