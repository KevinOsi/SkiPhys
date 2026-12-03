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
   - **Still open:** the measured "light" feet at the edge change (0.1–0.4 BW per leg) come from the skier's own up/down and crossover movement. The point mass feels 1 g there, so this needs the posture model (milestone 4).

5. **Angulation limits.** Neither source gives the maximum angulation a skier can hold.
   - **Plan:** look for hip/knee range-of-motion data while skiing. Until then use a stated assumption.

6. **Inside-foot pressure distribution.** Not measured regionally (excluded in Falda-Buscaiot).
   - **Plan:** model it from the lever rule and label it "Physics (unvalidated)".

7. **Joint angles through the turn.** Klous 2007 plots knee angle (roughly 60–140° range on the axis), but the values can't be read from the extracted text.
   - The Klous et al. 2012 journal paper and the Spörri 2016 GS paper (blocked) would give joint and edge-angle profiles.
   - **Plan:** try access through other routes, or ask the user to download them.

8. **Recreational vs racing data.** Most measured data is from racers in gates. Free-skiing carving on groomers is the target.
   - Nakazato 2011 (free carving, experts and intermediates) is the closest match. Treat the racing data as an upper bound.

9. **Drag area of an upright free skier.** 0.4 m² is an assumption; Komissarov uses 0.2 m² for a tuck. It shifts the slope where pure carving can hold speed.
   - **Plan:** look for drag measurements of recreational skiers. Meyer et al. 2011 is a lead.

10. **Where speed-control skidding happens.** The model scrubs excess speed in the initiation (the coaching "redirect").
    - Skidding through the finish is also common.
    - **Plan:** look for skid-angle-by-phase data. Reid 2020 has attack angles for slalom.
