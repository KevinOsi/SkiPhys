# Research notes

Milestone 1 of [DESIGN.md](../DESIGN.md): what the sources actually say, checked against the documents themselves. Every number the model uses must trace back to one of these files.

| File | Contents |
|---|---|
| [coaching-frameworks.md](coaching-frameworks.md) | PSIA, CSIA, U.S. Ski & Snowboard and Alpine Canada: movement frameworks, turn phases, the carving cues, and the drills, with page references |
| [turn-physics.md](turn-physics.md) | The equations of a carved turn, the limits on carving, parameter values, and how SkiPhys will use them |
| [measured-data.md](measured-data.md) | Measured values used to check the model: forces under each foot, the inside/outside split, where pressure sits on the sole, knee loads, edge angles, turn radii |
| [body-mechanics.md](body-mechanics.md) | Whole-body mechanics: load split between skis, angulation by segment, counter-rotation, flexion, fore/aft, joint loads, and the spec for posture v2 |
| [validation.md](validation.md) | The posture checked against 1,982 hand-annotated race photos (Ski 2DPose): method, results, what to fix next |
| [body-model.md](body-model.md) | Body-segment masses and centres of mass (de Leva 1996) for the simplified human |
| [open-questions.md](open-questions.md) | Places where the sources disagree with each other or with coaching lore, and gaps in the data |

## How sources were read (2026-12-03)

- **Coaching PDFs:** downloaded, text extracted with `pdftotext`, read directly. Page numbers are the document's own.
- **Papers:** read from open-access full text (PMC, arXiv, journal sites, conference proceedings). Where only part of a paper could be read, the note says so.
- Nothing is filled in from memory. Anything not verified is marked **unverified**.

## Source register

| Source | Status | Used for |
|---|---|---|
| PSIA-AASI, *The Learning Connection & Discipline-Specific Fundamentals* (2023) | Read in full | Five alpine fundamentals |
| PSIA, *Alpine Skiing Technical Skills Performance Guide* v4.0 (2026) | Searched for key terms | Turn-phase terms (initiation / shaping / finish) |
| CADS, *Ski Teaching Methodology Reference Guide*, "based on past and current CSIA concepts" (Fall 2020) | Read in full | CSIA Technical Reference, 5 Skills, terminology. **A secondary source for CSIA**: the CSIA member manual sits behind a login |
| CSIA *Skier Development Program Guide* | **Not read** (file over the download size limit) | — |
| U.S. Ski & Snowboard, *Level 100 Alpine Coaching Manual* (© 2014) | Technique, phase and drill sections read | Planes of motion, core movements, turn phases, fore/aft pressure through the turn, drill definitions |
| USSA *SkillsQuest* Phase 2/3 task sheets and summary | Read | Scoring criteria for outside-ski turns and lane changes (ski lengths for edge change, % carved, three-plane evaluation) |
| Alpine Canada, *Drills and Exercises: Technical Free Skiing and Gate Training* (© 2016) | Framework and carving drills read | Movement categories and drill purposes |
| Komissarov 2018/2019, *Modelling of carving turns in alpine skiing*, arXiv:1812.02539 | Equations 1–64 and Sections VII–IX read directly | **Core turn physics** |
| Jentschura & Fahrbach 2004, *Can. J. Phys.* 82:249 (arXiv:physics/0310086) | Read | The ideal-carving equation; speed limit check values |
| Falda-Buscaiot et al. 2017, *PLoS ONE* 12:e0176975 | Full text read (supplementary tables not read) | Plantar pressure by turn phase, outside/inside split |
| Nakazato, Scheiber & Müller 2011, *J Sports Sci Med* 10:754 | Read | Force plate vs insole loads under each foot |
| Klous, Müller & Schwameder 2007, ISBS proceedings | Read | Knee forces and moments, inside vs outside leg |
| Reid et al. 2020, *Front. Sports Act. Living* 2:25 | Read | Slalom edge angles, measured vs predicted radius |
| Gilgien et al. 2013, *Sensors* 13:9821 | First ~55% read | External-force equations (drag, ground reaction force) |
| Spörri et al. 2012, *Int J Sports Sci Coach* 7(4) | Searched | Turn phase definitions (COM-radius based) |
| Kim 2020, *Korean J Sport Biomech* 30(3):205 | Tables read (PDF text extracted) | **Segment-to-ski tilt and rotation by phase**, carving vs basic, long vs short |
| Yoon et al. 2017, *Korean J Sport Biomech* 27(2):91 | Read (PDF text extracted) | Counter-rotation → hip angulation → edge angle; hip vs knee angulation |
| Alhammoud et al. 2020, *Front Sports Act Living* 2:56 | Read | Knee/hip extremes, inside vs outside leg, 20 national-team racers |
| Heinrich, van den Bogert & Nachbauer 2022, *Front Bioeng Biotechnol* 10:894568 | Tables verified | Full-body joint angles and moments, ~60% outside load (simulated) |
| Gao et al. 2024, arXiv:2411.08056 | Results read (PDF text extracted) | Outside-ski force share 80% (intermediate) vs 99% (beginner); 60–80% literature range |
| Zorko et al. 2015, *J Sports Sci Med* 14:606 | Text read (tables not) | Outside-knee flexion, valgus, rotation in carving |
| Fasel et al. 2017, *Front Physiol* 8:850 | Read | CoM-to-ankle distance ranges: inside leg moves 3× more than outside |
| Spörri et al. 2012, *BJSM* 46:1072; Spörri et al. 2016, *BJSM* 50:14 | Read | Lean from the outside ankle, fore/aft, edge angle, ground reaction force by phase |
| Debertin et al. 2022, *Front Bioeng Biotechnol* 10:1003619 | Read (first half verbatim) | Carving more crouched and further back than parallel; upper-body rotation (conflict noted) |
| Supej & Holmberg 2019, *Front Physiol* 10:111 | Read (first half verbatim) | Review: extension/flexion timing, cross-under |
| Klous et al. 2012, *J Appl Biomech* 28:655 | **Not read** (paywalled) | — |
| Fasel et al. 2016, *Remote Sensing* 8:671 (CC-BY) | Full text read | Methods paper: 8-segment body model (two trunk segments), CoM from IMUs + dGNSS within 8 cm. No joint-angle values |
| Spörri et al. 2016, *Orthop J Sports Med* 4(2) (PMC4772347) | Tables read | **Measured trunk bend and twist, GS vs slalom**, top-level racers |
| Spörri et al. 2018, *Orthop J Sports Med* 6(1) (PMC5761919) | Full text read | Trunk bend and twist through GS turns, 7 European Cup racers, 224 turns |
| Bachmann, Spörri, Fua & Rhodin 2019 (3DV), Ski 2DPose dataset | Downloaded locally (not redistributed) | 2D joint annotations of 1,982 race frames for validation |
| de Leva 1996, *J Biomech* 29:1223, via the BMC notebooks (CC-BY-4.0) | Table values read | Segment parameters |
