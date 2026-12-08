//! The panels around the 3D view: a tabbed control panel on the right, the plane view on the
//! left, and the timeline with strip charts at the bottom. Each can be shown or hidden.

use bevy::camera::Viewport;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use bevy_egui::{egui, EguiContexts};
use egui::{Color32, LayerId, RichText, Ui, UiBuilder};
use egui_plot::{Legend, Line, Plot, PlotPoints, VLine};
use sp_model::posture::STANCES;
use sp_model::turn::Phase;

use crate::camera::{CameraMode, CameraRig, FixedHold, FixedLevel};
use crate::model::{Model, Playback};
use crate::plane::{self, PlaneView};
use crate::scene::Overlays;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    /// Sliders and stance: what turn to make.
    Turn,
    /// Readouts: the turn, this moment, the body.
    Numbers,
    /// Camera and overlays for the 3D view.
    View,
}

/// Which panels are open, and their settings.
#[derive(Resource)]
pub struct Layout {
    pub tab: Tab,
    pub controls: bool,
    pub plane: bool,
    pub charts: bool,
    pub plane_view: PlaneView,
}

impl Default for Layout {
    fn default() -> Self {
        Self {
            tab: Tab::Turn,
            controls: true,
            plane: true,
            charts: true,
            plane_view: PlaneView::default(),
        }
    }
}

const WARN: Color32 = Color32::from_rgb(230, 150, 40);
const ERR: Color32 = Color32::from_rgb(220, 70, 70);

fn phase_colour(p: Phase) -> Color32 {
    match p {
        Phase::Initiation => Color32::from_rgb(90, 160, 230),
        Phase::Shaping => Color32::from_rgb(80, 190, 120),
        Phase::Finish => Color32::from_rgb(235, 175, 60),
        Phase::Transition => Color32::from_rgb(160, 160, 170),
    }
}

#[allow(clippy::too_many_arguments)]
pub fn ui(
    mut contexts: EguiContexts,
    mut model: ResMut<Model>,
    mut pb: ResMut<Playback>,
    mut rig: ResMut<CameraRig>,
    mut overlays: ResMut<Overlays>,
    mut layout: ResMut<Layout>,
    mut camera: Query<&mut Camera, With<Camera3d>>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut dirty: Local<bool>,
) -> Result {
    let ctx = contexts.ctx_mut()?;
    let screen = ctx.viewport_rect();
    let mut root = Ui::new(
        ctx.clone(),
        "root".into(),
        UiBuilder::new()
            .layer_id(LayerId::background())
            .max_rect(screen),
    );
    let layout = &mut *layout;

    // The timeline goes first so it spans the full width. Separate ids, so the full timeline
    // keeps its own height when the charts come back.
    let bottom = if layout.charts {
        egui::Panel::bottom("timeline")
            .resizable(true)
            .default_size(250.0)
    } else {
        egui::Panel::bottom("timeline_compact").exact_size(62.0)
    }
    .show(&mut root, |ui| timeline(ui, &model, &mut pb, layout))
    .response
    .rect
    .height();

    let mut right = 0.0;
    if layout.controls {
        right = egui::Panel::right("controls")
            .resizable(true)
            .default_size(300.0)
            .show(&mut root, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("SkiPhys").strong());
                    ui.separator();
                    for (t, name) in [
                        (Tab::Turn, "Turn"),
                        (Tab::Numbers, "Numbers"),
                        (Tab::View, "View"),
                    ] {
                        ui.selectable_value(&mut layout.tab, t, name);
                    }
                });
                ui.separator();
                egui::ScrollArea::vertical().show(ui, |ui| match layout.tab {
                    Tab::Turn => turn_tab(ui, &mut model, &mut dirty),
                    Tab::Numbers => numbers_tab(ui, &model, &pb),
                    Tab::View => view_tab(ui, &mut rig, &mut overlays),
                });
            })
            .response
            .rect
            .width();
    }

    let mut left = 0.0;
    if layout.plane {
        left = egui::Panel::left("plane")
            .resizable(true)
            .default_size(420.0)
            .show(&mut root, |ui| {
                plane::show(ui, &model, &pb, &mut layout.plane_view)
            })
            .response
            .rect
            .width();
    }

    // Solve once a slider is let go (a solve takes a fraction of a second).
    if *dirty && !ctx.input(|i| i.pointer.any_down()) {
        *dirty = false;
        if model.inputs != model.shown || model.error.is_some() {
            model.resolve();
        }
    }

    // The 3D view gets whatever the panels leave.
    if let Ok(mut cam) = camera.single_mut() {
        let scale = window.scale_factor();
        let size = UVec2::new(window.physical_width(), window.physical_height());
        let x = ((left * scale) as u32).min(size.x.saturating_sub(1));
        let w = (size.x as f32 - (left + right) * scale).max(1.0) as u32;
        let h = (size.y as f32 - bottom * scale).max(1.0) as u32;
        cam.viewport = Some(Viewport {
            physical_position: UVec2::new(x, 0),
            physical_size: UVec2::new(w, h),
            ..default()
        });
    }
    Ok(())
}

fn turn_tab(ui: &mut Ui, model: &mut Model, dirty: &mut bool) {
    ui.label(RichText::new("Turn").strong());
    let i = &mut model.inputs;
    let mut changed = false;
    changed |= ui
        .add(egui::Slider::new(&mut i.speed_kmh, 10.0..=70.0).text("speed (km/h, average)"))
        .changed();
    changed |= ui
        .add(egui::Slider::new(&mut i.slope_deg, 0.0..=35.0).text("slope (°)"))
        .changed();
    changed |= ui
        .add(egui::Slider::new(&mut i.sidecut_m, 10.0..=35.0).text("ski radius (m)"))
        .changed();
    changed |= ui
        .add(egui::Slider::new(&mut i.edge_deg, 10.0..=80.0).text("peak edge angle (°)"))
        .changed();
    if changed {
        *dirty = true;
    }
    if model.inputs != model.shown && model.error.is_none() {
        ui.label(RichText::new("Solving when you let go…").italics());
    }
    if let Some(e) = &model.error {
        ui.label(
            RichText::new(format!(
                "No steady turn for these settings. {e} Still showing the last solved turn."
            ))
            .color(ERR),
        );
    }

    ui.add_space(4.0);
    ui.label(RichText::new("Stance").strong());
    let before = model.body.stance_width;
    ui.horizontal_wrapped(|ui| {
        for st in &STANCES {
            let on = (model.body.stance_width - st.width).abs() < 1e-3;
            if ui
                .selectable_label(on, st.name)
                .on_hover_text(st.note)
                .clicked()
            {
                model.body.stance_width = st.width;
            }
        }
    });
    ui.add(
        egui::Slider::new(&mut model.body.stance_width, 0.10..=0.50)
            .step_by(0.01)
            .text("feet apart on the snow (m)"),
    );
    if model.body.stance_width != before {
        // The turn itself doesn't change (the physics is a point mass); the body and the tracks do.
        model.generation += 1;
    }

    let warnings = &model.run.summary.warnings;
    if !warnings.is_empty() {
        ui.separator();
        for w in warnings {
            ui.label(RichText::new(w.explain()).color(WARN));
        }
    }
}

fn numbers_tab(ui: &mut Ui, model: &Model, pb: &Playback) {
    let s = &model.run.summary;
    egui::CollapsingHeader::new(RichText::new("This turn").strong())
        .default_open(true)
        .show(ui, |ui| {
            egui::Grid::new("summary")
                .num_columns(2)
                .striped(true)
                .show(ui, |ui| {
                    let row = |ui: &mut Ui, k: &str, v: String| {
                        ui.label(k);
                        ui.label(v);
                        ui.end_row();
                    };
                    row(
                        ui,
                        "one turn",
                        format!(
                            "{:.2} s, {:.0} m of track",
                            s.turn_duration, s.turn_track_length
                        ),
                    );
                    row(
                        ui,
                        "edges change at",
                        format!(
                            "{:.0}° from the fall line",
                            s.edge_change_heading.to_degrees()
                        ),
                    );
                    row(ui, "tightest radius", format!("{:.1} m", s.min_radius));
                    row(
                        ui,
                        "peak load",
                        format!(
                            "{:.2} g, {:.0}° past the fall line",
                            s.peak_g,
                            s.peak_g_heading.to_degrees()
                        ),
                    );
                    row(ui, "peak lean", format!("{:.0}°", s.peak_lean.to_degrees()));
                    row(
                        ui,
                        "clean-carve speed limit",
                        format!("{:.0} km/h", s.carving_speed_limit * 3.6),
                    );
                });
        });
    let r = model.sample_at(pb.t);
    egui::CollapsingHeader::new(RichText::new("Right now").strong())
        .default_open(true)
        .show(ui, |ui| {
            egui::Grid::new("now")
                .num_columns(2)
                .striped(true)
                .show(ui, |ui| {
                    let row = |ui: &mut Ui, k: &str, v: String| {
                        ui.label(k);
                        ui.label(v);
                        ui.end_row();
                    };
                    row(ui, "phase", r.s.phase.name().to_string());
                    row(ui, "speed", format!("{:.1} km/h", r.s.speed * 3.6));
                    row(ui, "load", format!("{:.2} g", r.s.g_load));
                    row(
                        ui,
                        "edge angle",
                        format!("{:.0}°", r.s.edge.abs().to_degrees()),
                    );
                    row(
                        ui,
                        "edge needed",
                        if r.s.edge_needed.is_nan() {
                            "more than 85°".into()
                        } else {
                            format!("{:.0}°", r.s.edge_needed.abs().to_degrees())
                        },
                    );
                    row(ui, "lean", format!("{:.0}°", r.s.lean.abs().to_degrees()));
                    row(
                        ui,
                        "angulation",
                        format!("{:.0}°", (r.s.edge - r.s.lean).abs().to_degrees()),
                    );
                    let radius = if r.s.curvature.abs() > 1e-6 {
                        format!("{:.1} m", 1.0 / r.s.curvature.abs())
                    } else {
                        "straight".into()
                    };
                    row(ui, "radius", radius);
                });
        });
    let pose = model.pose(&r);
    let a = &pose.angles;
    egui::CollapsingHeader::new(RichText::new("Body").strong())
        .default_open(true)
        .show(ui, |ui| {
            egui::Grid::new("body")
                .num_columns(2)
                .striped(true)
                .show(ui, |ui| {
                    let row = |ui: &mut Ui, k: &str, v: String| {
                        ui.label(k);
                        ui.label(v);
                        ui.end_row();
                    };
                    row(
                        ui,
                        "outside / inside ski",
                        format!(
                            "{:.0}% / {:.0}%  ({:.2} / {:.2} BW)",
                            a.outside_share * 100.0,
                            (1.0 - a.outside_share) * 100.0,
                            a.outside_share * r.s.g_load,
                            (1.0 - a.outside_share) * r.s.g_load
                        ),
                    );
                    row(
                        ui,
                        "knee bend outside / inside",
                        format!(
                            "{:.0}° / {:.0}°",
                            a.outside_knee_flexion, a.inside_knee_flexion
                        ),
                    );
                    row(
                        ui,
                        "angulation at knee / hip",
                        format!("{:.0}° / {:.0}°", a.knee_angulation, a.hip_angulation),
                    );
                    row(ui, "upper body facing", counter_text(a.trunk_counter));
                    row(ui, "pelvis facing", counter_text(a.pelvis_counter));
                    row(ui, "ankle bend", format!("{:.0}°", a.ankle_dorsiflexion));
                    row(
                        ui,
                        "feet apart across the body",
                        format!(
                            "{:.0} cm, inside foot {:.0} cm higher",
                            a.feet_across_body * 100.0,
                            a.inside_foot_raised * 100.0
                        ),
                    );
                    row(
                        ui,
                        "centre of mass",
                        format!(
                            "{:.0} cm {} the outside ankle",
                            a.com_fore_aft.abs() * 100.0,
                            if a.com_fore_aft >= 0.0 {
                                "ahead of"
                            } else {
                                "behind"
                            }
                        ),
                    );
                });
        });
    egui::CollapsingHeader::new("How the body is posed")
        .default_open(false)
        .show(ui, |ui| {
            ui.label(
                RichText::new(
                    "Posture v2: the snow's push acts between the feet, weighted toward the outside ski (50% at the \
                     edge change, 75% after the fall line, as measured). Knee/hip angulation and counter-rotation \
                     follow Kim 2020's carving data by phase; the hip angulation is then adjusted so the centre of mass \
                     sits exactly on the lean line the physics requires. See docs/research/body-mechanics.md.",
                )
                .small()
                .italics(),
            );
        });
}

fn view_tab(ui: &mut Ui, rig: &mut CameraRig, overlays: &mut Overlays) {
    ui.label(RichText::new("Camera").strong());
    ui.horizontal_wrapped(|ui| {
        for m in CameraMode::ALL {
            ui.selectable_value(&mut rig.mode, m, m.label());
        }
    });
    ui.add(
        egui::Slider::new(&mut rig.distance, 1.5..=60.0)
            .logarithmic(true)
            .text("distance (m)"),
    );
    if rig.mode == CameraMode::SkierFixed {
        ui.label(
            RichText::new(
                "The skier holds still, facing the way they travel; the hill moves past.",
            )
            .small(),
        );
        ui.horizontal(|ui| {
            ui.label("Look from");
            for (name, yaw, pitch) in [
                ("behind", 0.0, 0.15),
                ("front", std::f32::consts::PI, 0.15),
                ("left", -std::f32::consts::FRAC_PI_2, 0.1),
                ("right", std::f32::consts::FRAC_PI_2, 0.1),
                ("above", 0.0, 1.45),
            ] {
                if ui.button(name).clicked() {
                    rig.fixed_yaw = yaw;
                    rig.fixed_pitch = pitch;
                }
            }
        });
        ui.horizontal(|ui| {
            ui.label("Keep level");
            ui.selectable_value(&mut rig.level, FixedLevel::Gravity, "gravity")
                .on_hover_text("Vertical stays vertical: you see the skier lean into each turn.");
            ui.selectable_value(&mut rig.level, FixedLevel::Lean, "skier")
                .on_hover_text(
                    "The line from the feet to the centre of mass stays vertical: the skier stays upright and the snow tilts under them.",
                );
        });
        ui.horizontal(|ui| {
            ui.label("Hold still");
            ui.selectable_value(&mut rig.hold, FixedHold::Com, "centre of mass")
                .on_hover_text("The body stays put and the legs swing in and out under it.");
            ui.selectable_value(&mut rig.hold, FixedHold::Feet, "feet")
                .on_hover_text("The feet stay put and the body moves across over them.");
        });
    }
    let hint = if rig.mode.draggable() {
        "Drag to swing around the skier. Scroll to zoom."
    } else {
        "Scroll to zoom. Orbit and Skier-fixed can also be dragged."
    };
    ui.label(RichText::new(hint).small());

    ui.separator();
    ui.label(RichText::new("Show").strong());
    ui.checkbox(&mut overlays.tracks, "ski tracks");
    ui.checkbox(&mut overlays.com_path, "centre-of-mass path (orange)");
    ui.checkbox(
        &mut overlays.forces,
        "forces: gravity (grey), snow on skis (red)",
    );
    ui.checkbox(&mut overlays.grid, "snow grid");
}

fn counter_text(deg: f64) -> String {
    if deg.abs() < 2.0 {
        "with the skis".into()
    } else if deg < 0.0 {
        format!("{:.0}° outward (counter)", -deg)
    } else {
        format!("{:.0}° into the turn", deg)
    }
}

fn timeline(ui: &mut Ui, model: &Model, pb: &mut Playback, layout: &mut Layout) {
    let dur = model.loop_duration();
    ui.horizontal(|ui| {
        if ui
            .button(if pb.playing { "⏸ Pause" } else { "▶ Play" })
            .clicked()
        {
            pb.playing = !pb.playing;
        }
        ui.add(
            egui::Slider::new(&mut pb.rate, 0.05..=2.0)
                .logarithmic(true)
                .text("× speed"),
        );
        ui.separator();
        if ui.button("Set A").clicked() {
            pb.a_mark = Some(pb.t / dur);
        }
        if ui.button("Set B").clicked() {
            let b = pb.t / dur;
            if let Some(a) = pb.a_mark {
                pb.ab = Some((a.min(b), a.max(b)));
            }
        }
        if ui.button("Clear loop").clicked() {
            pb.ab = None;
            pb.a_mark = None;
        }
        match (pb.ab, pb.a_mark) {
            (Some((a, b)), _) => ui.label(format!("looping {:.2}–{:.2} s", a * dur, b * dur)),
            (None, Some(a)) => ui.label(format!("A at {:.2} s; now set B", a * dur)),
            _ => ui
                .label("A–B loop")
                .on_hover_text("Set A and B to repeat part of the turn"),
        };
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.toggle_value(&mut layout.controls, "Controls")
                .on_hover_text("The tabbed panel on the right");
            ui.toggle_value(&mut layout.charts, "Charts")
                .on_hover_text("Strip charts of load, angles and speed");
            ui.toggle_value(&mut layout.plane, "Plane view")
                .on_hover_text("A flat wireframe of the skier with the forces, on the left");
            ui.label("Show:");
        });
    });

    // Phase strip, which doubles as the scrubber.
    let samples = model.loop_samples();
    let t0 = samples[0].t;
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), 22.0),
        egui::Sense::click_and_drag(),
    );
    let painter = ui.painter_at(rect);
    let x_of = |t: f64| rect.left() + rect.width() * (t / dur) as f32;
    let mut start = 0;
    for i in 1..=samples.len() {
        if i == samples.len() || samples[i].s.phase != samples[start].s.phase {
            let a = x_of(samples[start].t - t0);
            let b = x_of(if i == samples.len() {
                dur
            } else {
                samples[i].t - t0
            });
            let r =
                egui::Rect::from_min_max(egui::pos2(a, rect.top()), egui::pos2(b, rect.bottom()));
            painter.rect_filled(r, 0.0, phase_colour(samples[start].s.phase));
            if b - a > 60.0 {
                painter.text(
                    r.center(),
                    egui::Align2::CENTER_CENTER,
                    samples[start].s.phase.name(),
                    egui::FontId::proportional(12.0),
                    Color32::BLACK,
                );
            }
            start = i;
        }
    }
    if let Some((a, b)) = pb.ab {
        let r = egui::Rect::from_min_max(
            egui::pos2(x_of(a * dur), rect.top()),
            egui::pos2(x_of(b * dur), rect.bottom()),
        );
        painter.rect_stroke(
            r,
            0.0,
            egui::Stroke::new(2.0, Color32::WHITE),
            egui::StrokeKind::Inside,
        );
    }
    let x = x_of(pb.t);
    painter.line_segment(
        [egui::pos2(x, rect.top()), egui::pos2(x, rect.bottom())],
        egui::Stroke::new(3.0, Color32::BLACK),
    );
    if let Some(pos) = response.interact_pointer_pos() {
        pb.t = (((pos.x - rect.left()) / rect.width()) as f64).clamp(0.0, 0.9999) * dur;
    }

    if !layout.charts {
        return;
    }

    // Strip charts, linked on time.
    let series = |f: &dyn Fn(&sp_model::run::RunSample) -> f64| -> Vec<[f64; 2]> {
        samples
            .iter()
            .step_by(2)
            .map(|r| [r.t - t0, f(r)])
            .collect()
    };
    let playhead = || VLine::new("now", pb.t).color(Color32::BLACK).width(2.0);
    let h = ((ui.available_height() - 8.0) / 1.0).max(80.0);
    ui.columns(3, |cols| {
        Plot::new("load")
            .height(h)
            .link_axis("charts", [true, false])
            .legend(Legend::default())
            .include_y(0.0)
            .allow_scroll(false)
            .show(&mut cols[0], |p| {
                p.line(Line::new(
                    "g-load (BW)",
                    PlotPoints::from(series(&|r| r.s.g_load)),
                ));
                p.line(Line::new(
                    "outside ski (BW)",
                    PlotPoints::from(series(&|r| model.outside_share(r) * r.s.g_load)),
                ));
                p.line(Line::new(
                    "inside ski (BW)",
                    PlotPoints::from(series(&|r| (1.0 - model.outside_share(r)) * r.s.g_load)),
                ));
                p.vline(playhead());
            });
        Plot::new("angles")
            .height(h)
            .link_axis("charts", [true, false])
            .legend(Legend::default())
            .include_y(0.0)
            .allow_scroll(false)
            .show(&mut cols[1], |p| {
                p.line(Line::new(
                    "edge (°)",
                    PlotPoints::from(series(&|r| r.s.edge.abs().to_degrees())),
                ));
                p.line(Line::new(
                    "edge needed (°)",
                    PlotPoints::from(series(&|r| r.s.edge_needed.abs().to_degrees())),
                ));
                p.line(Line::new(
                    "lean (°)",
                    PlotPoints::from(series(&|r| r.s.lean.abs().to_degrees())),
                ));
                p.vline(playhead());
            });
        Plot::new("speed")
            .height(h)
            .link_axis("charts", [true, false])
            .legend(Legend::default())
            .allow_scroll(false)
            .show(&mut cols[2], |p| {
                p.line(Line::new(
                    "speed (km/h)",
                    PlotPoints::from(series(&|r| r.s.speed * 3.6)),
                ));
                p.vline(playhead());
            });
    });
}
