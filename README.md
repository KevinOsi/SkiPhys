# SkiPhys

A visualiser for the physics of carved ski turns: what you should feel, where and when. Based on published biomechanics and coaching frameworks.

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
- Next: a pole-swing cycle, foot-pressure heatmaps, and clicking a body part to see what it should feel.

## Run the viewer

```sh
cargo run --release -p sp-app            # desktop window
sh web/build.sh                          # browser build into web/pkg (setup notes inside the script)
python -m http.server -d web 8000        # then open http://localhost:8000
```

## Try the model

```sh
cargo run --release -p sp-cli -- --speed 36 --slope 12 --sidecut 15 --edge 60 --csv turn.csv
cargo run --release -p sp-cli -- --channels   # every output channel, its unit, evidence level and source
cargo test
```

Options: `--speed` (km/h average), `--slope` (°), `--sidecut` (m), `--edge` (peak edge °), `--turns`, `--mu`, `--mass` (kg), `--csv FILE`, `--every N` (CSV decimation).

## Licence

MIT OR Apache-2.0
