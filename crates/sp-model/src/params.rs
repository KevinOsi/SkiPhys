//! Model inputs, with defaults and where each default comes from.

/// Degrees → radians.
pub fn deg(d: f64) -> f64 {
    d.to_radians()
}

/// Everything the turn model needs. Angles are in radians and lengths in metres.
#[derive(Clone, Debug)]
pub struct Params {
    // --- The four user sliders -------------------------------------------------------------
    /// Target average speed over a turn (m/s).
    pub speed: f64,
    /// Slope angle α.
    pub slope: f64,
    /// Ski sidecut radius R_sc (m). Typical: slalom 13–14.5, carving 15–19.5, GS 30
    /// ([JF §2]).
    pub sidecut_radius: f64,
    /// Peak edge angle reached in each turn.
    pub peak_edge: f64,

    // --- Skier -------------------------------------------------------------------------------
    /// Skier mass with equipment (kg). Default 75: about the expert group mean (75.7 kg) in
    /// Nakazato et al. 2011.
    pub mass: f64,
    /// Height of the centre of mass above the snow, along the lean line (m). **Assumption**
    /// until the posture model computes it.
    pub com_height: f64,

    // --- Snow and air ------------------------------------------------------------------------
    /// Ski–snow friction coefficient. 0.04 is the typical value used in [K §VI].
    pub mu: f64,
    /// Drag area C_d·A (m²). [K] uses 0.5 × 0.4 = 0.2 for a downhill tuck. **Assumption**: 0.4
    /// for a taller free-skiing posture (no direct source yet).
    pub drag_area: f64,
    /// Air density (kg/m³), [K §II].
    pub air_density: f64,

    // --- Technique timing --------------------------------------------------------------------
    /// Time to roll the edges from flat to peak (and back) (s). **Assumption** guided by the
    /// measured initiation share of the turn (about 21% of a 1.6–1.8 s GS turn,
    /// Falda-Buscaiot et al. 2017).
    pub edge_ramp_time: f64,
    /// Integration step (s). RK4 at 5 ms; halving it changes the solved turn by well under 0.1%
    /// (checked in tests).
    pub step: f64,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            speed: 10.0,
            slope: deg(12.0),
            sidecut_radius: 15.0,
            peak_edge: deg(60.0),
            mass: 75.0,
            com_height: 0.9,
            mu: 0.04,
            drag_area: 0.4,
            air_density: 1.2,
            edge_ramp_time: 0.35,
            step: 0.005,
        }
    }
}

impl Params {
    /// `1 / L_g = ½ ρ C_d A / m`.
    pub fn inv_aero_length(&self) -> f64 {
        0.5 * self.air_density * self.drag_area / self.mass
    }

    /// The model's resistance terms.
    pub fn resistance(&self) -> crate::physics::Resistance {
        crate::physics::Resistance {
            mu: self.mu,
            inv_aero_length: self.inv_aero_length(),
        }
    }

    /// Reject inputs the model can't run.
    pub fn validate(&self) -> Result<(), String> {
        let checks = [
            (self.speed > 0.0, "speed must be positive"),
            (
                self.slope >= 0.0 && self.slope < deg(60.0),
                "slope must be between 0° and 60°",
            ),
            (self.sidecut_radius > 1.0, "sidecut radius must be over 1 m"),
            (
                self.peak_edge > 0.0 && self.peak_edge <= crate::physics::MAX_EDGE,
                "peak edge must be between 0° and 85°",
            ),
            (self.mass > 0.0, "mass must be positive"),
            (self.mu >= 0.0, "friction must not be negative"),
            (self.drag_area >= 0.0, "drag area must not be negative"),
            (self.edge_ramp_time > 0.0, "edge ramp time must be positive"),
            (
                self.step > 0.0 && self.step <= 0.02,
                "integration step must be in (0, 0.02] s",
            ),
        ];
        match checks.iter().find(|(ok, _)| !ok) {
            Some((_, msg)) => Err((*msg).to_string()),
            None => Ok(()),
        }
    }
}
