//! Named output channels with units, evidence tags and sources, and the CSV writer.
//!
//! The viewer reads only channels; it never computes physics (see `docs/DESIGN.md` §4.4).

use std::io::{self, Write};

use crate::run::{Run, RunSample};

/// How well a channel is backed (`docs/DESIGN.md` §5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Evidence {
    Physics,
    Measured,
    CoachingModel,
    Assumption,
}

impl Evidence {
    pub fn name(self) -> &'static str {
        match self {
            Evidence::Physics => "Physics",
            Evidence::Measured => "Measured",
            Evidence::CoachingModel => "Coaching model",
            Evidence::Assumption => "Assumption",
        }
    }
}

/// Description of one output channel.
pub struct Channel {
    /// Column name in CSV output.
    pub key: &'static str,
    pub unit: &'static str,
    pub evidence: Evidence,
    pub description: &'static str,
    /// Where the relationship comes from.
    pub source: &'static str,
    pub value: fn(&RunSample) -> f64,
}

const K: &str = "Komissarov 2018 (arXiv:1812.02539); Jentschura & Fahrbach 2004";

/// Every channel the model produces, in CSV column order.
pub const CHANNELS: &[Channel] = &[
    Channel {
        key: "t",
        unit: "s",
        evidence: Evidence::Physics,
        description: "Time",
        source: "",
        value: |r| r.t,
    },
    Channel {
        key: "turn",
        unit: "",
        evidence: Evidence::Physics,
        description: "Turn number",
        source: "",
        value: |r| r.turn as f64,
    },
    Channel {
        key: "progress",
        unit: "0-1",
        evidence: Evidence::Physics,
        description: "Progress through the turn",
        source: "",
        value: |r| r.progress,
    },
    Channel {
        key: "phase",
        unit: "code",
        evidence: Evidence::CoachingModel,
        description: "0 initiation, 1 shaping, 2 finish, 3 transition",
        source: "PSIA/USSS phase terms",
        value: |r| r.s.phase as u8 as f64,
    },
    Channel {
        key: "ski_x",
        unit: "m",
        evidence: Evidence::Physics,
        description: "Ski position across the slope",
        source: K,
        value: |r| r.ski[0],
    },
    Channel {
        key: "ski_y",
        unit: "m",
        evidence: Evidence::Physics,
        description: "Ski position down the fall line",
        source: K,
        value: |r| r.ski[1],
    },
    Channel {
        key: "com_x",
        unit: "m",
        evidence: Evidence::Assumption,
        description: "Centre of mass across the slope (fixed CoM height)",
        source: "Lean from balance; CoM height assumed",
        value: |r| r.com[0],
    },
    Channel {
        key: "com_y",
        unit: "m",
        evidence: Evidence::Assumption,
        description: "Centre of mass down the fall line",
        source: "Lean from balance; CoM height assumed",
        value: |r| r.com[1],
    },
    Channel {
        key: "com_z",
        unit: "m",
        evidence: Evidence::Assumption,
        description: "Centre of mass height above the snow",
        source: "Lean from balance; CoM height assumed",
        value: |r| r.com[2],
    },
    Channel {
        key: "heading_deg",
        unit: "deg",
        evidence: Evidence::Physics,
        description: "Direction of travel from the fall line",
        source: K,
        value: |r| r.s.heading.to_degrees(),
    },
    Channel {
        key: "speed_mps",
        unit: "m/s",
        evidence: Evidence::Physics,
        description: "Speed",
        source: K,
        value: |r| r.s.speed,
    },
    Channel {
        key: "speed_kmh",
        unit: "km/h",
        evidence: Evidence::Physics,
        description: "Speed",
        source: K,
        value: |r| r.s.speed * 3.6,
    },
    Channel {
        key: "edge_deg",
        unit: "deg",
        evidence: Evidence::Assumption,
        description: "Edge angle (scheduled ramp to the peak slider value)",
        source: "Edge schedule: assumption",
        value: |r| r.s.edge.to_degrees(),
    },
    Channel {
        key: "edge_needed_deg",
        unit: "deg",
        evidence: Evidence::Physics,
        description: "Edge a stacked skier needs here to carve cleanly at this speed",
        source: "Ideal carving equation [K 35], [JF 31]",
        value: |r| r.s.edge_needed.to_degrees(),
    },
    Channel {
        key: "radius_m",
        unit: "m",
        evidence: Evidence::Physics,
        description:
            "Carved radius: the sidecut arc R_sc cos(edge), opened up where balance can't hold it",
        source: "R = R_sc cos Ψ [K 34]; opening by balance limit: model assumption",
        value: |r| {
            if r.s.curvature.abs() > 1e-9 {
                1.0 / r.s.curvature.abs()
            } else {
                f64::INFINITY
            }
        },
    },
    Channel {
        key: "lean_deg",
        unit: "deg",
        evidence: Evidence::Physics,
        description: "Lean needed for balance",
        source: "[K 26], [JF 27]",
        value: |r| r.s.lean.to_degrees(),
    },
    Channel {
        key: "angulation_deg",
        unit: "deg",
        evidence: Evidence::Physics,
        description: "Edge minus lean: the margin against sliding sideways",
        source: "[K §III.2, §IX]",
        value: |r| r.s.angulation.to_degrees(),
    },
    Channel {
        key: "g_load",
        unit: "BW",
        evidence: Evidence::Physics,
        description: "Felt load, multiples of body weight",
        source: "[K 33]",
        value: |r| r.s.g_load,
    },
    Channel {
        key: "snow_force_n",
        unit: "N",
        evidence: Evidence::Physics,
        description: "Total snow reaction on both skis",
        source: "[K 27]",
        value: |r| r.s.snow_force,
    },
    Channel {
        key: "friction_n",
        unit: "N",
        evidence: Evidence::Physics,
        description: "Ski-snow friction (mu = slider/default)",
        source: "[K 13-14]; mu = 0.04 [K §VI]",
        value: |r| r.s.friction_force,
    },
    Channel {
        key: "drag_n",
        unit: "N",
        evidence: Evidence::Assumption,
        description: "Air drag (drag area assumed)",
        source: "F = 1/2 rho CdA v^2 [K 5]",
        value: |r| r.s.drag_force,
    },
    Channel {
        key: "accel_along",
        unit: "m/s^2",
        evidence: Evidence::Physics,
        description: "Rate of speed change",
        source: "[K 21]",
        value: |r| r.s.accel_along,
    },
    Channel {
        key: "skid_brake",
        unit: "m/s^2",
        evidence: Evidence::Assumption,
        description:
            "Speed scrubbed by skidding the top of the turn (when carving alone can't hold speed)",
        source: "Placement in initiation: assumption",
        value: |r| r.s.skid_brake,
    },
    Channel {
        key: "edge_limited",
        unit: "0/1",
        evidence: Evidence::Physics,
        description:
            "1 where the edge is too low for the speed and the arc opens up (a real ski would skid)",
        source: "[K 26, 34]",
        value: |r| r.s.edge_limited as u8 as f64,
    },
];

/// Write the run as CSV, one row per `every`-th sample.
pub fn write_csv(run: &Run, out: &mut impl Write, every: usize) -> io::Result<()> {
    let header: Vec<&str> = CHANNELS.iter().map(|c| c.key).collect();
    writeln!(out, "{}", header.join(","))?;
    let every = every.max(1);
    let last = run.samples.len().saturating_sub(1);
    for (i, r) in run.samples.iter().enumerate() {
        if i % every != 0 && i != last {
            continue;
        }
        let row: Vec<String> = CHANNELS.iter().map(|c| fmt((c.value)(r))).collect();
        writeln!(out, "{}", row.join(","))?;
    }
    Ok(())
}

fn fmt(v: f64) -> String {
    if v.is_finite() {
        format!("{v:.5}")
    } else {
        String::new()
    }
}
