# Scorchball

First to three wins. Choose from five arenas and ten strikers. Play against
a bot or bring two to four pads for a couch match on a single screen.
Scorchball started as a Unity game and is Sindri’s local multiplayer showcase.

## Match setup

Play immediately for a Classic rooftop match. To customize the game, tap
the three settings on the title screen or use these shortcuts.

| Choice | Gamepad | Keyboard |
| --- | --- | --- |
| Arena | D-pad left or right | Left or right arrow |
| Match mode | LB or RB | Z or C |
| Player 1 | D-pad up or down | Up or down arrow |

Rooftop, Sunset Bay, Inferno, Frost Lake and Temple all have the same
dimensions. Each player can pick a different look in the local lobby.
Striker abilities apply automatically to humans and bots. Rematches keep
the picks. Check the title screen or the cards in the local lobby.

| Striker | Ability |
| --- | --- |
| Jet | Sprints 10% faster. |
| Ace | Adds four speed units to shots below a quarter charge. |
| Bolt | Reaches full charge 22% sooner. |
| Orbit | Shots lose speed more slowly with 14% less drag. |
| Rex | Adds twelve speed units at 95% charge or higher. |
| Bloom | Reaches 0.24 units farther for loose balls. |
| Fang | Reaches 0.16 units farther to steal from an opponent. |
| Pixel | Accelerates, turns and stops more quickly. |
| Nova | Moves 12% faster with the ball. |
| Echo | Gains 32% speed on the first hard rebound of a shot. |

**Chaos** changes one rule every six seconds. Watch the countdown for
Turbo Run (faster players), Super Bounce (less ball friction and livelier
banks), Rocket Shots (harder kicks) and Giant League (everyone grows).
The cycle repeats, with power-ups dropping every four seconds after the
first drop. Classic keeps the usual power-up timing and physics.

**Multiball** puts three balls on the pitch. Carry one at a time. Each ball
has its own possession ring, charge meter and aftertouch. A scored ball
returns to its starting lane while the other two stay live.

**Bomb Ball** starts a six-second fuse on first touch. Steals and passes
keep it ticking. Hold the ball at zero and the other side gets a point.
A loose ball explodes harmlessly. A normal goal still counts and resets
the fuse. Bomb Ball and Multiball both play without power-ups.

**Tournament** is a best-of-five series starting at your selected arena.
Win three goals to take a match and three matches to take the cup. The
arena advances after each match. Play Classic, Multiball, Bomb Ball,
Chaos and a Multiball decider as needed. Players keep their strikers
between matches. A rematch after the final starts a new series.

## Playing it

- **Local multiplayer** — press A or Start on each pad to join. Odd slots
  defend the blue goal on the left. Even slots defend red on the right.
  Use D-pad up or down to change strikers and Y to ready up. A countdown starts
  when two are ready. Select adds a bot in the lobby. B returns to the menu.
- **Play vs Bot** — click or tap the button, press Enter or press X on a pad.
  You play Blue. On a keyboard use WASD or arrows to move, left Shift to
  sprint and Space to shoot. With a mouse or touch, hold to run toward a
  spot, drag to aim and release to shoot.
- **On the pitch** — move with the left stick or D-pad, hold LB to sprint
  and run into the ball to take it. Tap A or RB to shoot toward goal.
  Hold and release in the gold zone for extra power. Aim manually with
  the right stick and keep steering briefly after a shot to bend it.
  Use the boards to bank a shot around a defender.
- **Match recap** — compare goals, kicks and steals at the final whistle.
  Taking the ball directly from an opponent counts as a steal. Collecting
  a loose ball does not. Stats reset between matches, including in a cup.
- **Next round** — press Y or R to rematch with the same players. A, Start,
  Enter or a tap returns to the menu. Escape leaves a match. Players can
  join during play and ready up with Y. Unplugging a pad removes its player.

A bot looks at the pitch about four times a second and acts on what it saw,
so it reacts a little late and its shots are a little off, as a person's are.
Each look it decides whether to attack with the ball, support a teammate,
defend goal-side, or chase a loose ball it can reach first. Bots now choose
from the same move set as a human rather than receiving AI-only advantages:
they sprint in short bursts when there is ground to cover, choose how long to
charge a shot from the situation, and sometimes add imperfect aftertouch. The
actual movement, kick force, aftertouch window, physics and possession rules
are shared with human players. They do not read the scorch meter or predict
post rebounds; those simply happen through normal play. Bots still do not pass,
pick up power-ups on purpose, or vary in difficulty.

The ball rebounds from posts and boards. After a goal the ball returns to
the centre spot, the crowd on the scoring side jumps and the stands light up.

## Power-ups

Every 5 to 15 seconds a signpost drops out of the sky. Its shadow marks where
it will land, growing as it falls, and it sticks in the grass with a thud.
Walk into it for what the sign shows; left alone it goes after ten seconds.

- **Enlarger:** you grow for 20 seconds, and reach the ball from further away.
- **Push Boost:** your kicks go much further for 20 seconds.
- **Wind:** for 20 seconds the pitch blows towards the other team's goal.
- **Fireball:** the ball burns for 20 seconds. It cannot be held, bounces off
  whoever touches it, and sets alight anyone on the other team, who then runs
  wild for five seconds. This remains distinct from ordinary shot heat, which
  is visual feedback and does not change possession or hurt players.

## What it is made of

There is no game code. The game is `assets/`:

- `scorchball.scene`: the pitch, goals, scoreboard, ball and on-screen text.
- `ui.weave`: the responsive title presentation, including hover/active states
  and a compact narrow-screen composition.
- `prefabs/title.prefab`: title structure and real UI button hit targets.
- `prefabs/`: players, the marker over their heads, power-ups, and the title UI.
- `scripts/title.decay`: title choices and transition into the lobby.
- `scripts/match.decay`: joining and leaving, ready-up, the countdown, the score,
  sprint/goal feedback, power-up spawns, bot-mode handoff and the wind.
- `scripts/player.decay`: walking, sprinting, skins, readying, charged kicking,
  short-lived aftertouch, growing and burning, and the player-like bot brain.
- `scripts/ball.decay`: possession, kicks, aftertouch, accumulating shot heat,
  hard-shot feedback, goal-post rebounds, fire, goals and bank shots.
- `scripts/powerup.decay`: a signpost falling, landing, and what it gives.

It uses, with no Rust of its own: pads read by **player slot** (`Gamepad`),
**prefabs**, **Weave** responsive UI, pointer-aware **UI buttons**, **sprite
animation** for the ten characters' four-way walks and silly-fast sprints,
**2D physics** so players bump into each other, **signals** between scripts,
**flecks** for sprinting, celebrations, fire, hard shots and accumulated ball
heat, **camera shake** for goals and impacts, **sounds**, and **screen text**.

## Changed from the Unity version

- A real title screen now leads into local or bot play instead of dropping
  straight into the prototype lobby.
- Players can sprint with the left bumper; it speeds both movement and the
  existing walk animation, deliberately exaggerates the animation speed, and
  kicks up flecks while at sprint pace. Bots use the same sprint multiplier in
  short, situation-driven bursts rather than getting a separate AI speed.
- Kicks can be charged by holding the right bumper. Players also get a brief
  fading aftertouch window after release; bots choose an imperfect correction
  through that same window. Strong shots get extra impact feedback, shots just
  outside the goal mouth rebound from the posts, and repeated hard strikes
  visibly heat the ordinary ball until it cools.
- Goals add a short player-centered celebration burst on top of the existing
  GOAL callout, camera hit and score update.
- Up to four players rather than two; odd slots play for Blue, even for Red.
- Possession, pickups and the Enlarger's reach are decided by distance rather
  than colliders, because a Sindri collider does not scale with its entity.
- Fireball can come up. The Unity spawner's `Random.Range(1, 4)` excluded it.
- Push Boost wears off after 20 seconds rather than lasting the whole match.
- An unready player stands 1.75 times normal size rather than 2.5, so the
  lobby still shows the pitch.
- No music. The Unity project's three tracks are other people's work under
  terms this repository has not checked, and the engine's MP3 support is an
  exception the dependency policy would rather not grow; add an OGG with
  `Audio.loop` in `match.decay` once one is cleared.
- The RPG Maker character sheet (`actor110.png`) and the unused test art were
  left out.

## Checked, not just run

`tests/a_match_is_played.rs` plays with pads it presses itself: two join on
their own sides, ready up and kick off; Blue takes the ball, dribbles and
scores; a sign cannot be taken until it lands; unplugging a pad takes its
player off; every power does what it says; and a Fireball sets an opponent
running wild until it burns out.
`tests/a_bot_plays.rs` adds a bot with Select, which readies itself and scores
on a player who stands still, and has two bots play until one scores. `src/lib.rs`
is the harness that plays it without a window, built from the same public
pieces a host uses.

## Art and sound

The title illustration and arena backgrounds in `assets/art/` are generated artwork.
The new player sheets, pitch markings, goals and match graphics are original
vector drawings rendered to sprites. The crowd shader animates individual
fans and camera flashes. The power-up signs, shadows and two sound effects
come from the Unity project. See `art/README.md` for the original textures.

## Development

Scorchball is a [Sindri](https://github.com/vardirhq/sindri-engine) project:
the game is `assets/` (its scene, prefabs, Weave UI and Decay), and `src/`
with `tests/` is the headless harness that plays it. It builds against the
engine commit in `.sindri-engine`; `python3 tools/pin_engine.py <commit>`
moves the pin.

```sh
cargo test                       # plays matches headlessly against the pinned engine
```

For the project checks, use the engine's tools at the same commit:

```sh
git clone https://github.com/vardirhq/sindri-engine ../sindri-engine
git -C ../sindri-engine checkout "$(cat .sindri-engine)"
cargo run -q --manifest-path ../sindri-engine/Cargo.toml -p decay-lsp -- --check .
cargo run -q --manifest-path ../sindri-engine/Cargo.toml -p sindri-cli -- project check .
```

CI runs all of these on every push and pull request and deploys `main` to
Pages at <https://sindri-games.github.io/scorchball/>. A nightly run checks
the game against the engine's `main`, so a breaking engine change shows up
within a day.

The game's history before it moved here is in
[vardirhq/sindri-engine](https://github.com/vardirhq/sindri-engine) under
`games/scorchball`; this repository carries those commits.
