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

## Results

**Median mean-joint error per frame (cm):**

| discipline | frames | posture v2 | baseline (banked, 50/50) | v2 better in |
|---|---|---|---|---|
| Giant Slalom | 663 | **10.9** | 11.4 | 64% |
| Slalom | 533 | **10.5** | 10.8 | 53% |
| Combined Slalom | 395 | **12.6** | 13.4 | 66% |
| Super G | 152 | **13.1** | 13.3 | 57% |
| Downhill | 29 | **17.2** | 18.1 | 83% |
| Follow cam | 134 | 11.5 | 11.5 | 60% |
| **All** | 1,964 | **11.3** | 11.7 | 61% |

**By joint (median cm, all frames):**

| | v2 | baseline |
|---|---|---|
| neck | 5.8 | 6.1 |
| head | 8.9 | 8.7 |
| shoulders | 8.8–9.4 | 9.5–9.7 |
| elbows | 8.6–8.7 | 8.8–9.2 |
| hips | 9.4–9.8 | 9.6–9.9 |
| ankles | 9.5–10.2 | 10.3–10.4 |
| skis (tip, toe, heel, tail) | 9.6–11.8 | 10.0–12.1 |
| **knees** | **12.7–13.1** | 13.3–14.3 |
| **hands** | **19.2–20.2** | 19.1–20.1 |

**Which model setting and phase real GS/SL frames match best** (frame counts):

| settings | initiation | shaping | finish | transition |
|---|---|---|---|---|
| GS 55° | 138 | **294** | 60 | 174 |
| GS 60° | 71 | 44 | 45 | 210 |
| GS 65° | 0 | 0 | 0 | 0 |
| SL 55° | 115 | **184** | 114 | 136 |
| SL 62° | 34 | 15 | 36 | 124 |
| SL 70° | 55 | 0 | 17 | 98 |

## What it tells us

1. **Posture v2 is closer to real racers than the banked posture** in every discipline. The biggest gains are at the knees (angulation and the folded inside leg) and in the lower body generally. The gains are modest (≈0.5 cm median), and the error floor is about 10 cm.
2. **The racer settings must use realistic lean.**
   - With only a 65° GS setting, most frames matched the *transition* postures: an upright body fits better than the model's very leaned mid-turn.
   - Offered lower-edge options, real GS frames chose **55°** and mid-turn **shaping**. The 65° setting was never chosen.
   - This agrees with Spörri 2012: GS lean averaged about 43° and peaked at about 59°.
   - For the viewer: a "GS racer" preset should sit around 55° edge, not 65–70°.
3. **Hands were the largest error, about 20 cm (twice any other joint).** The first-guess rule held the hands too low and too narrow. They have been calibrated from these fits (next section).
4. **The knees are next, at about 13 cm.** Likely causes: the knee-angulation split, the inside-leg fold, or the stance width. Worth breaking down by inside vs. outside leg.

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

## Limits

- **2D only, unknown cameras.** Depth is ambiguous, so errors along the camera's line of sight are invisible.
- **Weak-perspective projection.** Wide-angle close-ups bend the picture slightly.
- **Racers in gates, not free skiing,** and the fit picks the best of about 1,600 candidates, which flatters both models equally.
- **Hand annotations** have their own error, especially for blurred or hidden limbs.
- **Good for:** spotting *systematic* shape errors (hands, knees, lean) and comparing posture versions. It doesn't validate absolute joint angles.
