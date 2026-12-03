# Research notes

Milestone 1 of [DESIGN.md](../DESIGN.md): what the sources actually say, checked against the documents themselves. Every number the model uses must trace back to one of these files.

| File | Contents |
|---|---|
| [coaching-frameworks.md](coaching-frameworks.md) | PSIA, CSIA, U.S. Ski & Snowboard and Alpine Canada: movement frameworks, turn phases, the carving cues, and the drills, with page references |
| [turn-physics.md](turn-physics.md) | The equations of a carved turn, the limits on carving, parameter values, and how SkiPhys will use them |
| [measured-data.md](measured-data.md) | Measured values used to check the model: forces under each foot, the inside/outside split, where pressure sits on the sole, knee loads, edge angles, turn radii |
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
| Spörri et al. 2016 (GS sidecut 30/35/40 m), PMC4717421 | **Not read** (site blocked automated access) | — |
| de Leva 1996, *J Biomech* 29:1223, via the BMC notebooks (CC-BY-4.0) | Table values read | Segment parameters |
