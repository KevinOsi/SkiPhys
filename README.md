# SkiPhys

A visualiser for the physics of carved ski turns: what you should feel, where and when. Based on published biomechanics and coaching frameworks.

- Design: [docs/DESIGN.md](docs/DESIGN.md)
- Research notes and sources: [docs/research/](docs/research/README.md)

## Status

The model core works and is tested (milestone 2). The 3D viewer comes next.

## Try the model

```sh
cargo run --release -p sp-cli -- --speed 36 --slope 12 --sidecut 15 --edge 60 --csv turn.csv
cargo run --release -p sp-cli -- --channels   # every output channel, its unit, evidence level and source
cargo test
```

Options: `--speed` (km/h average), `--slope` (°), `--sidecut` (m), `--edge` (peak edge °), `--turns`, `--mu`, `--mass` (kg), `--csv FILE`, `--every N` (CSV decimation).

## Licence

MIT OR Apache-2.0
