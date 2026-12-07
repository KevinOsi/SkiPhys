# Body mechanics of the carved turn

What the research says about how the whole body is arranged through a carved turn, beyond the skis: where the load goes, how angulation is shared between joints, counter-rotation, flexion and fore/aft position. Written to replace the guessed numbers in `crates/sp-model/src/posture.rs` (open question 11).

Research pass of 2026-12-04. All numbers below were read from the papers' own text or tables unless marked otherwise.

## 1. The principle the model was missing

Physics fixes the **lean angle Φ**: the direction of the snow's push, which must point at the centre of mass (CoM). It does **not** fix *where on the snow* that line starts. That point is set by how the load is shared between the skis (the lever rule). If the line starts midway between the feet, the skis share the load 50/50, and the skier looks like one rigid body tipped into the turn. That's the posture the first viewer showed.

To load the outside ski, the line must start near the outside foot, so the CoM has to sit over the outside ski's line of action. The skier keeps the edge angle up while doing that through **angulation**: the legs tilt further into the turn than the line from the outside foot to the CoM, and the pelvis and upper body move back out over the outside ski. Three things support this:

- **Coaching:**
  - PSIA fundamental: "control pressure from ski to ski and direct pressure toward the outside ski".
  - CSIA: angulation lets the skier balance on the outside ski.
  - USSS: banking (leaning in to create the edge) is inefficient.
- **Physics:** Komissarov §III.2 and §IX. Loading the inside ski moves the force line between the skis.
- **Measurement:** racing studies measure lean **from the outside ankle**: Spörri 2012's λLean and Yoon 2017's CoM inclination are both taken relative to the outer ski.

## 2. Load split between the skis

| Source | Who / what | Outside-ski share |
|---|---|---|
| Falda-Buscaiot 2017, PLoS ONE (insoles) | 11 junior GS racers | ≈50% at initiation → ≈75% by the end of steering |
| Gao et al. 2024, arXiv:2411.08056 (model + insoles) | intermediate, near-carving, 17.6 m CoM radius, 11.5 m/s | **80%** in the control phase (total 1.40 BW) |
| same | beginner, wedge/skidded | 99% (all on the outside ski) |
| Gao 2024 citing Stricker et al. | dynamometer | 69% (1800 N vs 800 N peak) |
| Gao 2024 citing Ogrin et al. | elite skiers, insoles | 65% left turns, 60% right turns |
| Gao 2024 citing another study | parallel turns | 78% |
| Heinrich, van den Bogert & Nachbauer 2022 (forward-dynamics simulation) | one instructor, GS turn, 14 m/s | ≈60% on average; outside leg loaded ≈50% more; peaks 1.00 vs 0.94 BW |
| Alhammoud 2020 citing Kröll 2015b | GS racers | ≈2 BW outside vs 0.75 BW inside |
| Zorko 2015 citing others | recreational carving | 60–75% outside |

Gao et al.'s reading is that **60–80% outside is "balanced on both skis"**, while 99% marks a beginner. The 50/50 start shows the transition: weight moves to the new outside ski early in the turn (Gao: 0.13 s after the transition for the intermediate, 0.24 s for the beginner).

## 3. Lean and edge angles measured from the outside foot

- **Spörri, Kröll, Schwameder, Schiefermüller & Müller 2012, BJSM** (one world-class GS racer, 27.5° slope, ≈17.5 m/s). λLean is the angle of the outside-ankle-to-CoM vector:
  - turn average 42.5–43.4°
  - **peak 58.6–58.9°**
  - 44.4–46.6° after gate passage
- **Spörri, Kröll, Gilgien & Müller 2016, BJSM** (6 European Cup racers). Edge angle measured from the outside shank: **67–69°** after the gate. Ground reaction force peaked at 2.0–2.1 BW in that phase (up to 2.3).
- **Yoon et al. 2017, KJSB** (simulated skiing; the abstract says 12 skiers, the methods six instructors). CoM inclination from the outer ski: 26–29°, with edge angle 9–28° depending on upper-body position (§5).

## 4. How angulation is shared between body segments

**Kim 2020, Korean Journal of Sport Biomechanics 30(3):205** measured 19 ski instructors with IMUs on a 15° groomed slope, using 12.5 m-radius skis.

The table gives the sideways (frontal-plane) tilt of each segment **relative to the outside ski**, in degrees. Positive means the segment stands **more upright** than the ski, i.e. it is angulated back out of the turn. Mean ± SD.

| Phase | Segment | Carving long | Carving short | Basic long | Basic short |
|---|---|---|---|---|---|
| Initiation | trunk | 8.1 ± 4.0 | 4.4 ± 8.3 | 6.6 | −6.1 |
| | pelvis | 11.6 ± 3.4 | 9.9 ± 5.0 | 8.0 | 1.4 |
| | thigh | 12.9 ± 2.9 | 7.9 ± 5.3 | 8.0 | −0.2 |
| | shank | 1.7 ± 1.4 | 1.7 ± 1.7 | 4.2 | 1.8 |
| Steering 1 (to the fall line) | trunk | 18.6 ± 3.7 | 21.7 ± 6.7 | 5.4 | 9.5 |
| | pelvis | 21.4 ± 3.3 | 27.0 ± 4.9 | 6.6 | 17.1 |
| | thigh | 17.2 ± 2.4 | 18.7 ± 4.1 | 6.4 | 11.0 |
| | shank | 1.1 ± 1.4 | 2.4 ± 2.0 | 2.0 | 2.1 |
| Steering 2 (after the fall line) | trunk | **21.5 ± 3.9** | **26.4 ± 5.4** | 10.9 | 18.0 |
| | pelvis | **23.6 ± 3.2** | **30.3 ± 3.6** | 11.3 | 24.8 |
| | thigh | **19.1 ± 2.2** | 18.1 ± 4.2 | 5.4 | 15.9 |
| | shank | 0.5 ± 1.4 | 1.9 ± 2.0 | 2.3 | 2.1 |
| Completion | trunk | 15.0 ± 2.9 | 17.2 ± 6.7 | 11.0 | 15.7 |
| | pelvis | 15.6 ± 2.9 | 19.5 ± 3.5 | 10.5 | 21.0 |
| | thigh | 13.2 ± 2.2 | 7.8 ± 5.2 | 4.2 | 12.4 |
| | shank | −0.5 ± 1.5 | 0.5 ± 1.8 | 0.9 | 1.8 |

What this shows:

- **The shank stays in line with the ski** (0–2°): the boot holds it.
- **The first big break is between shank and thigh**, about 13–19° when carving: knee and ankle-in-boot angulation, plus hip rotation.
- **The pelvis is 2–6° more upright again** in carving long turns, and more in short turns. That's hip angulation.
- **The trunk stays close to the pelvis** (within about 3°). Heinrich 2022 agrees: lumbar side bend only −4.6 to 0.4°. The spine doesn't bend sideways much; the angulation happens at the hips and knees.
- **Angulation builds from initiation through steering 2, then eases in completion.** That matches USSS L100 pp. 34–35: "inclination morphs into greater angulation", and hip angulation grows through the arc.
- **Carving uses far more angulation than basic (skidded) turns.** The trunk is about 21° vs 11° more upright than the ski after the fall line in long turns.

**Hip angulation vs knee angulation (Yoon et al. 2017, citing LeMaster 2010 and Lind & Sanders 2004):**
- Knee angulation "cranks the knee inward" without moving the CoM. As a hinge joint, the knee flexes in the process, so excessive knee angulation should be avoided.
- Hip angulation moves the hip joint into the turn and is better at driving force to the inside edge of the outside ski.
- The study measured hip angulation of 36° in the counter-rotated position vs 4° neutral and 15° rotated. Knee angulation didn't differ between positions.

**Outside knee in the frontal plane (Zorko et al. 2015, JSSM 14:606):** 6 Slovenian demo-team skiers carving on a 14.5° slope with 21.4 m skis. The outside knee is in valgus (abducted) throughout, peaking at about 17° with narrow skis and 12° with wide. Internal rotation goes from about 3° to 11–14°.

**Outside hip in the frontal plane (Heinrich 2022):** hip adduction −27.0 to −2.6° (sign convention not stated) and pelvis list 14.6–33.4°.

## 5. Counter-rotation (upper body facing out of the turn)

**Kim 2020** reports each segment's rotation about the vertical axis relative to the ski. **Negative = facing the outside of the turn (counter); positive = facing into the turn.**

| Phase | Segment | Carving long | Carving short | Basic long | Basic short |
|---|---|---|---|---|---|
| Initiation | trunk | +5.4 ± 7.2 | +6.1 ± 4.3 | +6.3 | +8.3 |
| | pelvis | +8.7 ± 4.3 | +10.6 ± 4.0 | +2.6 | +11.5 |
| Steering 1 | trunk | **−15.7 ± 8.2** | −7.3 ± 4.3 | −5.0 | −7.2 |
| | pelvis | −1.0 ± 4.9 | +2.5 ± 3.5 | −3.8 | +2.0 |
| Steering 2 | trunk | **−21.3 ± 7.2** | −17.1 ± 4.4 | −22.8 | −20.9 |
| | pelvis | −4.6 ± 4.4 | −7.9 ± 3.3 | −11.1 | −9.9 |
| Completion | trunk | −15.1 ± 6.1 | −18.1 ± 4.5 | −21.9 | −25.1 |
| | pelvis | −10.4 ± 3.7 | −14.5 ± 3.1 | −14.6 | −17.1 |

The thigh sits about 13–23° rotated into the turn relative to the ski in steering. That's the knee pointing into the turn, part of the knee angulation above.

How to read this:
- At initiation the upper body already faces the new turn: anticipation.
- Through the turn the skis rotate under a quieter upper body, so the trunk ends up facing **15–21° outward** in carving long turns.
- The pelvis follows the skis more closely, 0–10° outward.
- This matches USSS L100 pp. 21–22: the upper body looks "quiet in space" while the legs turn beneath it.

**Yoon et al. 2017** (static simulation):

| Position | Trunk | Pelvis | Thigh | Shank | Hip angulation | Edge angle |
|---|---|---|---|---|---|---|
| Counter-rotation | −54° | −27° | 6° | 4° | 36° | 28° |
| Neutral | | | | | 4° | 16° |
| Rotation | | | | | 15° | 9° |

Counter-rotation produced the most hip angulation and edge for a similar CoM inclination. These are exaggerated static poses, not skiing.

**Spine twist in racers (added 2026-12-06).** Spörri and colleagues measured the twist between the pelvis (sacrum) and the chest (sternum) with two IMUs, as a joint angle (Grood & Suntay), not against the skis. In the hardest part of the turn, from the gate to the end of the direction change:

| | twist, phase mean | twist, max | forward bend | sideways bend |
|---|---|---|---|---|
| GS, 7 European Cup racers, 19° slope (Spörri 2018) | 6.3 ± 3.9° | 7.9 ± 3.8° | 35.0° | 12.1° |
| GS, top-level racers (Spörri 2016) | 6.1 ± 3.1° | 7.7 ± 3.1° | 27.2° | 11.1° |
| Slalom, 10 m gates, 3 m offset (Spörri 2016) | 5.1 ± 1.8° | 6.6 ± 2.7° | 10.6° | 5.9° |

The model's twist (Kim 2020's trunk minus pelvis rotation) is about **15–17° through shaping and finish, roughly twice the racers' 6–8°**. The cause isn't settled:
- The skiers differ: Kim measured instructors on 12.5 m skis, Spörri racers in gates.
- The measures differ: Kim's rotations are about the vertical axis relative to the ski, while Spörri's twist is about the spine's own axis. With the trunk leaned and bent forward, a rotation measured about the vertical mixes in some sideways bend.

The papers don't state which way the racers' twist points. Recorded in open questions.

**A partial conflict:** Debertin et al. 2022 (Front. Bioeng. Biotechnol. 10:1003619; 8 instructors, Xsens suit, PCA) found carving *rotates the upper body with the turn* relative to parallel (skidded) turns. Their measure is a relative principal-component score, not degrees, and it compares carving with a pivoted parallel turn, which counters even more. Kim 2020's absolute values are used here. Recorded in open questions.

## 6. Flexion: long outside leg, short inside leg

| Source | Measurement | Outside leg | Inside leg |
|---|---|---|---|
| Alhammoud et al. 2020, Front. Sports Act. Living 2:56 (20 national-team racers, electrogoniometers, 0° reference not stated; larger = straighter) | knee | most extended **132 ± 9°** (GS), 129 ± 11° (SL) | most flexed **64 ± 9°** (GS), 67 ± 12° (SL) |
| | hip | most extended 128 ± 18° (GS) | most flexed 90 ± 18° (GS) |
| Zorko et al. 2015 (carving, outside only) | knee flexion | 42–66°, about 48–53° mid-turn; extends in initiation, flexes through completion | — |
| Heinrich 2022 (GS turn, 14 m/s) | knee flexion | 56–80° | 80–114° |
| | hip flexion | 50–81° | 70–117° |
| | ankle dorsiflexion | 18–27° | 17–21° |
| Gao 2024 | hip flexion | max 55° (beginner), 65° (intermediate) | — |
| Fasel et al. 2017, Front. Physiol. 8:850 (11 racers) | range of CoM-to-ankle distance through the turn | **54 ± 24 mm** | **169 ± 45 mm** |

- **The outside leg stays long and fairly still; the inside leg folds and extends.** Fasel's ranges show the inside leg absorbs about three times the length change. This is the coaching "long outside leg, short inside leg", now measured.
- **Timing** (Supej & Holmberg 2019 review, citing Supej 2002/2004 and Müller & Schwameder 2003):
  - The common slalom pattern is one extension per turn after the weight transfer, into early steering. Flexion follows after the fall line, and the skier is most "crunched" at the next weight transfer.
  - Cross-under (Chardonnens 2010): the trunk stays level while the legs swing under to change edges.
- **Ankle dorsiflexion of 17–27°** gives the shin's forward lean in the boot (Heinrich 2022). Fasel 2017 assumed a fixed 17°.
- **Pelvis and trunk pitch:** pelvis tilt −39 to −28° and lumbar flexion −29 to −23° (Heinrich 2022). The skier is pitched well forward and rounded, which matches USSS "back is rounded".

## 7. Fore/aft position

- **Spörri 2012** (GS racer): CoM fore/aft relative to the outside ankle. Turn average +0.08 to +0.12 m (forward). The most backward point is **−0.08 to −0.11 m**, after the gate. A wider course pushes the racer further back and further in.
- **Spörri 2016:** after the gate, +0.05 to +0.08 m.
- **Debertin 2022:** forward movement in initiation and a slight backward shift in steering. Carving is more backward and **more crouched** than parallel turns.
- **Falda-Buscaiot 2017:** pressure under the foot moves from forefoot to heel (see measured-data.md).

All of these agree in direction with USSS L100 (forward at initiation, toward the heel at completion). The racer's range is about ±0.1 m; the viewer currently uses ±0.04 m.

## 8. Loads on the joints (sanity checks for the "feel" panels)

- **Heinrich 2022** (forward dynamics):
  - outside hip extension 1.27 Nm/kg, knee extension 1.02 Nm/kg, ankle plantarflexion 0.85 Nm/kg
  - lumbar extension 1.88 Nm/kg, the highest of all
  - inside-leg knee and hip moments similar to the outside leg's, despite the lower load on that leg
  - knee frontal-plane moments small (0.2–0.3 Nm/kg)
- **Gao 2024:** peak knee extension 2.74 Nm/kg for the intermediate's carved turn, 1.13 for the beginner's skidded one.
- **Klous 2007:** outside knee force more than 3 BW at about 60% of the turn. The inverse-dynamics moments in Klous 2012 (4–8 Nm/kg) are considered overestimates by Heinrich 2022.

## 9. What the posture model should do (spec, built 2026-12-04 in `posture.rs`)

1. **The load point:** the snow force acts at `P = inside foot + s·(outside foot − inside foot)`, where `s` is the outside share. Default curve: **0.5 at the edge change, rising to about 0.75 by the fall line and held through the finish** (Falda-Buscaiot; Gao; Heinrich). A "beginner" preset at 0.95–0.99 shows the overloaded outside ski.
2. **CoM on the line from P along the physics lean Φ.** This is the existing whole-body balance solve, re-anchored at P instead of the feet midpoint.
3. **Segment tilts relative to the outside ski** from Kim 2020's carving columns, interpolated by phase:
   - shank about 1° (follows the ski)
   - thigh 8–19°
   - pelvis 10–30°
   - trunk 4–26°

   The balance solve then adjusts these to make the CoM land on the line. Most of the change is taken at the hips (Yoon 2017: prefer hip over knee angulation).
4. **Counter-rotation by phase** (Kim 2020, carving long):
   - trunk +5° at initiation, −16° in steering 1, −21° in steering 2, −15° in completion
   - pelvis +9°, −1°, −5°, −10°

   Short turns use the carving-short column.
5. **Flexion:**
   - outside knee about 45–55° mid-turn, extending through initiation and flexing into completion (Zorko)
   - inside leg folded further; its length is whatever keeps the inside ski on the snow
   - ankle dorsiflexion about 20° (Heinrich)
   - pelvis pitched forward about 30°, back rounded
6. **Fore/aft:** forward of the outside ankle at initiation, about 0.1 m behind after the fall line, back to forward through the transition. Racer amplitude; scale down for recreational presets.
7. **Checks:**
   - CoM on the line from P (exact)
   - inside/outside split follows `s`
   - foot pressure: lever rule across each foot (milestone 4)
   - joint moments of the same order as Heinrich 2022

### As built: notes and first results (default turn: 36 km/h, 12°, 15 m ski, 60° edge)
- **Load split:** 50% at the edge change → 75% in the finish.
- **Shaping:** knee and hip angulation are about 24° each, because lean is 46° against 60° of edge, which leaves room.
- **Finish:** the physics needs 58–60° of lean at this speed, so a 60° edge leaves almost nothing to angulate. The solve removes most of Kim's angulation, mostly at the knee, and the skier is stacked. To keep angulation through the finish, a skier needs more edge or less speed. The viewer shows this.
- **Legs:** the inside knee folds from 62° to 94°; the outside knee stays at 48–55°.
- **Ankle and fore/aft:** the ankle bend runs 13–27° and the CoM sits 4–10 cm ahead of the outside ankle.
- **Edge change:** the legs and pelvis are square to the skis and the pelvis sits between both legs. This lets the legs swap roles without a jump (tested: no joint moves more than 5 cm between 5 ms samples).
- **Correction split:** when *more* angulation is needed, 70% is added at the hip. When less is needed, 70% comes off the knee. Both follow the advice to prefer hip over knee angulation.

## 10. Gaps

- **Kim 2020:** instructors on a 15° slope with 12.5 m skis; outside leg only; values relative to the ski. No inside-leg segment data.
- **Alhammoud 2020:** doesn't state its 0° reference, and gives only extremes, not curves.
- **Heinrich 2022:** one skier, one turn, no sign conventions for joint angles, simulated forces.
- **No direct measurement of the CoM's sideways distance from the outside foot.** It follows from λLean and the load point, but should be cross-checked.
- **Not read:** the full text of Klous 2012 (J Appl Biomech 28:655) and the Chardonnens / Supej cross-under papers. The Kim (AUT) carving-vs-skidding paper returned HTTP 403.
