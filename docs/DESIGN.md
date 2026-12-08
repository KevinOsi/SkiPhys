# SkiPhys — Design Concept

> Status: **concept agreed, not yet built.** This document is the reference for what we're building and why.
> Last updated: 2026-12-03

## 1. Purpose

A browser-based visualizer that shows **what a skier should feel during a carved turn** in downhill skiing: where pressure sits under each foot, how load moves between the feet, what each body part is doing, and why. Everything is grounded in physics and published biomechanics research, not invented.

The problem it solves: coaching drills tell you to "feel the shin on the tongue" or "pressure the outside ski early", but it's hard to picture what that means physically or when it should happen in the turn.

Audience: personal tool first; public release on GitHub Pages as a stretch goal.

## 2. What the user sees

A skier making **linked carved turns (left/right) in a continuous loop** on a groomed slope. The user:

- **Moves the camera freely** (orbit/zoom/pan) or picks a preset view: chase, side-on, head-on, top-down, the skier's own view, or a **skier-fixed** view where the skier holds still and the hill moves past.
- **Controls playback:** play/pause, speed 0.1×–2×, a scrubber marked with turn phases, and an **A–B loop** to repeat one slice of the turn.
- **Clicks a body part** to highlight it and open a panel showing its values and how they change through the turn.
- **Switches overlays on or off:** force arrows, g-meter, ski tracks vs. centre-of-mass path, foot pressure heatmaps, the force path, and others.
- **Moves sliders** and watches the turn, posture and forces change live:
  - **Speed**
  - **Slope** steepness
  - **Ski radius:** the ski's sidecut radius, which is the turn it makes on its own (e.g. 13 m slalom ski, 30 m GS ski)
  - **Edge angle:** tipping the ski further tightens the turn below the ski radius (`R_turn = R_sidecut · cos θ`)
- Sees a **feasibility warning** when the chosen speed, slope and ski can't produce a clean carve, and why ("this needs 72° of edge angle", "the ski would skid at the top of the turn").

The skier is a **simplified human form**: capsule segments sized from standard body-proportion tables, not a realistic character.

### Screen layout (draft)

```
┌──────────────────────────────────────────────┬─────────────────────┐
│                                              │ Selected: OUTSIDE   │
│              3D view                         │ FOOT                │
│   (skier, slope, ski tracks, overlays)       │ ┌─────┐  ┌─────┐    │
│                                              │ │ L   │  │ R   │heat│
│                                              │ │ map │  │ map │    │
│                                              │ └─────┘  └─────┘    │
│                                              │ 1.9× BW · 78% load  │
│                                              │ "Pressure moves ball│
│                                              │ → arch → heel"      │
│ [Chase][Side][Front][Top][Skier view] [Free] │ [Physics] [Measured]│
├──────────────────────────────────────────────┴─────────────────────┤
│ Strip charts (synced to playhead): g-load │ edge ∠ │ L/R load │ ... │
│ ▶ ❚❚  0.25×  |──transition──shaping──fall line──finish──|  A[  ]B │
│ Speed ──●── Slope ──●── Sidecut R ──●── Edge ∠ ──●──  Preset [▾]  │
└────────────────────────────────────────────────────────────────────┘
```

### Body-part panels

| Selected | Shows |
|---|---|
| **Feet** | Pressure heatmap per sole (heel, outside of the arch, ball of the foot under the big-toe and little-toe joints, big toe); the path the pressure centre travels; inside/outside load %; multiples of bodyweight |
| **Shins/boots** | Pressure on the boot tongue vs. the back of the cuff, ankle bend |
| **Knees** | How much they bend; estimated quad (knee-straightening) effort — the "burning quads" |
| **Hips** | Angulation vs. lean share of the edge angle, outside-hip muscle effort, hip level/height |
| **Torso** | Direction it faces vs. the skis (separation / counter-rotation), shoulder tilt, forward lean |
| **Arms** | Hand position relative to the body, pole-swing timing, balance role |
| **Whole body** | g-load; centre-of-mass path vs. ski tracks; crossover at transition; the "feel-down" arrow (combined pull of gravity and the turn) |

**Force path overlay:** snow → ski → boot → foot/shin → knee → hip → centre of mass, each link coloured by how hard it is working.

## 3. Turn library

| Stage | Turns |
|---|---|
| **v1** | Linked carved turns, from three presets of the sliders: gentle low-edge carve → medium → high-edge, aggressive carve |
| **v2** | Short carved turns (slalom-style: quick edge change, rebound); long, high-speed (GS-style) carve; choice of **transition type**: extension/crossover, retraction/cross-under, cross-through |
| **v3** | Skidded parallel turn; wedge/snowplough turn (beginner); pivoted short turns with pole plant; sideslip/pivot slip — all need a skid model |
| **Later** | Steeps (jump turns), moguls, gates. **Out of scope:** powder (needs a different snow model) |

Transition type is a big lever for "feel": an extension transition and a retraction transition give very different pressure patterns at the edge change.

## 4. Model architecture

Four layers, each a pure function of the one before. All of it lives in a Rust library crate with no graphics, so it can be unit-tested.

### 4.1 Turn physics
Full equations, limits and sources: [research/turn-physics.md](research/turn-physics.md). In summary:

The model is implemented in `crates/sp-model` (milestone 2). The CLI `skiphys` runs it and writes CSV. Full equations and sources: [research/turn-physics.md](research/turn-physics.md).

- **Setup:** the slope is a plane tilted at angle α. The skier is a point at the centre of mass (CoM) riding the ski track. The model follows Komissarov (2018) and Jentschura & Fahrbach (2004).
- **Edge schedule:** the edge angle Ψ rolls from flat up to the peak-edge slider value over 0.35 s (initiation), holds (shaping, then finish), and rolls back (transition).
- **The carved arc:**
  - The ski bends toward its sidecut arc `R = R_sc · cos Ψ`, but only as far as the skier's balance can load it.
  - An arc that would need more lean than the edge angle opens up instead.
  - So the arc opens at low edge angles and runs straight when the skis are flat. Reid 2020 measured both.
  - This replaces the arbitrary low-edge blend in the first draft.
- **Balance gives lean:** `tan Φ = v²/(g R cos α) − tan α · cos β`. The slope term changes with heading, which is why the load peaks after the fall line. Tests confirm this for several inputs.
- **Angulation:** `Θ = Ψ − Φ` is an output. It is never negative, because the arc opens up instead.
- **Edge-limited:** while the peak edge is held, the arc opening up means "not enough edge for this speed", shown as a warning with the shortfall and where it happens.
- **Speed is real:** `dv/dt = g sin α cos ψ − μ g cos α / cos Φ − v²/L_g`. Its two unknowns are solved together so that turns link up and the average speed equals the slider:
  - the heading at the edge change
  - how long the edge is held
- **Speed control by skidding:**
  - Turns finish at most straight across the hill. That matches Komissarov's simulations, and finishing uphill made the solver jump and stall.
  - If even that keeps gaining speed, the model scrubs the excess by skidding the top of the turn and reports how much per turn. Assumption: it's placed in the initiation, the coaching "redirect".
  - With the default drag and friction, pure carving holds a moderate speed only on gentle slopes (around 6–8°). That's consistent with Komissarov's critical-gradient result, and it is one of the tool's teaching points.
- **Feasibility messages:**
  - above the clean-carve speed limit `√(g R_sc cos α)`
  - edge-limited arc
  - skidding needed to hold speed
  - lean beyond about 70° (≈ 3 g) or about 81° (snow strength)
  - too flat to hold speed
  - too slow for the arc on a steep slope (the arc drops so far that you speed up even when scrubbing hard)
- **Point-mass limits:**
  - The light moment at the edge change, measured at 0.1–0.4 bodyweight per leg, comes from the skier moving relative to the feet. A point mass at fixed height feels 1 g there.
  - That, and the inside/outside split, need the posture model (§4.2–4.3).
- **Speed:** a solve takes about 0.1–0.5 s (release build). Fine for updating when a slider is released. Live dragging needs speeding up in milestone 5.

See [research/open-questions.md](research/open-questions.md).

### 4.2 Posture rules
- The physics state and the turn phase produce joint angles.
- Leg joints are solved analytically (hip–knee–ankle), with the boot limiting ankle bend.
- The inside leg shortens geometrically so both skis stay on the snow at the chosen stance width and edge angle.
- How much of the edge angle comes from angulation vs. lean, how much the upper body counter-rotates, how far the joints flex at each phase, and where the arms sit are all **rules with cited sources**: coaching frameworks for the movement pattern, biomechanics studies for the numbers.
- Segment masses, lengths and centres of mass come from de Leva (1996). The CoM computed from the pose must match the physics CoM (a consistency check).

### 4.3 Load distribution
- Total snow force from Newton's second law: `F = m(a − g)`.
- **Inside/outside split from the lever rule:** where the resultant force line, passing through the CoM, meets the snow between the two feet. The split therefore *comes out of* the posture: stance width, inside-leg flex and where the CoM sits. The posture rules are tuned until the split matches measured values from the literature.
- Fore/aft pressure centre: the same method along the length of the foot, plus the force carried by the boot cuff (shin on tongue vs. back of the cuff).
- Big-toe vs. little-toe side: from the edge angle and the ankle and boot geometry.
- Pressure heatmap: the pressure centre and its spread, mapped onto sole regions. Checked against published pressure-insole studies.
- Joint effort: quasi-static estimates of the turning force each joint must resist (knee, hip), from the snow force and how far its line passes from the joint. Labelled as an estimate and compared with Klous et al.

### 4.4 Feel channels
Every displayed quantity is a named, time-indexed channel with units, an evidence tag and source references. The viewer only reads channels. It never computes physics.

## 5. Evidence policy

Every displayed value carries one tag:

| Tag | Meaning |
|---|---|
| **Physics** | Follows directly from mechanics |
| **Measured** | Tuned to or checked against published measurements |
| **Coaching model** | From coaching frameworks / expert consensus, not formally measured |
| **Assumption** | A simplification we made, stated plainly |

Coaching documents are copyrighted. The repository holds our own descriptions plus citations (document, page), never their text or figures.

## 6. Sources

The research pass (milestone 1) is done. The checked source register, with what was and wasn't read, is in [research/README.md](research/README.md).

| Topic | Notes |
|---|---|
| Coaching frameworks, turn phases, drills | [research/coaching-frameworks.md](research/coaching-frameworks.md) |
| Equations and limits | [research/turn-physics.md](research/turn-physics.md) |
| Measured values the model is checked against | [research/measured-data.md](research/measured-data.md) |
| Whole-body mechanics, posture v2 spec | [research/body-mechanics.md](research/body-mechanics.md) |
| Body segments | [research/body-model.md](research/body-model.md) |
| Conflicts and gaps | [research/open-questions.md](research/open-questions.md) |

**Turn-phase names in the UI:** Transition → Initiation → Shaping → Finish (PSIA/USSS terms). Phase boundaries come from the physics, and the timing is checked against measured phase proportions.

## 7. Technology

| Piece | Choice |
|---|---|
| Language | Rust |
| Workspace | `crates/sp-model` (physics, posture, loads, channels: no graphics, unit-tested), `crates/sp-app` (viewer, native + web), `crates/sp-cli` (dumps channels to CSV for checking) |
| Viewer | **Bevy** (3D, cameras, lights, built-in click-picking for body-part selection) + **bevy_egui** / **egui_plot** for panels and strip-charts. egui is the same UI library as CleanGroove's desktop GUI, so that experience carries over. |
| Desktop | The same app runs natively. Day-to-day development happens there (fast rebuilds); the browser build is for publishing. |
| Web | Compiled to WebAssembly, built by GitHub Actions, published on GitHub Pages |
| Checking against data | `sp-model` test suites against hand calculations and published values; optional Python notebooks later |
| Units | Metric (SI) |
| Licence | MIT OR Apache-2.0 (as CleanGroove) |

### Conventions carried over from CleanGroove

[CleanGroove](https://github.com/KevinOsi/CleanGroove) is the template:

- A Cargo workspace under `crates/` with a short crate prefix; the engine crate has no UI and is shared by every front end.
- A `web/build.sh` + `web/build.ps1` pair for local web builds.
- A `pages.yml` workflow:
  - stable Rust with the `wasm32-unknown-unknown` target, plus `Swatinem/rust-cache`
  - build, then gather the files into `site/`
  - add the commit hash to file names so browsers don't mix cached and new files
  - `upload-pages-artifact` → `deploy-pages`
  - runs only when the relevant paths change
- A `ci.yml` testing on Ubuntu and Windows, with release-optimised tests.
- Release profile: `lto = "thin"`, `codegen-units = 1`.
- No threads in the browser build (they need cross-origin isolation, which GitHub Pages can't provide).

### One difference from CleanGroove

CleanGroove's web demo is a Rust engine with a plain C interface, driven by a hand-written HTML/JS page; its egui GUI is desktop-only. SkiPhys instead compiles **the whole app** (Bevy + egui) to WebAssembly, so there is no HTML/JS UI to maintain. The cost: Bevy requires `wasm-bindgen`, so the build gains one step (`wasm-bindgen-cli` or `trunk`) that CleanGroove avoided.

Watch out for: Bevy's WebAssembly download size. Trim the engine features we don't use, run `wasm-opt`, and check the size early in the first viewer step.

## 8. Milestones

1. ✅ **Research pass:** read the sources, write `docs/research/` notes (equations, measured ranges, posture rules, turn-phase terms), each with citations.
2. ✅ **Model core:** carve physics, forces, feasibility; unit tests against hand calculations; export channels as CSV for inspection. Done in `crates/sp-model` and `crates/sp-cli`, with 19 tests.
3. 🟡 **Viewer:** slope, ski tracks, capsule skier driven by the posture rules, cameras, playback/scrubber/A–B loop; deploy to Pages.
   - **Done in `crates/sp-app`** (Bevy 0.20, bevy_egui 0.43, egui_plot 0.37):
     - looping two-turn demo
     - Orbit/Chase/Side/Front/Top/Skier's-eyes/Skier-fixed cameras
     - a plane view (front, back or side wireframe with forces) and a tabbed control panel; panels can be shown or hidden
     - playback 0.05–2×, a phase-coloured scrubber, A–B loop
     - sliders that re-solve on release, plus warnings and live readouts
     - strip charts: g-load; edge vs. edge needed vs. lean; speed
     - overlays: tracks, CoM path, force arrows, snow grid
     - the browser build (`web/`)
   - **Posture:** first-pass rules in `sp-model/src/posture.rs`. The whole body is tilted so the de Leva centre of mass sits exactly on the physics lean line (tested).
   - **Published** to GitHub Pages (<https://kevinosi.github.io/SkiPhys/>) by a workflow on every push to `main`. The browser download was cut by stripping symbol names, leaving out unused Bevy features and running `wasm-opt`.
4. **Loads & feel:** inside/outside split, pressure heatmaps, shin/boot, joint effort, body-part panels, force-path overlay, evidence tags.
5. **Live sliders & feasibility warnings,** plus presets.
6. **More turns:** short turns, transition types, then skidded turns (v3).

## 9. Decisions log

- 2026-12-03: "Radius" = the ski's sidecut radius (its natural turn); a separate edge-angle slider tightens the turn from there.
- 2026-12-03: Build, CI and Pages conventions follow CleanGroove; licence MIT OR Apache-2.0.
- 2026-12-03 (research pass):
  - Edge angle is a user input; angulation is an output.
  - Speed is held by solving for turn shape.
  - Foot loads are computed from physics, and insole studies supply only proportions.
- 2026-12-03 (model core):
  - The carved arc is limited by balance, replacing the low-edge blend.
  - Turns finish at most straight across the hill.
  - Speed is scrubbed by skidding the top of the turn when carving alone can't hold it.
  - Defaults: 36 km/h, 12°, 15 m ski, 60° peak edge.
- 2026-12-04 (body-mechanics research):
  - The lean line starts at a load point weighted toward the outside foot: 50% at the edge change, about 75% from the fall line on (measured).
  - Segment tilts and counter-rotation come from Kim 2020's carving data.
  - Angulation is preferred at the hips over the knees.
- 2026-12-04 (posture v2 built):
  - The lean line runs from the outside-weighted load point.
  - Kim 2020 provides the segment breaks and counter-rotation; the angulation correction and the ankle bend are solved for balance and fore/aft.
  - The legs and pelvis are square at the edge change.
  - Physics change: flat skis may drift into the next turn, so lean is continuous.
- 2026-12-04 (validation): posture checked against the Ski 2DPose race photos with a new `sp-validate` crate.
  - Posture v2 beats the banked baseline in every discipline.
  - Hands are the largest error, then knees.
  - Racer presets should use about 55° of edge.
  - Dataset kept local in `data/` (gitignored), not redistributed.
- 2026-12-04 (arm calibration):
  - Hand offsets and elbow direction are posture rules, calibrated against the race photos. Hands are higher and wider than the first guess, and the inside hand is lower and wider than the outside hand.
  - The hands blend through the edge change.
- 2026-12-04 (stance width):
  - Stance width is a viewer control with presets: Narrow 0.12 m (an assumption), Hip width 0.22 m (USSS; the default), and Race 0.34 m (fitted to the race photos).
  - The physics doesn't change with stance, because the turn is a point mass. The body does: the load point, the angulation solve and the inside-leg fold all follow from where the feet are.
  - Fixed the validation tool's race settings, whose numbers had been rounded to one significant figure, and re-ran it. Conclusions held, and the 55° racer finding stands.
- 2026-12-06 (skier-fixed camera): a view locked to the skier, to study body shape without the skier moving around the screen.
  - The camera's frame is rebuilt from the skier every frame, with no smoothing: forward is the direction of travel. Drag to look from any side, or use the behind/front/left/right/above buttons.
  - **Keep level:** gravity (the skier leans into each turn) or the skier's lean line (the skier stays upright and the snow tilts).
  - **Hold still:** the centre of mass (the legs swing under a still body) or the load point between the feet (the body moves across over still feet).
  - Camera only: no change to the model.
- 2026-12-07 (panels and plane view): the screen was cluttered, so the panels became optional.
  - The control panel is split into tabs: **Turn** (sliders, stance, warnings), **Numbers** (this turn, right now, body; each section folds away) and **View** (camera, overlays).
  - A **Show** row in the timeline bar opens or closes the control panel, the strip charts and the plane view.
  - **Plane view** (left panel): a flat wireframe of the skier from the front, back, left or right, held still at the feet (default) or the centre of mass.
    - The axes are locked to the skier, so the figure never turns: front and back look along the skis, the sides look across them. Across is level; up is square to the skis, so it tips from true vertical only by the slope's pitch along the skis.
    - The slope is not drawn. A level ground line and a plumb line through the feet stay fixed on screen, and the body moves against them: from the front it leans out to one side, rises tall over the feet at the edge change, then leans out to the other. Gravity is still drawn straight down.
    - Points are projected straight onto the plane with no perspective, so only movement in that plane shows.
    - Drawn on top: the lean line and the forces (gravity, the snow's push on each ski, and the net force that turns the skier), each as its part in that plane.
    - Outside limbs are orange, inside limbs blue.

## 10. Open questions

Tracked in [research/open-questions.md](research/open-questions.md). Still open:
- how to show the big-toe vs little-toe pressure conflict
- the drag area for an upright free skier (0.4 m² is an assumption, and it changes where pure carving can hold speed)
- where speed-control skidding really happens in the turn
- getting the light moment at the edge change from the posture model
