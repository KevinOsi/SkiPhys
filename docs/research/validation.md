# Validation against real skiers (Ski 2DPose)

Checks the posture model against hand-annotated photos of real racers, not just against numbers in papers. Run 2026-12-04.

## Data

**Ski 2DPose**, EPFL CVLab: 1,982 frames from 16 race videos posted on YouTube under Creative Commons, with 24 joints marked by hand in 2D (head, neck, shoulders, elbows, hands, pole baskets, hips, knees, ankles, and each ski's tip, toe, heel and tail). Sequences: 670 GS, 934 slalom/combined slalom, 152 super-G, 30 downhill, 134 follow-cam, 62 mixed.

- Citation: R. Bachmann, J. Spörri, P. Fua, H. Rhodin, "Motion Capture from Pan-Tilt Cameras with Unknown Orientation", 3DV 2019.
- The dataset page gives no licence beyond the Creative Commons source videos. **It is not redistributed here.** To reproduce, download `ski2dpose_labels.json.zip`, `ski2dpose_info.json` and `ski2dpose_images_webp.zip` from <https://www.epfl.ch/labs/cvlab/data/ski-2dpose-dataset> and unzip them into `data/ski2dpose/` (gitignored).
- Run: `cargo run --release -p sp-validate`. It writes `data/validation/report.md` and overlay images to `data/validation/overlays/` (both private).

## Method (`crates/sp-validate`)

For every frame and every candidate posture (every 20 ms of a left and a right turn, from a group of model settings):

1. Project the model's 3D joints with the best-fitting camera: scale plus rotation (weak perspective). The camera has two constraints:
   - **kept upright:** the world's vertical stays within 15° of the image's up direction, with a penalty beyond that
   - **above the snow**

   Without them the fit cheated: it rolled the camera to stand in for the skier's lean, or looked up from under the slope.
2. Leave out the pole baskets (no pole swing modelled yet) and hidden joints.
3. Keep the best candidate. Its leftover error at each joint, divided by the camera scale, is a distance **in centimetres at the skier's size**.

The same search runs with a **baseline posture**: the snow's push split 50/50, no measured angulation, no counter-rotation (the "banked on both feet" first version). That shows whether posture v2 is actually closer to reality.

Model settings per discipline (slopes 20° GS, 18° SL):
- **GS-like:** 30 m ski at 50 km/h with 55° edge, 55 km/h with 60°, 60 km/h with 65°
- **SL-like:** 13 m ski at 32 km/h with 55°, 36 km/h with 62°, 40 km/h with 70°

> **Correction (2026-12-04).** The first runs did not use the settings listed above. The speed and edge values in the tool's code had been rounded to one significant figure, so "GS 55°" ran at 60° edge, "GS 60°" and "GS 65°" were the same setting (60 km/h, 60°), and the SL settings ran at 30/40/40 km/h with 60/60/70° edge. Ties go to the first copy, so the earlier finding that "65° was never chosen" was an artefact. The tables below are from a re-run with the intended settings. The hand calibration's before/after comparison (next section) was made within the old runs, so its conclusions stand.

## Results

Posture v2 with the calibrated arms, default stance (0.22 m).

**Median mean-joint error per frame (cm):**

| discipline | frames | posture v2 | baseline (banked, 50/50) | v2 better in |
|---|---|---|---|---|
| Giant Slalom | 663 | **10.7** | 11.3 | 66% |
| Slalom | 533 | **10.0** | 10.1 | 52% |
| Combined Slalom | 395 | **12.2** | 13.1 | 70% |
| Super G | 152 | **12.6** | 13.5 | 60% |
| Downhill | 29 | **17.7** | 18.5 | 79% |
| Follow cam | 134 | 11.1 | 11.1 | 57% |
| **All** | 1,964 | **10.9** | 11.4 | 62% |

**By joint (median cm, all frames):**

| | v2 | baseline |
|---|---|---|
| neck | 5.1 | 5.4 |
| head | 10.0 | 9.9 |
| shoulders | 7.6–8.1 | 8.0–8.4 |
| elbows | 8.3 | 8.6–8.7 |
| hips | 8.8–9.2 | 8.9–9.0 |
| ankles | 10.0–10.4 | 10.5–10.7 |
| skis (tip, toe, heel, tail) | 9.7–12.0 | 10.1–12.5 |
| **knees** | **13.1–13.5** | 14.1–14.9 |
| **hands** | **16.5–16.8** | 16.7–17.6 |

**Which model setting and phase real GS/SL frames match best** (frame counts):

| settings | initiation | shaping | finish | transition |
|---|---|---|---|---|
| GS 55° | 81 | **206** | 121 | 147 |
| GS 60° | 69 | 136 | 24 | 100 |
| GS 65° | 33 | 10 | 32 | 77 |
| SL 55° | 102 | **199** | 105 | 156 |
| SL 62° | 61 | 65 | 25 | 83 |
| SL 70° | 43 | 0 | 8 | 81 |

## What it tells us

1. **Posture v2 is closer to real racers than the banked posture** in every discipline. The biggest gains are at the knees (angulation and the folded inside leg) and in the lower body generally. The gains are modest (about 0.5 cm median), and the error floor is about 10 cm.
2. **The racer settings must use realistic lean.**
   - Real GS frames favour the **55°** setting (about half of them, mostly mid-turn **shaping**), then 60°. The 65° setting is chosen least, and almost never mid-turn.
   - Slalom frames favour 55° the same way. The 70° setting is never chosen for shaping.
   - This agrees with Spörri 2012: GS lean averaged about 43° and peaked at about 59°.
   - For the viewer: a "GS racer" preset should sit around 55° edge, not 65–70°.
3. **Hands were the largest error, about 20 cm (twice any other joint).** The first-guess rule held the hands too low and too narrow. They have been calibrated from these fits (next section).
4. **The knees are next, at about 13 cm.** Likely causes: the knee-angulation split, the inside-leg fold, or the stance width. The stance sweep below accounts for part of it.

## Arm calibration (2026-12-04)

The hands were the largest error, so the arm rules were calibrated from these fits.

1. **Hands.** With each frame's camera and best posture held fixed, a hand's 2D position is linear in its offset from the shoulder (forward, down, out, in the trunk's frame). So the offsets come from least squares over about 3,000 annotated hands in GS and slalom frames.
   - Fitted separately for the outside and inside hand.
   - Second pass drops residuals over 3× the median.
   - Repeated with fresh camera fits until the change was under 1 cm.
2. **Elbows.** With the hand and the arm lengths fixed, the elbow can only lie on a circle, and the rule's bend direction picks the point. A grid search over directions picked the best. The photos barely constrain it: the best direction flipped between rounds at the same error. So the rule uses the average: mostly back and down, a little out.

| | first guess (USSS "hands out and in front") | calibrated |
|---|---|---|
| outside hand: forward, down, out from the shoulder (m) | 0.32, 0.38, 0.12 | **0.35, 0.19, 0.17** |
| inside hand (m) | 0.32, 0.38, 0.12 | **0.34, 0.26, 0.20** |
| elbow bend direction (out, back, down) | 1.0, 0.6, 0 | **0.3, 0.6, 0.45** |

So **racers hold their hands about 10–20 cm higher and 5–8 cm wider** than the first guess. The inside hand sits a little lower and wider than the outside hand. Near the edge change, where the hands swap roles, the two settings are blended so the arms move continuously (tested).

**Effect** (median cm, posture v2; same method as above):

| | before | after |
|---|---|---|
| hands | 19.2–20.2 | **16.3–16.6** |
| shoulders | 8.8–9.4 | **7.6–8.0** |
| elbows | 8.6–8.7 | 8.5 |
| head | 8.9 | 10.0 |
| knees | 12.7–13.1 | 13.3–13.6 |
| **all, per frame** | 11.3 | **10.9** (beats the baseline in 63% of frames) |

The small losses at the head and knees come from the camera fits shifting. The rest of the hand error (about 16 cm) is mostly real arm movement (pole plants, arms swinging through the turn) that a fixed offset can't follow. That is the next step for the arms: a pole-swing and touch cycle.

## Stance width (2026-12-04)

The model's feet were 0.22 m apart on the snow (USSS "hip width"), but racers in the footage look wider. So the fit was re-run with posture v2 at stance widths from 0.16 to 0.52 m, all else unchanged.

**Median error (cm):**

| | 0.16 | 0.22 | 0.28 | **0.34** | 0.40 | 0.46 | 0.52 |
|---|---|---|---|---|---|---|---|
| Giant Slalom, per frame | 11.35 | 10.68 | 10.06 | 9.85 | **9.82** | 10.07 | 10.55 |
| Slalom, per frame | 10.69 | 9.98 | **9.53** | 9.61 | 9.81 | 10.39 | 11.07 |
| Super G, per frame | 13.59 | 12.58 | 11.72 | **11.17** | 11.27 | 11.38 | 12.03 |
| **all, per frame** | 11.69 | 10.91 | 10.29 | **9.98** | 10.05 | 10.40 | 10.92 |
| knees | 14.1 | 13.3 | 12.8 | **12.5** | 12.6 | 13.3 | 14.0 |
| ankles | 12.2 | 10.2 | 8.6 | 7.7 | **7.6** | 7.8 | 8.4 |
| skis | 12.4 | 10.7 | 9.4 | **8.7** | **8.7** | 9.1 | 9.7 |
| hips | **9.0** | **9.0** | **9.0** | 9.1 | 9.3 | 9.6 | 10.0 |

- **Racers stand about 0.34 m apart on the snow**, roughly 1.5 times the hip-width default. GS sits a little wider (0.34–0.40 m), slalom a little narrower (0.28–0.34 m).
- The **ankles and skis gain most**: about 2.5 cm and 2 cm. The knees gain 0.8 cm, and the hips barely change. So the feet were too close together, while the upper legs were already about right: the inside leg now folds and splays more, as in the photos.
- Single frames are noisy: the frame-by-frame best widths spread across the whole range, with peaks at both ends. Depth along the camera's line of sight is invisible in 2D, and the model's skis are shorter than race skis (1.65 m against about 1.9 m or more for GS). The per-width medians are the reliable signal.
- In the model this is the **"Race" stance preset (0.34 m)**. The viewer keeps hip width as the free-skiing default, because the footage only shows racers.

**Why wide feet look narrow when leaned.** The feet are a fixed distance apart on the tilted snow, but the body leans well over. Seen square-on to the skier, much of that spacing shows up as the inside foot sitting higher, not as width. At 0.22 m and about 55° of lean, the feet look only about 13 cm apart across the body, and the inside foot sits about 18 cm higher. The viewer's Body panel shows both numbers.

## Limits

- **2D only, unknown cameras.** Depth is ambiguous, so errors along the camera's line of sight are invisible.
- **Weak-perspective projection.** Wide-angle close-ups bend the picture slightly.
- **Racers in gates, not free skiing,** and the fit picks the best of about 1,600 candidates, which flatters both models equally.
- **Hand annotations** have their own error, especially for blurred or hidden limbs.
- **Good for:** spotting *systematic* shape errors (hands, knees, lean) and comparing posture versions. It doesn't validate absolute joint angles.
