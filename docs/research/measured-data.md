# Measured data

Real-world values the model is checked against. **BW** = bodyweight.

## 1. Forces under each foot through the turn

### Falda-Buscaiot et al. 2017 (PLoS ONE 12:e0176975)
- **Setup:** pressure insoles (Pedar, 99 sensors per foot, 50 Hz). 11 regional junior GS racers (59.8 kg on average), slopes of 28° and 11°.
- **Phases** (from video): P1 initiation 21% · P2 steering 1 33% · P3 steering 2 32% · P4 completion 14%.
- **Average force over the turn:**
  - Outside foot 0.68 BW, inside foot 0.40 BW.
  - Steep slope: outside 0.73, inside 0.41. Flat slope: outside 0.63, inside 0.38.
- **Outside foot by phase, relative to P1:** P2 218%, P3 279%, P4 187%. So **the load peaks in P3, after the gate / fall line**.
- **Inside foot:** roughly constant. Outside and inside are about equal in P1. From P2 on, the outside foot carries more.
- **Split** (from the authors' discussion): about **50/50 at the start of the turn, rising to about 75/25** by the end of steering.
- **Slope:** the outside foot carries 16% more on the steep slope. The inside foot doesn't change.

### Nakazato, Scheiber & Müller 2011 (J Sports Sci Med 10:754)
- **Setup:** force plates under the bindings compared with insoles. 10 experts (75.7 kg) and 10 intermediates. Short carved turns vs. long skidded turns on 15° and 23° slopes.
- **Measurement:** vertical force on one leg, in BW (+5 kg backpack), force-plate values. "Outside phase" = the 0–50% of a double turn where that leg is the outside leg.

| | Expert carve, flat | Expert carve, steep | Intermediate carve, flat | Intermediate carve, steep |
|---|---|---|---|---|
| Outside leg, mean | 1.26 | 1.15 | 1.18 | 1.01 |
| Outside leg, peak | 1.91 | 2.05 | 1.68 | 1.61 |
| Inside leg, mean | 0.56 | 0.62 | 0.51 | 0.53 |
| Edge change, mean | 0.76 | 0.60 | 0.62 | 0.49 |
| Edge change, minimum | 0.34 | 0.15 | 0.27 | 0.09 |

- **Insoles underestimate the force by roughly 20–40%** compared with force plates, because part of the load goes through the boot cuff (shin forces of about 0.11–0.16 BW, from Scheiber et al. 2010).

### What the model should reproduce
- Outside-leg peak of about **1.6–2.1 BW** for a strong recreational-to-expert carve.
- Combined average about 1.7–1.9 BW.
- At the edge change the load drops to **about 0.1–0.4 BW per leg**. This is the "light" moment of the transition.
- The split moves from **about 50/50 at initiation to 70–80% outside** from mid to late turn.
- The peak comes **after the fall line**.

## 2. Where the pressure sits on the outside foot (Falda-Buscaiot 2017, Table 1)

Share of the outside foot's pressure over time (pressure-time integral):

| Region | Flat, P1 (initiation) | Flat, P3 (after the fall line) | Steep, P1 | Steep, P3 |
|---|---|---|---|---|
| Forefoot | 47.7% | 31.1% | 64.9% | 42.7% |
| Midfoot | ~15% | ~15% | ~16% | ~16% |
| Heel | 38.5% | 53.9% | 18.1% | 42.5% |
| Medial (big-toe side) | 40.5% | 41.4% | 35.1% | 40.3% |
| Lateral (little-toe side) | 59.5% | 58.6% | 64.9% | 59.7% |

- **Forefoot → heel through the turn is confirmed.** It matches USSS L100 p. 35 ("ball of the foot toward the heel").
- On steep slopes the pressure starts further forward.
- Nakazato (cited by Falda-Buscaiot) reports the fore/aft travel of the pressure centre as **272 mm on steep vs 196 mm on flat** slopes.
- **The lateral side dominates on the outside foot (about 60/40).** That runs against the coaching cue "pressure on the big-toe edge" (see [open-questions.md](open-questions.md)).
- The inside foot was not broken down by region.

## 3. Knee loading (Klous, Müller & Schwameder 2007)
- **Setup:** 3D inverse dynamics from force plates and video; one representative carved turn.
- **Outside knee force:** about **0.5 BW at the edge change → more than 3 BW at about 60% of the turn → about 0.3 BW** at the next edge change.
- **Inside knee:** fairly constant and clearly smaller.
- **Averages:** outside knee 1.21 BW force and 2.94 Nm/kg moment; inside knee 0.55 BW and 1.93 Nm/kg.
- **Peaks:** about 3.5 BW force and about 8 Nm/kg moment, both on the outside knee.
- The 2012 journal follow-up (abstract only) found that carving does not reliably load the knee more than skidding, and the outside leg is not always loaded more than the inside leg. It depends on the force direction and the turn phase.

## 4. Edge angle and turn radius (Reid et al. 2020, slalom, 19° slope)
- **Peak outside-ski edge angle:** 65.7° (10 m gate spacing), 70–71° (13 m), at about gate passage. About 5° at the transition.
- **Minimum radius:** 3.96 m and 4.94 m, on a 14 m sidecut ski.
- **`R = R_sc cos Ψ`:** close above 45° of edge (error 2.5–6.4 m), poor below 45° (error 42–72 m). Measured radius → ∞ at transitions.
- **Skid** (attack angle): up to 12–15° at times, even in turns counted as carved (under 5° of attack angle).

## 5. GRF and external forces (Gilgien et al. 2013)
- Satellite positioning (dGNSS) gives the ground reaction force within about −26 ± 152 N. That's good enough to validate force *shapes* through a turn, not exact values.
- Its force equation, `F_GRF = m·a − m·g − F_drag`, is the same one SkiPhys uses to get the total snow force.

## 6. Coaching numbers (USSS SkillsQuest, see coaching-frameworks.md §4)
- An expert edge change takes **1 ski length**.
- "% of turn carved" and "% of time in a good fore/aft position" are the coaching measures. SkiPhys can show both.
