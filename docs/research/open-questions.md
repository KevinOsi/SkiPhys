# Open questions

Places where the sources disagree with each other or with coaching lore, and gaps that affect the model.

1. **Big-toe side vs little-toe side on the outside foot.**
   - Coaching cues usually talk about pressure on the inside (big-toe) edge of the outside ski.
   - Falda-Buscaiot 2017 measured **about 60% lateral / 40% medial** on the outside foot's sole in every phase.
   - Possible explanations, all unconfirmed:
     - The insole sees only the sole, while edging torque goes through the boot shell and cuff.
     - The foot rolls outward inside the boot.
     - The way the sole zones were split.
   - **Plan:** show the measured split as the default and label the coaching cue as a cue, not a measurement. Look for more studies.

2. **Insoles miss force.** Insoles read 20–40% below force plates (Nakazato 2011), because the boot cuff carries part of the load.
   - **Plan:** compute total force from physics, and use insole studies only for *proportions* (forefoot/heel, medial/lateral). Show the cuff force separately.

3. **The radius formula at low edge angles.** *Addressed in the model core.*
   - `R = R_sc cos Ψ` is poor below about 45° of edge (Reid 2020): real turns are wider.
   - The model now opens the arc wherever balance can't hold the sidecut arc at that edge angle. That reproduces the wider radii.
   - Still to check: compare the radius-vs-edge curve against Reid's data.

4. **Edge-change model.** *Addressed in the model core.* The flat ski runs straight (R → ∞), as measured.
   - Lean is now continuous through the edge change. The flat skis drift into the next turn, so the felt load bottoms at cos α there.
   - **Still open:** the measured "light" feet at the edge change (0.1–0.4 BW per leg) come from the skier's own up/down and crossover movement. The point mass feels 1 g there, so this needs the posture model (milestone 4).

5. **Angulation limits.** Neither source gives the maximum angulation a skier can hold.
   - **Plan:** look for hip/knee range-of-motion data while skiing. Until then use a stated assumption.

6. **Inside-foot pressure distribution.** Not measured regionally (excluded in Falda-Buscaiot).
   - **Plan:** model it from the lever rule and label it "Physics (unvalidated)".

7. **Joint angles through the turn.** *Largely answered by [body-mechanics.md](body-mechanics.md)* (Kim 2020 segment tilts and rotations by phase; Alhammoud 2020; Heinrich 2022; Zorko 2015). Remaining: Klous 2007 plots knee angle (roughly 60–140° range on the axis), but the values can't be read from the extracted text.
   - The Klous et al. 2012 journal paper and the Spörri 2016 GS paper (blocked) would give joint and edge-angle profiles.
   - **Plan:** try access through other routes, or ask the user to download them.

8. **Recreational vs racing data.** Most measured data is from racers in gates. Free-skiing carving on groomers is the target.
   - Nakazato 2011 (free carving, experts and intermediates) is the closest match. Treat the racing data as an upper bound.

9. **Drag area of an upright free skier.** 0.4 m² is an assumption; Komissarov uses 0.2 m² for a tuck. It shifts the slope where pure carving can hold speed.
   - **Plan:** look for drag measurements of recreational skiers. Meyer et al. 2011 is a lead.

10. **Where speed-control skidding happens.** The model scrubs excess speed in the initiation (the coaching "redirect").
    - Skidding through the finish is also common.
    - **Plan:** look for skid-angle-by-phase data. Reid 2020 has attack angles for slalom.

11. **First-pass posture numbers.** *Mostly replaced by posture v2 (measured data, body-mechanics.md §9).* Still assumptions: trunk pitch 30°, the fore/aft targets (chosen inside Spörri's range to keep the ankle near Heinrich's 17–27°), the outside-knee values at the edge change, the 70/30 split of the angulation correction, and the segment lengths. Originally: These are all assumptions in `posture.rs`, to replace with measured joint-angle data (see item 7):
    - legs take 60% of the angulation
    - counter-rotation is 35% of heading
    - trunk pitch is 25°
    - flexion changes with load
    - fore/aft travel is ±4 cm
    - segment lengths use Drillis & Contini proportions, not yet checked against the source

    The rule that the centre of mass lies on the lean line is physics, and it is tested.

12. **Does the upper body counter or follow in carving?**
    - Kim 2020 measures about 15–21° of trunk counter-rotation in carving long turns.
    - Debertin 2022 finds carving turns the upper body *with* the turn relative to pivoted parallel turns.
    - Likely both are true: carving counters less than a pivoted turn, but still counters relative to the skis. Using Kim's absolute values until a direct carving measurement turns up.
    - **Update 2026-12-06.** Racers' spine twist is only 6–8° (Spörri 2016, 2018), against the model's 15–17° from Kim 2020. See body-mechanics.md §5.
    - **"Upper body facing downhill"** (USSS, CSIA) depends on turn shape as well as counter-rotation. Every model turn swings the skis about 90° each side of the fall line, and the trunk counters only 10–21° against the skis. So at the edge change the trunk faces about 80° from the fall line, across the hill. A trunk that stays near the fall line needs turns that don't cross the hill (slalom and short turns), and those aren't modelled yet.

13. **The CoM's sideways distance from the outside foot** isn't measured directly anywhere read so far. It follows from the load share and the lean, but needs a cross-check (Spörri's λLean from the outside ankle is the closest).

14. **Angulation vs. speed in the finish.** At the default 36 km/h the physics needs about as much lean as the 60° edge allows, so the solved posture loses most of Kim's measured angulation there. Kim's instructors may have skied slower or with more edge. Worth comparing with measured lean and edge pairs (Spörri 2012: 42–59° lean, edges 67–69°) and checking the turn radius model at high edge.

15. **Hand position (from validation).** *Calibrated from the race photos* (validation.md): hands about 10–20 cm higher and 5–8 cm wider than the first guess, error 20 → 16.5 cm. Remaining: the arms are static. Racers swing the poles and touch at the transition, so a pole-swing cycle is needed. The elbow direction is barely constrained by 2D photos.

16. **Knee error, and lean in the racer presets (from validation).**
    - The knees are the next-largest error, about 13 cm.
    - Real GS frames best match a 55° edge setting, not 65°. Racer presets should use realistic lean (Spörri 2012: about 43° on average, 59° at peak).
