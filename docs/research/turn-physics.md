# Turn physics

The mechanics SkiPhys runs on. The main sources:

- **Komissarov (2018/19)**, arXiv:1812.02539: called **[K]** below, with its equation numbers.
- **Jentschura & Fahrbach (2004)**, *Can. J. Phys.* 82:249: called **[JF]**.

Both were read in full text.

## 1. Symbols

| Symbol | Meaning |
|---|---|
| α | slope angle |
| β | heading: angle between the direction of travel and the horizontal (traverse) line. 0° = traversing, 90° = straight down the fall line, 180° = traversing the other way |
| v | speed of the centre of mass |
| R | instantaneous turn radius |
| R_sc | ski sidecut radius |
| Ψ | **edge angle**: the ski's tilt relative to the slope |
| Φ | **lean (inclination)**: tilt of the line from the feet to the centre of mass relative to the slope normal |
| Θ = Ψ − Φ | **angulation** [K §IX] |
| μ | ski–snow friction coefficient |
| κ = ½ ρ C_d A | drag factor; L_g = m/κ is the "aerodynamic length" |

## 2. Equations

**Carved radius from edge angle** [K 34; JF 6], from sidecut geometry:
```
R = R_sc · cos Ψ
```

**Balance (lean needed)** [K 26; JF 27/29]. It holds for any turn, carved or not:
```
tan Φ = v² / (g R cos α) − tan α · cos β
```
The second term is why the lean, and so the load, changes through the turn on a slope.

**Load on the snow, i.e. the g-force you feel** [K 27, 33]:
```
F_n = m g cos α / cos Φ          g-load = cos α / cos Φ
```

**Speed along the path** [K 21, 13–14]:
```
dv/dt = g sin α sin β  −  μ g cos α / cos Φ  −  (κ/m) v²
```

**Heading and position** [K 19, 59–60]:
```
dβ/dt = v / R
dx/dt = ∓ v cos β
dy/dt = v sin β
```

**Ideal carving equation** [K 35; JF 31]. This is the special case with no angulation (Ψ = Φ):
```
sqrt(R_sc²/R² − 1) = v² / (g R cos α) − tan α cos β
```

## 3. Limits on carving

These are the feasibility warnings the tool will show.

**Speed limit** [K 44; JF 36]. With no angulation, a pure carve becomes impossible above:
```
V_sc = sqrt(g · R_sc · cos α)
```
Check from [JF]: R_sc = 14 m and α = 30° give v_limit = 10.91 m/s. The value recomputed here matches.

| Ski radius | V_sc at α = 15° |
|---|---|
| 13 m (slalom) | 11.1 m/s (40 km/h) |
| 17 m (all-mountain) | 12.7 m/s (46 km/h) |
| 30 m (GS) | 16.9 m/s (61 km/h) |

This is why faster turns need longer-radius skis. Angulation (Ψ > Φ) **lowers** this limit to `sqrt(g R_sc cos α / η)` with η = tan Ψ / tan Φ [K 71]. That part is summarised, not re-derived here.

**Edge angle needed at the fall line** (β = 90°, no angulation): `sin Ψ = v² / (g R_sc cos α)`. Computed here, slope 15°:

| v | R_sc 13 m | R_sc 17 m | R_sc 30 m |
|---|---|---|---|
| 8 m/s (29 km/h) | 31°, 1.13 g | 23°, 1.05 g | 13°, 0.99 g |
| 10 m/s (36 km/h) | 54°, 1.65 g | 38°, 1.23 g | 21°, 1.03 g |
| 12 m/s (43 km/h) | impossible | 63°, 2.16 g | 30°, 1.12 g |
| 14 m/s (50 km/h) | impossible | impossible | 44°, 1.33 g |

**Critical slope** [K §VII–VIII; checked against the paper's text]:
- Linked, purely carved turns can't hold a steady speed above a critical slope. On steeper slopes the skier speeds up turn after turn.
- The theoretical limit is 17° for slalom skis, 19° for GS skis and 21° for downhill skis, at μ = 0.04 [K 66].
- If lean is capped at 70° (about 3 g, which [K] gives as the practical maximum for top athletes):
  - Slalom skis: `tan α_c = 2.3 μ + 0.06`, so 8.6° at μ = 0.04 and 16° at μ = 0.10 [K 68].
  - Downhill skis: `tan α_c = 2.2 μ + 0.16`, so 14° at μ = 0.04 [K 69].
- **Steeper than this, real turns must skid for part of the arc to control speed.**

**Snow strength** [K 36–39]: the snow platform can shear off. With the values in [K] (70 kg, 165 cm ski, 15° slope), lean is limited to about 81°.

## 4. Lean vs edge angle

From [K §III.2, §IX, read directly]:
- **Θ = Ψ − Φ > 0 (angulated):** the edge has a safety margin against sliding sideways. This is what skilled skiers do.
- **Θ = 0 (stacked, all weight on the outside ski):** only just stable. Any drift of the hip toward the outside of the turn starts the ski slipping sideways.
- **Θ < 0 (leaning more than the ski is edged):** the skis slip sideways. [K] names this as the typical beginner pattern.
- **Loading the inside ski** moves the force line between the two skis, which has the same effect as angulation (Φ < Ψ).

## 5. Parameter values

| Parameter | Value | Source |
|---|---|---|
| μ (ski–snow friction) | 0.04 typical; 0.07–0.10 tested | [K §VI, VIII] |
| C_d, A, ρ | 0.5, 0.4 m², 1.2 kg/m³ (downhill tuck, from Lind & Sanders) | [K §II] |
| L_g = m/κ | 400 m (used for slalom/GS/downhill comparisons); about 667 m in the downhill example | [K] (the paper itself is inconsistent here) |
| Drag-area model from posture | Barelle: `C_d·A = 0.0003·D − 0.026`, where D is a body-extension measure | Gilgien 2013, eq. 3 |
| Typical sidecut radii | SL 13–14.5 m, all-mountain/carving 15–19.5 m, GS 30 m | [JF §2]; [K] |
| Practical limits | lean about 70° ≈ 3 g for top athletes; lean 60–80° typical for strong carving | [K §III.C]; [JF] |

**Not used:** a sustained 3 g at 70° lean. The measured averages (see [measured-data.md](measured-data.md)) are lower: peaks of about 1.6–2.05 bodyweight on the outside leg.

## 6. How SkiPhys uses this (as built in `crates/sp-model`)

1. **Inputs:** average speed, slope α, sidecut R_sc, and **peak edge angle** Ψ_max (plus mass, μ, drag area).
2. **Edge schedule:** a smooth roll from flat to Ψ_max over 0.35 s, a hold, and a roll back. The hold length is solved for.
3. **Arc:**
   - `κ = min(1/(R_sc cos Ψ), κ_balance)`, where κ_balance is the tightest arc a stacked skier can balance at edge Ψ (lean = edge).
   - This gives near-straight running at the edge change and wider arcs at low edge angles, matching Reid 2020 qualitatively.
   - The balance arc may bend slightly the *other* way once the edges are almost flat (gravity drifts the skis down into the next turn), limited to the sidecut curvature. That drift is the crossover: the lean passes smoothly through zero at the edge change, where the felt load is at its lowest (cos α). Tested.
4. **Balance, load and speed:** the equations in §2, integrated with RK4 at 5 ms.
5. **Steady linked turns:** the edge-change heading and hold time are solved so the turn ends mirrored with the same speed. A secant loop matches the average speed.
6. **Speed control:**
   - Turns finish at most straight across the hill (heading 90°).
   - If that still gains speed, a skid deceleration in the initiation is solved for and reported in km/h scrubbed per turn.
   - If the arc drops so far that even heavy skidding can't hold the speed, the model says the arc is too big for that speed and slope.
7. **Outputs:** channels with units, evidence tags and sources (`skiphys --channels`).
