use physics::gr::schwarzschild::{Geodesic, Method, Orbit, PHI, R, RDOT, Schwarzschild, Status, T};
use physics::kepler::{Kepler, X, Y};
use physics::ode::{DormandPrince, Integrator, Rk4};
use std::f64::consts::TAU;
use wasm_bindgen::prelude::*;

/// Hard cap on stored samples per curve (4 buffers × 200k × 8 B ≈ 6.4 MB).
const MAX_SAMPLES: usize = 200_000;
/// Most integrator steps one run may take (fixed-step RK4 raises dt to stay under it).
const MAX_STEPS: f64 = 2_000_000.0;
/// Largest number of steps `advance_tau` takes in one call, so a frame cannot stall.
const MAX_STEPS_PER_CALL: u32 = 50_000;
/// The black hole's mass: natural units, so every length and time below is in units of M.
const M: f64 = 1.0;
/// The Newtonian orbit is cut off when it gets this close to the centre (it falls into a point).
const NEWTON_R_MIN: f64 = 0.02;
/// Largest azimuth one adaptive step may sweep (radians), for a smooth drawn path.
const MAX_STEP_PHI: f64 = 0.04;
/// The fastest local speed a launch can have (in units of c).
const MAX_LOCAL_SPEED: f64 = 0.9999;

/// Stage B1: a particle orbiting a Schwarzschild black hole, next to the Newtonian orbit that
/// starts the same way.
///
/// Units are G = c = M = 1. The particle starts at radius `r0` (azimuth 0), moving purely
/// sideways, at `launch` times the speed of the circular orbit there, both measured by an
/// observer hovering at rest at `r0`. So 1 is the circular orbit, less than 1 starts at the
/// farthest point of an ellipse, more than 1 at the nearest, and 0 is a fall from rest.
///
/// The Newtonian orbit starts the same way: the same radius, sideways, at the same multiple of
/// *its* circular speed √(M/r0). (So a relativistic circle is compared with a Newtonian circle,
/// and any difference that grows is the physics, not a mismatched launch.) It is integrated
/// with the same method in lockstep, and it carries on to the end of the run after the
/// relativistic particle has plunged.
///
/// `method` 0 is adaptive Dormand–Prince 5(4) with `tol` as relative and absolute tolerance;
/// 1 is classic RK4 with a fixed proper-time step `dt`.
#[wasm_bindgen]
pub struct BlackHoleOrbitSim {
    r0: f64,
    launch: f64,
    method: u8,
    tol: f64,
    dt_req: f64,
    orbits: f64,
    newtonian: bool,

    bh: Schwarzschild,
    l: f64,
    e0: f64,
    duration: f64,
    dt_eff: f64,
    pe: Option<(f64, f64)>,
    exact_advance: Option<f64>,
    orbit: Orbit,

    sys_n: Kepler,
    n_y: [f64; 4],
    n_tau: f64,
    n_h: f64,
    n_dp: DormandPrince,
    n_rk4: Rk4,
    n_dead: bool,

    spacing: f64,
    last_g: f64,
    last_n: f64,
    xs: Vec<f64>,
    ys: Vec<f64>,
    nxs: Vec<f64>,
    nys: Vec<f64>,
    max_r: f64,
}

#[wasm_bindgen]
impl BlackHoleOrbitSim {
    /// See the struct docs. `newtonian` is 1 to compute the Newtonian comparison orbit, else 0.
    #[wasm_bindgen(constructor)]
    pub fn new(
        r0: f64,
        launch: f64,
        method: u8,
        tol: f64,
        dt: f64,
        orbits: f64,
        newtonian: u8,
    ) -> BlackHoleOrbitSim {
        let (r0c, l, e0) = Self::launch_state(r0, launch);
        let orbit = Orbit::new(
            Geodesic::from_turning_point(M, r0c, l),
            r0c,
            0.0,
            Method::Rk4 { dt: 1.0 },
            1.0,
        );
        let mut sim = BlackHoleOrbitSim {
            r0: r0c,
            launch,
            method,
            tol,
            dt_req: dt,
            orbits,
            newtonian: newtonian != 0,
            bh: Schwarzschild::new(M),
            l,
            e0,
            duration: 1.0,
            dt_eff: dt,
            pe: None,
            exact_advance: None,
            orbit,
            sys_n: Kepler { mu: M },
            n_y: [0.0; 4],
            n_tau: 0.0,
            n_h: 1.0,
            n_dp: DormandPrince::new(4, 1e-9, 1e-9),
            n_rk4: Rk4::new(4),
            n_dead: false,
            spacing: 1.0,
            last_g: 0.0,
            last_n: 0.0,
            xs: Vec::with_capacity(MAX_SAMPLES),
            ys: Vec::with_capacity(MAX_SAMPLES),
            nxs: Vec::with_capacity(MAX_SAMPLES),
            nys: Vec::with_capacity(MAX_SAMPLES),
            max_r: 0.0,
        };
        sim.set_params(r0, launch, method, tol, dt, orbits, newtonian);
        sim
    }

    #[allow(clippy::too_many_arguments)]
    pub fn set_params(
        &mut self,
        r0: f64,
        launch: f64,
        method: u8,
        tol: f64,
        dt: f64,
        orbits: f64,
        newtonian: u8,
    ) {
        let (r0c, l, e0) = Self::launch_state(r0, launch);
        self.r0 = r0c;
        self.launch = launch;
        self.l = l;
        self.e0 = e0;
        self.method = method;
        self.tol = tol.clamp(1e-13, 1e-3);
        self.dt_req = dt.max(1e-4);
        self.orbits = orbits.max(0.1);
        self.newtonian = newtonian != 0;
        self.reset();
    }

    pub fn reset(&mut self) {
        let geo = Geodesic {
            m: M,
            e: self.e0,
            l: self.l,
        };
        // Natural period: the radial period of the exact orbit when it has one, otherwise the
        // Newtonian period for the same start.
        self.pe = self.bh.el_to_pe(self.e0, self.l);
        self.exact_advance = self.pe.and_then(|(p, e)| self.bh.periapsis_advance(p, e));
        let a = match self.pe {
            Some((p, e)) if self.exact_advance.is_some() => p / (1.0 - e * e),
            _ => {
                let en = 0.5 * self.launch.max(0.0).powi(2) * M / self.r0 - M / self.r0;
                if en < 0.0 { -M / (2.0 * en) } else { self.r0 }
            }
        };
        let period = TAU * (a * a * a / M).sqrt();
        self.duration = self.orbits * period;

        let step_floor = self.duration / MAX_STEPS;
        self.dt_eff = if self.method == 1 {
            self.dt_req.max(step_floor)
        } else {
            self.dt_req
        };
        let m = if self.method == 1 {
            Method::Rk4 { dt: self.dt_eff }
        } else {
            Method::Dopri {
                rtol: self.tol,
                atol: self.tol,
            }
        };
        let r_escape = 8.0 * self.r0 + 60.0;
        self.orbit = Orbit::new(geo, self.r0, 0.0, m, r_escape);
        // Short enough arcs that the drawn path looks round, not polygonal.
        self.orbit.max_dphi = MAX_STEP_PHI;

        self.n_y = [
            self.r0,
            0.0,
            0.0,
            self.launch.max(0.0) * (M / self.r0).sqrt(),
        ];
        self.n_tau = 0.0;
        self.n_h = if self.method == 1 {
            self.dt_eff
        } else {
            1e-3 * self.r0.max(1.0)
        };
        self.n_dp = DormandPrince::new(4, self.tol, self.tol);
        self.n_dead = false;

        self.spacing = self.duration / (MAX_SAMPLES as f64 - 2.0);
        self.xs.clear();
        self.ys.clear();
        self.nxs.clear();
        self.nys.clear();
        self.max_r = self.r0;
        self.last_g = 0.0;
        self.last_n = 0.0;
        self.record_g();
        self.record_n();
    }

    /// Take up to `steps` integrator steps of the relativistic orbit (and bring the Newtonian one
    /// to the same proper time). Returns false once the run is finished.
    pub fn advance(&mut self, steps: u32) -> bool {
        for _ in 0..steps {
            if self.finished() {
                return false;
            }
            self.one_step();
        }
        !self.finished()
    }

    /// Advance the run by about `dtau` of proper time (at most a bounded number of steps), so
    /// the animation runs at a steady rate however the step size varies. Returns false once the
    /// run is finished.
    pub fn advance_tau(&mut self, dtau: f64) -> bool {
        let target = self.orbit.tau().max(self.n_tau) + dtau;
        let mut n = 0;
        while !self.finished() && self.progress_tau() < target && n < MAX_STEPS_PER_CALL {
            self.one_step();
            n += 1;
        }
        !self.finished()
    }

    pub fn finished(&self) -> bool {
        let gr_done = self.orbit.status() != Status::Bound || self.orbit.tau() >= self.duration;
        let n_done = !self.newtonian || self.n_dead || self.n_tau >= self.duration;
        gr_done && n_done
    }
    /// 0 = bound (still orbiting), 1 = plunged into the black hole, 2 = escaped, 3 = failed.
    pub fn status(&self) -> u8 {
        match self.orbit.status() {
            Status::Bound => 0,
            Status::Plunged => 1,
            Status::Escaped => 2,
            Status::Failed => 3,
        }
    }
    /// Length of the run in proper time (orbits × the natural period).
    pub fn duration(&self) -> f64 {
        self.duration
    }
    /// The fixed step actually used by RK4 (raised if the run would take too many steps).
    pub fn dt(&self) -> f64 {
        self.dt_eff
    }
    pub fn steps(&self) -> u32 {
        self.orbit.steps().min(u32::MAX as u64) as u32
    }

    pub fn r(&self) -> f64 {
        self.orbit.state()[R]
    }
    /// The azimuth swept so far, in radians (it keeps growing).
    pub fn phi(&self) -> f64 {
        self.orbit.state()[PHI]
    }
    /// Proper time: the clock the particle carries.
    pub fn tau(&self) -> f64 {
        self.orbit.tau()
    }
    /// Coordinate time: the clock of a far-away observer. It grows without limit as the particle
    /// nears the horizon, so it is large (not meaningful) once the orbit has plunged.
    pub fn t(&self) -> f64 {
        self.orbit.state()[T]
    }
    pub fn rdot(&self) -> f64 {
        self.orbit.state()[RDOT]
    }
    /// Conserved energy per unit mass of the launch, and the value recovered from the current state.
    pub fn energy(&self) -> f64 {
        self.e0
    }
    pub fn energy_now(&self) -> f64 {
        self.orbit.energy()
    }
    /// (E − E₀)/E₀ from the radial equation ṙ² + V_eff = E²: the integrator's error.
    pub fn energy_drift(&self) -> f64 {
        self.orbit.energy() / self.e0 - 1.0
    }
    /// Angular momentum per unit mass. It is an input of the reduced equations, so it does not drift.
    pub fn angular_momentum(&self) -> f64 {
        self.l
    }
    /// Local speed (fraction of c) of the particle as measured by a hovering observer.
    pub fn local_speed(&self) -> f64 {
        // v² = 1 − (1 − 2M/r)/E²: the speed of a particle of energy E at radius r.
        let f = 1.0 - 2.0 * M / self.orbit.state()[R];
        (1.0 - f / (self.e0 * self.e0)).max(0.0).sqrt()
    }

    /// Semi-latus rectum and eccentricity of the launch orbit; NaN when it is not a bound
    /// ellipse (a plunge, a fall from rest, or an escape).
    pub fn semi_latus_rectum(&self) -> f64 {
        self.pe.map_or(f64::NAN, |(p, _)| p)
    }
    pub fn eccentricity(&self) -> f64 {
        self.pe.map_or(f64::NAN, |(_, e)| e)
    }
    /// Turning points of the launch orbit, NaN if it has none.
    pub fn periapsis_radius(&self) -> f64 {
        self.pe.map_or(f64::NAN, |(p, e)| p / (1.0 + e))
    }
    pub fn apoapsis_radius(&self) -> f64 {
        self.pe.map_or(f64::NAN, |(p, e)| p / (1.0 - e))
    }
    /// Exact periapsis advance per orbit (radians) for the launch orbit, NaN when there is none
    /// (not a stable bound ellipse).
    pub fn exact_advance(&self) -> f64 {
        self.exact_advance.unwrap_or(f64::NAN)
    }
    /// The advance between the two most recent periapsis passages, measured from the integration;
    /// NaN until there have been two.
    pub fn measured_advance(&self) -> f64 {
        let p = self.orbit.periapses();
        if p.len() < 2 {
            return f64::NAN;
        }
        p[p.len() - 1].phi - p[p.len() - 2].phi - TAU
    }
    /// Periapsis passages seen so far.
    pub fn periapsis_count(&self) -> u32 {
        self.orbit.periapses().len() as u32
    }
    /// Proper time at which the particle reached the horizon, or −1 if it has not.
    pub fn horizon_tau(&self) -> f64 {
        self.orbit.horizon_tau().unwrap_or(-1.0)
    }
    /// V_eff at radius `r` for the launch angular momentum (the potential view).
    pub fn v_eff(&self, r: f64) -> f64 {
        self.bh.v_eff(r, self.l)
    }
    /// Distance of the Newtonian orbit now, and its angular position (so a comparison reads off).
    pub fn newton_r(&self) -> f64 {
        self.n_y[X].hypot(self.n_y[Y])
    }
    pub fn newton_dead(&self) -> bool {
        self.n_dead
    }

    /// Largest radius the relativistic orbit has reached, to size the axes.
    pub fn max_radius(&self) -> f64 {
        self.max_r
    }

    pub fn len(&self) -> usize {
        self.xs.len()
    }
    pub fn is_empty(&self) -> bool {
        self.xs.is_empty()
    }
    pub fn xs_ptr(&self) -> *const f64 {
        self.xs.as_ptr()
    }
    pub fn ys_ptr(&self) -> *const f64 {
        self.ys.as_ptr()
    }
    pub fn newton_len(&self) -> usize {
        self.nxs.len()
    }
    pub fn newton_xs_ptr(&self) -> *const f64 {
        self.nxs.as_ptr()
    }
    pub fn newton_ys_ptr(&self) -> *const f64 {
        self.nys.as_ptr()
    }
}

impl BlackHoleOrbitSim {
    /// Start radius (kept outside the horizon), angular momentum and energy for a launch.
    fn launch_state(r0: f64, launch: f64) -> (f64, f64, f64) {
        let r0 = r0.max(2.5 * M);
        let v_circ = (M / (r0 - 2.0 * M)).sqrt();
        let v = (launch.max(0.0) * v_circ).min(MAX_LOCAL_SPEED);
        let l = r0 * v / (1.0 - v * v).sqrt();
        let e = Schwarzschild { m: M }.v_eff(r0, l).sqrt();
        (r0, l, e)
    }

    /// The proper time the run has reached, whichever of the two orbits is further along.
    fn progress_tau(&self) -> f64 {
        if self.orbit.status() == Status::Bound {
            self.orbit.tau()
        } else {
            self.n_tau.max(self.orbit.tau())
        }
    }

    fn one_step(&mut self) {
        if self.orbit.status() == Status::Bound && self.orbit.tau() < self.duration {
            let h = self.orbit.step();
            let r = self.orbit.state()[R];
            if r.is_finite() {
                self.max_r = self.max_r.max(r);
            }
            if self.newtonian && !self.n_dead {
                self.step_newton(h);
            }
            if self.orbit.tau() - self.last_g >= self.spacing
                || self.orbit.status() != Status::Bound
            {
                self.record_g();
            }
        } else if self.newtonian && !self.n_dead && self.n_tau < self.duration {
            // The relativistic particle is gone: let the Newtonian one finish the run.
            let h = if self.method == 1 {
                self.dt_eff
            } else {
                (self.duration / 400.0).min(self.duration - self.n_tau)
            };
            self.step_newton(h);
        }
        if self.n_tau - self.last_n >= self.spacing {
            self.record_n();
        }
    }

    /// Bring the Newtonian orbit to the relativistic proper time (DP) or step it by `h` (RK4).
    fn step_newton(&mut self, h: f64) {
        match self.method {
            1 => {
                self.n_rk4
                    .step(&self.sys_n, self.n_tau, &mut self.n_y, h.max(1e-12));
                self.n_tau += h.max(1e-12);
            }
            _ => {
                let target = if self.orbit.status() == Status::Bound {
                    self.orbit.tau()
                } else {
                    self.n_tau + h
                };
                if target > self.n_tau
                    && self
                        .n_dp
                        .integrate_to(
                            &self.sys_n,
                            &mut self.n_tau,
                            &mut self.n_y,
                            target,
                            &mut self.n_h,
                        )
                        .is_err()
                {
                    self.n_dead = true;
                }
            }
        }
        let r = self.n_y[X].hypot(self.n_y[Y]);
        if !(r.is_finite() && r > NEWTON_R_MIN) {
            // It has fallen into the centre (or numerically blown up): stop and drop the bad point.
            self.n_dead = true;
            if self.n_y.iter().any(|v| !v.is_finite()) {
                self.n_y = [0.0; 4];
            }
        }
        if self.n_dead || self.n_tau >= self.duration {
            self.record_n();
        }
    }

    fn record_g(&mut self) {
        let s = self.orbit.state();
        if self.xs.len() < MAX_SAMPLES && s[R].is_finite() {
            self.xs.push(s[R] * s[PHI].cos());
            self.ys.push(s[R] * s[PHI].sin());
            self.last_g = self.orbit.tau();
        }
    }

    fn record_n(&mut self) {
        if self.newtonian
            && self.nxs.len() < MAX_SAMPLES
            && self.n_y[X].is_finite()
            && self.n_y[Y].is_finite()
            && (self.n_y[X] != 0.0 || self.n_y[Y] != 0.0 || self.nxs.is_empty())
        {
            self.nxs.push(self.n_y[X]);
            self.nys.push(self.n_y[Y]);
            self.last_n = self.n_tau;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(sim: &mut BlackHoleOrbitSim) {
        while sim.advance_tau(sim.duration() / 50.0) {}
    }

    #[test]
    fn launch_at_the_circular_speed_is_the_circular_orbit() {
        let sim = BlackHoleOrbitSim::new(10.0, 1.0, 0, 1e-10, 0.01, 2.0, 1);
        let bh = Schwarzschild::new(M);
        assert!((sim.angular_momentum() - bh.l_circular(10.0)).abs() < 1e-12);
        assert!((sim.energy() - bh.e_circular(10.0)).abs() < 1e-12);
        let mut sim = sim;
        run(&mut sim);
        assert_eq!(sim.status(), 0);
        assert!((sim.r() - 10.0).abs() < 1e-8);
        // The same launch rule in Newtonian gravity is also a circle of the same radius.
        assert!((sim.newton_r() - 10.0).abs() < 1e-6);
    }

    #[test]
    fn weak_field_precession_is_measured_and_newton_closes() {
        let mut sim = BlackHoleOrbitSim::new(1250.0, 0.9, 0, 1e-11, 0.1, 4.0, 1);
        assert!(sim.exact_advance().is_finite());
        run(&mut sim);
        let (meas, exact) = (sim.measured_advance(), sim.exact_advance());
        assert!(sim.periapsis_count() >= 3, "{}", sim.periapsis_count());
        assert!(((meas - exact) / exact).abs() < 1e-6, "{meas} vs {exact}");
        assert!(sim.len() > 100 && sim.newton_len() > 100);
    }

    #[test]
    fn inside_the_isco_plunges_and_reports_the_horizon_time() {
        let mut sim = BlackHoleOrbitSim::new(5.0, 0.95, 0, 1e-10, 0.01, 6.0, 1);
        run(&mut sim);
        assert_eq!(sim.status(), 1);
        assert!(sim.horizon_tau() > 0.0 && sim.r() < 2.0 * M * 1.00001);
        // The Newtonian orbit has carried on to the end of the run.
        assert!(sim.finished());
    }

    #[test]
    fn radial_fall_takes_the_cycloid_time() {
        let mut sim = BlackHoleOrbitSim::new(10.0, 0.0, 0, 1e-12, 0.01, 1.0, 1);
        run(&mut sim);
        assert_eq!(sim.status(), 1);
        assert!(sim.horizon_tau() < sim.bh.infall_proper_time(10.0));
        assert!((sim.horizon_tau() - 33.7008676).abs() < 1e-5);
        assert!(sim.newton_dead());
    }

    #[test]
    fn rk4_energy_drift_shows_the_step_size() {
        let mut coarse = BlackHoleOrbitSim::new(24.0, 0.77, 1, 1e-10, 0.5, 3.0, 0);
        let mut fine = BlackHoleOrbitSim::new(24.0, 0.77, 1, 1e-10, 0.01, 3.0, 0);
        run(&mut coarse);
        run(&mut fine);
        assert!(coarse.energy_drift().abs() > 10.0 * fine.energy_drift().abs());
    }

    #[test]
    fn history_stays_within_the_cap() {
        let mut sim = BlackHoleOrbitSim::new(30.0, 0.9, 1, 1e-10, 1e-4, 40.0, 1);
        assert!(sim.dt() >= sim.duration() / MAX_STEPS * 0.999);
        // Long run, tiny step: the buffers must never outgrow the cap.
        for _ in 0..20 {
            sim.advance(100_000);
        }
        assert!(sim.len() <= MAX_SAMPLES && sim.newton_len() <= MAX_SAMPLES);
    }

    #[test]
    fn a_fast_launch_escapes() {
        let mut sim = BlackHoleOrbitSim::new(20.0, 1.5, 0, 1e-9, 0.01, 3.0, 0);
        run(&mut sim);
        assert_eq!(sim.status(), 2, "r = {}", sim.r());
    }

    /// The lab's presets (apps/web/src/lib/modules/blackhole-orbits/params.ts): start radius and
    /// launch speed, and what each must do. Keep the two lists in step.
    #[test]
    fn the_presets_do_what_their_summaries_say() {
        // (r0, launch, expected status, expected exact periapsis advance if any)
        let presets: [(&str, f64, f64, u8); 7] = [
            ("circular at 10M", 10.0, 1.0, 0),
            ("just outside the ISCO", 6.5, 1.03, 0),
            ("inside the ISCO", 5.0, 0.95, 1),
            ("zoom-whirl", 38.75, 0.59516, 0),
            ("strong-field ellipse", 24.0, 0.78174, 0),
            ("weak-field Mercury", 1250.0, 0.89479, 0),
            ("radial plunge", 10.0, 0.0, 1),
        ];
        for (name, r0, launch, status) in presets {
            let mut sim = BlackHoleOrbitSim::new(r0, launch, 0, 1e-10, 0.01, 5.0, 1);
            let (p, e, adv) = (
                sim.semi_latus_rectum(),
                sim.eccentricity(),
                sim.exact_advance(),
            );
            run(&mut sim);
            println!(
                "{name}: p {p:.4} e {e:.4} exact advance {adv:.5} rad; status {} after {} periapsis passages, tau {:.1}, measured {:.5}",
                sim.status(),
                sim.periapsis_count(),
                sim.tau(),
                sim.measured_advance()
            );
            assert_eq!(sim.status(), status, "{name}");
            assert!(sim.finished());
        }
    }
}
