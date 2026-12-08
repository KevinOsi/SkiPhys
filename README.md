# SkiPhys

A visualiser for the physics of carved ski turns: what you should feel, where and when. Based on published biomechanics and coaching frameworks.

**Try it in your browser: <https://kevinosi.github.io/SkiPhys/>** (a desktop browser with WebGL2; the first load downloads the app, which takes a moment)

- Design: [docs/DESIGN.md](docs/DESIGN.md)
- Research notes and sources: [docs/research/](docs/research/README.md)

## Status

- Model core: working and tested (milestone 2).
- 3D viewer: first version (milestone 3). A skier carves linked turns on a loop. You get cameras, playback speed, an A–B loop, sliders for speed, slope, ski radius and edge angle, live readouts, and strip charts.
- Posture v2: the body is posed from measured data.
  - The snow's push is split between the skis (50% at the edge change → 75% outside).
  - Knee and hip angulation, counter-rotation and flexion follow published carving studies.
  - The centre of mass sits on the lean line the physics requires.
- Validation: the posture is checked against 1,982 hand-annotated race photos (see `docs/research/validation.md`).
- Arms calibrated against the race photos (hands higher and wider than the first guess).
- Stance width: Narrow, Hip width and Race presets plus a slider. The race stance (0.34 m) is fitted to the race photos.
- A skier-fixed camera: the skier holds still while the hill moves past, to study the body's shape through the turn.
- A plane view: a flat wireframe of the skier from the front, back or side, locked to the skier so it never turns and with the slope left out. It shows gravity, the snow's push on each ski and the net turning force drawn in that plane. The control panel is split into tabs, and each panel can be hidden.
- Next: short turns, a pole-swing cycle, foot-pressure heatmaps, and clicking a body part to see what it should feel.

## Run the viewer

```sh
cargo run --release -p sp-app            # desktop window
sh web/build.sh                          # browser build into web/pkg (setup notes inside the script)
python -m http.server -d web 8000        # then open http://localhost:8000
```

Every push to `main` rebuilds the browser version and publishes it to GitHub Pages (`.github/workflows/pages.yml`).

## Try the model

```sh
cargo run --release -p sp-cli -- --speed 36 --slope 12 --sidecut 15 --edge 60 --csv turn.csv
cargo run --release -p sp-cli -- --channels   # every output channel, its unit, evidence level and source
cargo test
```

Options: `--speed` (km/h average), `--slope` (°), `--sidecut` (m), `--edge` (peak edge °), `--turns`, `--mu`, `--mass` (kg), `--csv FILE`, `--every N` (CSV decimation).

## Licence

MIT OR Apache-2.0
