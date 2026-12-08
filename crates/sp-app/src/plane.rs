//! Plane view: a flat wireframe of the skier seen from the front, back or side, held still on
//! screen, with the forces drawn in the same plane.
//!
//! The view's axes are locked to the skier: across their skis (made level) and straight up
//! (gravity). The skier never turns in the picture and the slope is not drawn; a level ground
//! line and a plumb line through the feet stay fixed on screen. Every point is projected straight
//! onto that plane (no perspective), so only the body's movement in it shows: from the front or
//! back, leaning out to one side, rising tall over the feet at the edge change and leaning out to
//! the other; from the side, folding at the joints and moving fore and aft.

use bevy::prelude::Vec3;
use bevy_egui::egui;
use egui::{Align2, Color32, FontId, Pos2, Rect, Shape, Stroke, Ui, Vec2};

use crate::camera::FixedHold;
use crate::model::{Model, Playback};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlaneDir {
    /// Facing the skier, looking back along their skis.
    Front,
    /// From behind the skier, looking along their skis.
    Back,
    /// From the skier's left.
    Left,
    /// From the skier's right.
    Right,
}

impl PlaneDir {
    pub const ALL: [PlaneDir; 4] = [
        PlaneDir::Front,
        PlaneDir::Back,
        PlaneDir::Left,
        PlaneDir::Right,
    ];

    pub fn label(self) -> &'static str {
        match self {
            PlaneDir::Front => "front",
            PlaneDir::Back => "back",
            PlaneDir::Left => "left side",
            PlaneDir::Right => "right side",
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            PlaneDir::Front => "Facing the skier: sideways lean and rising over the feet",
            PlaneDir::Back => "From behind the skier, as if following them",
            PlaneDir::Left => "From the skier's left: knee bend and fore/aft",
            PlaneDir::Right => "From the skier's right: knee bend and fore/aft",
        }
    }

    /// Front and back views look along the skis, the plane the lean swings through.
    fn sees_lean(self) -> bool {
        matches!(self, PlaneDir::Front | PlaneDir::Back)
    }
}

pub struct PlaneView {
    pub dir: PlaneDir,
    pub hold: FixedHold,
}

impl Default for PlaneView {
    fn default() -> Self {
        Self {
            dir: PlaneDir::Front,
            hold: FixedHold::Feet,
        }
    }
}

/// Force arrows: metres of arrow per body weight (the same scale as the 3D view).
const BW_METRES: f32 = 0.6;
const SKI_WIDTH: f32 = 0.075;

const BG: Color32 = Color32::from_rgb(24, 28, 34);
const BODY: Color32 = Color32::from_rgb(225, 228, 235);
const OUTSIDE: Color32 = Color32::from_rgb(255, 150, 70);
const INSIDE: Color32 = Color32::from_rgb(110, 180, 255);
const POLE: Color32 = Color32::from_rgb(120, 125, 135);
const SKI: Color32 = Color32::from_rgb(70, 140, 235);
const SNOW: Color32 = Color32::from_rgb(200, 215, 235);
const GRAVITY: Color32 = Color32::from_rgb(170, 170, 170);
const SNOW_OUT: Color32 = Color32::from_rgb(235, 60, 80);
const SNOW_IN: Color32 = Color32::from_rgb(240, 140, 150);
const NET: Color32 = Color32::from_rgb(90, 210, 120);
const COM: Color32 = Color32::from_rgb(255, 165, 0);

pub fn show(ui: &mut Ui, model: &Model, pb: &Playback, view: &mut PlaneView) {
    ui.horizontal_wrapped(|ui| {
        ui.label("Look from");
        for d in PlaneDir::ALL {
            ui.selectable_value(&mut view.dir, d, d.label())
                .on_hover_text(d.hint());
        }
    });
    ui.horizontal(|ui| {
        ui.label("Hold still");
        ui.selectable_value(&mut view.hold, FixedHold::Feet, "feet")
            .on_hover_text("The feet stay put and the body moves over them.");
        ui.selectable_value(&mut view.hold, FixedHold::Com, "centre of mass")
            .on_hover_text("The body stays put and the legs move under it.");
    });
    let (rect, _) = ui.allocate_exact_size(ui.available_size(), egui::Sense::hover());
    draw(ui, rect, model, pb, view);
}

fn draw(ui: &Ui, rect: Rect, model: &Model, pb: &Playback, view: &PlaneView) {
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 4.0, BG);

    let r = model.sample_at(pb.t);
    let pose = model.pose(&r);
    let at = |p: [f64; 3]| model.to_world(add(r.ski, p));

    // Axes locked to the skier, so they never turn in the picture: forward is the way the skis
    // point; across is level and square to the skis; up is square to both. Up only tips from
    // gravity by the slope's pitch along the skis, which keeps the slope out of the picture: the
    // skis stay level on screen, and the sideways lean is still measured against true vertical.
    let fw = model
        .dir_to_world(pose.ski_forward)
        .try_normalize()
        .unwrap_or(Vec3::Z);
    let right = fw.cross(Vec3::Y).try_normalize().unwrap_or(Vec3::NEG_X);
    let forward = fw;
    let up = right.cross(forward);
    let gravity_up = Vec3::Y;
    let look = match view.dir {
        PlaneDir::Front => -forward,
        PlaneDir::Back => forward,
        PlaneDir::Left => right,
        PlaneDir::Right => -right,
    };
    let across = look.cross(up); // screen right

    // Hold the chosen point still at a fixed place on screen.
    let com = at(pose.com);
    let load = at(pose.load_point);
    let (anchor, origin) = match view.hold {
        FixedHold::Feet => (
            load,
            Pos2::new(
                rect.center().x,
                rect.bottom() - (0.22 * rect.height()).max(125.0),
            ),
        ),
        FixedHold::Com => (
            com,
            Pos2::new(rect.center().x, rect.top() + 0.42 * rect.height()),
        ),
    };
    // Room for the body plus the force arrows. Held at the feet, the body swings well to the side.
    let span = match view.hold {
        FixedHold::Com => 2.2,
        FixedHold::Feet => 3.4,
    };
    let ppm = ((0.78 * rect.height() - 50.0) / 2.0)
        .min(rect.width() / span)
        .max(1.0);
    let vec = |v: Vec3| Vec2::new(v.dot(across), -v.dot(up)) * ppm;
    let pos = |p: Vec3| origin + vec(p - anchor);

    // Reference axes through the load point: a level ground line and a plumb line. The slope is
    // left out on purpose, so the body's movement is read against level and vertical alone.
    let p0 = pos(load);
    painter.line_segment(
        [Pos2::new(rect.left(), p0.y), Pos2::new(rect.right(), p0.y)],
        Stroke::new(2.0, SNOW),
    );
    painter.line_segment(
        [p0, Pos2::new(p0.x, rect.top())],
        Stroke::new(1.5, Color32::from_gray(110)),
    );

    // Skis: the outline of each ski's base, so the edge angle shows from the front.
    let nn = model.dir_to_world(pose.ski_normal).normalize_or_zero();
    let lat = nn.cross(fw) * (0.5 * SKI_WIDTH);
    let half = fw * (0.5 * model.body.ski_length as f32);
    for c in pose.ski_centre {
        let c = at(c);
        let pts = [
            pos(c + half + lat),
            pos(c + half - lat),
            pos(c - half - lat),
            pos(c - half + lat),
        ];
        // Separate segments, not one closed path: seen end-on the outline is very thin, and a
        // path's corner joins would draw it as long spikes.
        for k in 0..4 {
            painter.line_segment([pts[k], pts[(k + 1) % 4]], Stroke::new(3.0, SKI));
        }
    }

    // Lean line: from the load point to the centre of mass (the snow's push runs along it).
    painter.add(Shape::dashed_line(
        &[p0, pos(com)],
        Stroke::new(1.5, SNOW_OUT.gamma_multiply(0.6)),
        5.0,
        4.0,
    ));

    // Body wireframe: outside limbs orange, inside limbs blue.
    let side_colour = |name: &str| -> Color32 {
        let idx = if name.ends_with('+') {
            Some(0)
        } else if name.ends_with('-') {
            Some(1)
        } else {
            None
        };
        match idx {
            Some(i) if i == pose.outside => OUTSIDE,
            Some(_) => INSIDE,
            None => BODY,
        }
    };
    for (name, a, b) in pose.segments() {
        let (colour, width) = if name.starts_with("pole") {
            (POLE, 1.5)
        } else {
            (side_colour(name), 3.0)
        };
        painter.line_segment([pos(at(a)), pos(at(b))], Stroke::new(width, colour));
    }
    for i in 0..2 {
        let c = if i == pose.outside { OUTSIDE } else { INSIDE };
        for j in [
            pose.ankle[i],
            pose.knee[i],
            pose.hip[i],
            pose.shoulder[i],
            pose.elbow[i],
            pose.hand[i],
        ] {
            painter.circle_filled(pos(at(j)), 3.5, c);
        }
    }
    painter.circle_stroke(pos(at(pose.head)), 0.11 * ppm, Stroke::new(2.0, BODY));

    // Forces, in body weights. Only the part of each force lying in this plane shows.
    let dir = (com - load).normalize_or_zero();
    let g = r.s.g_load as f32;
    let share = pose.angles.outside_share as f32;
    for i in 0..2 {
        let part = if i == pose.outside {
            share
        } else {
            1.0 - share
        };
        let colour = if i == pose.outside { SNOW_OUT } else { SNOW_IN };
        painter.arrow(
            pos(at(pose.ski_centre[i])),
            vec(dir * g * part * BW_METRES),
            Stroke::new(2.5, colour),
        );
    }
    let cp = pos(com);
    painter.arrow(cp, vec(-gravity_up * BW_METRES), Stroke::new(2.5, GRAVITY));
    let net = dir * g - gravity_up;
    painter.arrow(cp, vec(net * BW_METRES), Stroke::new(2.5, NET));
    painter.circle_filled(cp, 6.0, COM);
    painter.circle_stroke(cp, 6.0, Stroke::new(1.5, Color32::BLACK));

    // Numbers at the top, legend at the bottom.
    let text = |p: Pos2, align: Align2, s: String, colour: Color32| {
        painter.text(p, align, s, FontId::proportional(13.0), colour);
    };
    let tl = rect.left_top() + Vec2::new(8.0, 8.0);
    text(
        tl,
        Align2::LEFT_TOP,
        format!("{}  ·  load {:.2} g", r.s.phase.name(), r.s.g_load),
        BODY,
    );
    if view.dir.sees_lean() {
        text(
            tl + Vec2::new(0.0, 18.0),
            Align2::LEFT_TOP,
            format!(
                "lean {:.0}°  ·  edge {:.0}°  ·  angulation {:.0}°",
                r.s.lean.abs().to_degrees(),
                r.s.edge.abs().to_degrees(),
                (r.s.edge - r.s.lean).abs().to_degrees()
            ),
            BODY,
        );
    } else {
        let a = &pose.angles;
        text(
            tl + Vec2::new(0.0, 18.0),
            Align2::LEFT_TOP,
            format!(
                "knees {:.0}° / {:.0}°  ·  centre of mass {:.0} cm {}",
                a.outside_knee_flexion,
                a.inside_knee_flexion,
                a.com_fore_aft.abs() * 100.0,
                if a.com_fore_aft >= 0.0 {
                    "ahead"
                } else {
                    "back"
                }
            ),
            BODY,
        );
    }

    let mut y = rect.bottom() - 8.0;
    for (colour, label) in [
        (INSIDE, "inside arm and leg"),
        (OUTSIDE, "outside arm and leg"),
        (NET, "net force: what turns the skier"),
        (SNOW_IN, "snow on the inside ski"),
        (SNOW_OUT, "snow on the outside ski"),
        (GRAVITY, "gravity (1 body weight)"),
    ] {
        let x = rect.left() + 8.0;
        painter.line_segment(
            [Pos2::new(x, y - 7.0), Pos2::new(x + 18.0, y - 7.0)],
            Stroke::new(2.5, colour),
        );
        text(
            Pos2::new(x + 24.0, y),
            Align2::LEFT_BOTTOM,
            label.into(),
            Color32::from_gray(190),
        );
        y -= 17.0;
    }
}

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
