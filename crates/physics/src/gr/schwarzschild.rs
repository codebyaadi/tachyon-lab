//! Timelike geodesics in the equatorial plane of a Schwarzschild black hole (stage B1).
//!
//! A free particle follows a geodesic. In the equatorial plane two quantities are conserved per
//! unit mass: the energy E (from the time symmetry) and the angular momentum L (from the
//! rotation symmetry). With the proper time τ of the particle as the clock,
//!
//! ```text
//! dt/dτ = E / (1 − 2M/r)          dφ/dτ = L / r²
//! (dr/dτ)² = E² − V_eff(r),       V_eff = (1 − 2M/r)(1 + L²/r²)
//! d²r/dτ² = −M/r² + L²/r³ − 3ML²/r⁴
//! ```
//!
//! The integrator uses the second-order form for r, so a turning point (dr/dτ = 0) needs no
//! sign handling. E and L are inputs to that reduced system: L is conserved exactly by
//! construction, while E is recovered from E² = ṙ² + V_eff, which tests the integration.
//!
//! **The coordinate time t diverges at the horizon r = 2M.** An infalling particle crosses it in a
//! finite proper time, but a distant observer never sees it happen. [`Orbit`] therefore stops at
//! r = 2M(1 + 1e-6) and reports the proper time there; the coordinate time at that point is only
//! large (it grows like −2M ln(r/2M − 1)), not meaningful as a horizon-crossing time.

use crate::ode::{DopriError, DormandPrince, Integrator, Rk4, System};
use crate::pendulum::ellipk;
use std::f64::consts::{PI, TAU};

/// The black hole itself: its mass and the closed-form facts that follow from it.
#[derive(Clone, Copy, Debug)]
pub struct Schwarzschild {
    pub m: f64,
}

impl Schwarzschild {
    pub fn new(m: f64) -> Self {
        Self { m }
    }

    /// Event horizon, 2M.
    pub fn horizon(&self) -> f64 {
        2.0 * self.m
    }
    /// Photon sphere, 3M: light can orbit here, and no massive particle can below it.
    pub fn photon_sphere(&self) -> f64 {
        3.0 * self.m
    }
    /// Marginally bound orbit, 4M: a circular orbit with E = 1 exactly.
    pub fn marginally_bound(&self) -> f64 {
        4.0 * self.m
    }
    /// Innermost stable circular orbit, 6M.
    pub fn isco(&self) -> f64 {
        6.0 * self.m
    }

    /// Effective potential (1 − 2M/r)(1 + L²/r²), so that ṙ² = E² − V_eff.
    pub fn v_eff(&self, r: f64, l: f64) -> f64 {
        (1.0 - 2.0 * self.m / r) * (1.0 + l * l / (r * r))
    }

    /// Angular momentum of the circular orbit at radius r (needs r > 3M): √(M r² / (r − 3M)).
    pub fn l_circular(&self, r: f64) -> f64 {
        (self.m * r * r / (r - 3.0 * self.m)).sqrt()
    }
    /// Energy of the circular orbit at radius r (needs r > 3M): (1 − 2M/r) / √(1 − 3M/r).
    pub fn e_circular(&self, r: f64) -> f64 {
        (1.0 - 2.0 * self.m / r) / (1.0 - 3.0 * self.m / r).sqrt()
    }

    /// Circular-orbit period in coordinate time t, as seen from far away: 2π√(r³/M). It is exactly
    /// Kepler's third law, in Schwarzschild coordinates.
    pub fn period_coordinate(&self, r: f64) -> f64 {
        TAU * (r * r * r / self.m).sqrt()
    }
    /// Circular-orbit period in the orbiting particle's own proper time: 2π√(r³/M)·√(1 − 3M/r).
    pub fn period_proper(&self, r: f64) -> f64 {
        self.period_coordinate(r) * (1.0 - 3.0 * self.m / r).sqrt()
    }

    /// Proper time to fall from rest at r₀ all the way to r = 0: π√(r₀³ / 8M). (It is the same
    /// number as the Newtonian free-fall time.)
    pub fn infall_proper_time(&self, r0: f64) -> f64 {
        PI * (r0 * r0 * r0 / (8.0 * self.m)).sqrt()
    }

    /// Energy and angular momentum of the orbit with semi-latus rectum `p` and eccentricity `e`,
    /// whose turning points are r = p/(1 ± e). Needs p > 3M + Me² (otherwise there is no such orbit).
    pub fn pe_to_el(&self, p: f64, e: f64) -> (f64, f64) {
        let m = self.m;
        let den = p - 3.0 * m - m * e * e;
        let l2 = m * p * p / den;
        let e2 = ((p - 2.0 * m).powi(2) - 4.0 * m * m * e * e) / (p * den);
        (e2.sqrt(), l2.sqrt())
    }

    /// The three roots r₁ ≤ r₂ ≤ r₃ ... as inverse radii u = 1/r of ṙ² = 0 for given E and L, in
    /// increasing order: (u₁, u₂, u₃). For a bound orbit u₁ is the apoapsis, u₂ the periapsis,
    /// and u₃ ≈ 1/(2M) the unstable inner root. `None` if L = 0 or there are not three real roots.
    pub fn turning_inverse_radii(&self, e: f64, l: f64) -> Option<[f64; 3]> {
        if l == 0.0 {
            return None;
        }
        let m = self.m;
        // 2M u³ − u² + (2M/L²) u + (E² − 1)/L² = 0, divided by 2M and shifted to z³ + P z + Q = 0.
        let (bb, cc, dd) = (
            -1.0 / (2.0 * m),
            1.0 / (l * l),
            (e * e - 1.0) / (2.0 * m * l * l),
        );
        let pp = cc - bb * bb / 3.0;
        let qq = 2.0 * bb * bb * bb / 27.0 - bb * cc / 3.0 + dd;
        if pp >= 0.0 {
            return None;
        }
        let arg = 3.0 * qq / (2.0 * pp) * (-3.0 / pp).sqrt();
        if arg.abs() > 1.0 {
            return None;
        }
        let amp = 2.0 * (-pp / 3.0).sqrt();
        let phi = arg.acos() / 3.0;
        let f =
            |u: f64| 2.0 * m * u * u * u - u * u + 2.0 * m / (l * l) * u + (e * e - 1.0) / (l * l);
        let df = |u: f64| 6.0 * m * u * u - 2.0 * u + 2.0 * m / (l * l);
        let mut roots = [0.0; 3];
        for (k, root) in roots.iter_mut().enumerate() {
            let mut u = amp * (phi - TAU * k as f64 / 3.0).cos() - bb / 3.0;
            for _ in 0..4 {
                let d = df(u);
                if d != 0.0 {
                    u -= f(u) / d;
                }
            }
            *root = u;
        }
        roots.sort_by(|a, b| a.total_cmp(b));
        Some(roots)
    }

    /// Semi-latus rectum and eccentricity of a bound orbit, from its E and L. `None` if the orbit
    /// is not bound with two turning points outside the unstable root.
    pub fn el_to_pe(&self, e: f64, l: f64) -> Option<(f64, f64)> {
        let [u1, u2, u3] = self.turning_inverse_radii(e, l)?;
        if !(u1 > 0.0 && u2 > u1 && u3 >= u2) {
            return None;
        }
        Some((2.0 / (u1 + u2), (u2 - u1) / (u1 + u2)))
    }

    /// Exact periapsis advance per radial period, in radians, for the orbit with semi-latus
    /// rectum `p` and eccentricity `e` (turning points u = (1 ∓ e)/p). Newtonian orbits close, so
    /// they advance by 0; in general relativity the ellipse turns. `None` if the orbit is not
    /// stable and bound (it needs p > 2M(3 + e)).
    ///
    /// With u₁ = (1−e)/p, u₂ = (1+e)/p, u₃ = 1/(2M) − u₁ − u₂ and k² = (u₂−u₁)/(u₃−u₁):
    /// Δφ = 4K(k²)/√(2M(u₃−u₁)) − 2π.
    pub fn periapsis_advance(&self, p: f64, e: f64) -> Option<f64> {
        let (u1, u2) = ((1.0 - e) / p, (1.0 + e) / p);
        let u3 = 1.0 / (2.0 * self.m) - u1 - u2;
        if !(u3 > u2 && u1 > 0.0) {
            return None;
        }
        let k2 = (u2 - u1) / (u3 - u1);
        Some(4.0 * ellipk(k2) / (2.0 * self.m * (u3 - u1)).sqrt() - TAU)
    }

    /// The leading weak-field result 6πM/p for the same quantity.
    pub fn periapsis_advance_weak(&self, p: f64) -> f64 {
        6.0 * PI * self.m / p
    }
}

/// State layout of [`Geodesic`]: `[r, φ, ṙ, t]`, with the proper time τ as the independent variable.
pub const R: usize = 0;
pub const PHI: usize = 1;
pub const RDOT: usize = 2;
pub const T: usize = 3;

/// The geodesic equations for given conserved E and L.
#[derive(Clone, Copy, Debug)]
pub struct Geodesic {
    pub m: f64,
    pub e: f64,
    pub l: f64,
}

impl Geodesic {
    /// The orbit with this angular momentum that is at radius `r` moving radially at `rdot`;
    /// E follows from E² = ṙ² + V_eff.
    pub fn from_r_rdot(m: f64, r: f64, rdot: f64, l: f64) -> Self {
        let e = (rdot * rdot + Schwarzschild { m }.v_eff(r, l)).sqrt();
        Self { m, e, l }
    }
    /// The orbit that starts at a turning point (ṙ = 0) at radius `r` with angular momentum `l`.
    /// With l = 0 this is a fall from rest.
    pub fn from_turning_point(m: f64, r: f64, l: f64) -> Self {
        Self::from_r_rdot(m, r, 0.0, l)
    }
    /// The circular orbit at radius r (needs r > 3M; stable only for r ≥ 6M).
    pub fn circular(m: f64, r: f64) -> Self {
        let bh = Schwarzschild { m };
        Self {
            m,
            e: bh.e_circular(r),
            l: bh.l_circular(r),
        }
    }
    /// E² − V_eff(r) − ṙ²: zero on a true solution (kept for diagnostics).
    pub fn energy_from_state(&self, y: &[f64]) -> f64 {
        let v = Schwarzschild { m: self.m }.v_eff(y[R], self.l);
        (y[RDOT] * y[RDOT] + v).sqrt()
    }
}

impl System for Geodesic {
    fn dim(&self) -> usize {
        4
    }
    fn deriv(&self, _tau: f64, y: &[f64], dy: &mut [f64]) {
        let (r, rdot) = (y[R], y[RDOT]);
        let (m, l2) = (self.m, self.l * self.l);
        dy[R] = rdot;
        dy[PHI] = self.l / (r * r);
        dy[RDOT] = -m / (r * r) + l2 / (r * r * r) - 3.0 * m * l2 / (r * r * r * r);
        dy[T] = self.e / (1.0 - 2.0 * m / r);
    }
}

/// How an orbit is advanced.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Method {
    /// Adaptive Dormand–Prince 5(4), with relative and absolute tolerance.
    Dopri { rtol: f64, atol: f64 },
    /// Classic RK4 with a fixed proper-time step.
    Rk4 { dt: f64 },
}

/// What has become of the particle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Status {
    /// Still orbiting (or falling) outside the horizon.
    Bound,
    /// Reached r = 2M(1 + 1e-6); the proper time is in [`Orbit::horizon_tau`].
    Plunged,
    /// Moved outward beyond the escape radius.
    Escaped,
    /// The integrator could not continue (the step size collapsed, or a value became non-finite).
    Failed,
}

/// One periapsis passage (a minimum of r), located between steps.
#[derive(Clone, Copy, Debug)]
pub struct Periapsis {
    pub tau: f64,
    pub r: f64,
    /// The azimuth φ at periapsis, unwrapped (it keeps growing with each turn).
    pub phi: f64,
}

/// A particle orbiting the black hole, stepped one integrator step at a time. It records every
/// periapsis (to measure the advance), and stops at the horizon or at the escape radius.
pub struct Orbit {
    pub geo: Geodesic,
    /// Largest azimuth (radians) one adaptive step may sweep, so a plot of the steps looks smooth.
    /// Unlimited by default; the accuracy of the adaptive method does not need it.
    pub max_dphi: f64,
    method: Method,
    dp: DormandPrince,
    rk4: Rk4,
    y: [f64; 4],
    tau: f64,
    h: f64,
    prev_y: [f64; 4],
    prev_tau: f64,
    status: Status,
    r_stop: f64,
    r_escape: f64,
    horizon_tau: Option<f64>,
    periapses: Vec<Periapsis>,
    failure: Option<DopriError>,
    steps: u64,
}

/// Fraction of 2M above the horizon at which an orbit is declared plunged.
pub const HORIZON_MARGIN: f64 = 1e-6;
/// Substeps of the fine RK4 used to pin down where an event happens inside a step.
const REFINE_SUBSTEPS: usize = 16;

impl Orbit {
    /// Start at radius `r0`, azimuth 0, with the radial velocity `rdot0` and the geodesic's L.
    /// The particle is declared escaped once it passes `r_escape` moving outward.
    pub fn new(geo: Geodesic, r0: f64, rdot0: f64, method: Method, r_escape: f64) -> Self {
        let r_stop = 2.0 * geo.m * (1.0 + HORIZON_MARGIN);
        let h0 = match method {
            Method::Dopri { .. } => 1e-3 * r0.max(1.0),
            Method::Rk4 { dt } => dt,
        };
        let (rtol, atol) = match method {
            Method::Dopri { rtol, atol } => (rtol, atol),
            Method::Rk4 { .. } => (1e-9, 1e-9),
        };
        let y = [r0, 0.0, rdot0, 0.0];
        Self {
            geo,
            max_dphi: f64::INFINITY,
            method,
            dp: DormandPrince::new(4, rtol, atol),
            rk4: Rk4::new(4),
            y,
            tau: 0.0,
            h: h0,
            prev_y: y,
            prev_tau: 0.0,
            status: if r0 <= r_stop {
                Status::Plunged
            } else {
                Status::Bound
            },
            r_stop,
            r_escape,
            horizon_tau: if r0 <= r_stop { Some(0.0) } else { None },
            periapses: Vec::new(),
            failure: None,
            steps: 0,
        }
    }

    pub fn state(&self) -> &[f64; 4] {
        &self.y
    }
    pub fn tau(&self) -> f64 {
        self.tau
    }
    pub fn status(&self) -> Status {
        self.status
    }
    /// Proper time at which the particle reached the horizon margin, if it plunged.
    pub fn horizon_tau(&self) -> Option<f64> {
        self.horizon_tau
    }
    pub fn periapses(&self) -> &[Periapsis] {
        &self.periapses
    }
    pub fn failure(&self) -> Option<DopriError> {
        self.failure
    }
    pub fn steps(&self) -> u64 {
        self.steps
    }
    pub fn method(&self) -> Method {
        self.method
    }
    /// The state and proper time just before the most recent step.
    pub fn previous(&self) -> (&[f64; 4], f64) {
        (&self.prev_y, self.prev_tau)
    }
    /// The energy per unit mass recovered from the current state, √(ṙ² + V_eff(r, L)).
    pub fn energy(&self) -> f64 {
        self.geo.energy_from_state(&self.y)
    }

    /// Take one integrator step (a Dormand–Prince step may be rejected and retried inside this
    /// call). Returns the proper time the step advanced, 0 if the orbit has already ended.
    pub fn step(&mut self) -> f64 {
        if self.status != Status::Bound {
            return 0.0;
        }
        self.prev_y = self.y;
        self.prev_tau = self.tau;

        // Close to the horizon, never step more than a bit past it: the equations are smooth
        // there, but a huge step could throw r negative before the crossing is noticed.
        let (r, rdot) = (self.y[R], self.y[RDOT]);
        let limit = if rdot < 0.0 {
            1.5 * (r - self.r_stop) / -rdot
        } else {
            f64::INFINITY
        };

        match self.method {
            Method::Rk4 { dt } => {
                let h = dt.min(limit);
                self.rk4.step(&self.geo, self.tau, &mut self.y, h);
                self.tau += h;
            }
            Method::Dopri { .. } => loop {
                let sweep = if self.geo.l > 0.0 {
                    self.max_dphi * r * r / self.geo.l
                } else {
                    f64::INFINITY
                };
                let mut h = self.h.min(limit).min(sweep);
                let mut tau = self.tau;
                if self.dp.try_step(&self.geo, &mut tau, &mut self.y, &mut h) {
                    self.tau = tau;
                    self.h = h;
                    break;
                }
                if let Some(err) = self.dp.failure() {
                    self.failure = Some(err);
                    self.status = Status::Failed;
                    return 0.0;
                }
                self.h = h;
            },
        }
        self.steps += 1;
        let advanced = self.tau - self.prev_tau;

        if !self.y.iter().all(|v| v.is_finite()) {
            self.status = Status::Failed;
            return advanced;
        }
        if self.prev_y[RDOT] < 0.0
            && self.y[RDOT] >= 0.0
            && let Some((s, tau)) = self.locate(|s| s[RDOT])
        {
            self.periapses.push(Periapsis {
                tau,
                r: s[R],
                phi: s[PHI],
            });
        }
        if self.y[R] <= self.r_stop {
            let r_stop = self.r_stop;
            if let Some((s, tau)) = self.locate(|s| s[R] - r_stop) {
                self.y = s;
                self.tau = tau;
            }
            self.status = Status::Plunged;
            self.horizon_tau = Some(self.tau);
        } else if self.y[R] > self.r_escape && self.y[RDOT] > 0.0 {
            self.status = Status::Escaped;
        }
        advanced
    }

    /// Step until the proper time reaches `tau_end` or the orbit ends. The last step may go a
    /// little past `tau_end`.
    pub fn integrate_to(&mut self, tau_end: f64) {
        while self.status == Status::Bound && self.tau < tau_end {
            self.step();
        }
    }

    /// Find where `g` changes sign inside the most recent step, by bisection on the step length
    /// with a fine RK4 (the integrator's own error is not involved, so events are located far
    /// more accurately than the step). Returns the state and proper time there, or `None` if `g`
    /// has the same sign at both ends.
    pub fn locate<F: Fn(&[f64; 4]) -> f64>(&self, g: F) -> Option<([f64; 4], f64)> {
        let (y0, t0) = (self.prev_y, self.prev_tau);
        let span = self.tau - t0;
        let g0 = g(&y0);
        let g1 = g(&self.y);
        if g0 == 0.0 {
            return Some((y0, t0));
        }
        if g0.signum() == g1.signum() && g1 != 0.0 {
            return None;
        }
        let (mut lo, mut hi) = (0.0, span);
        for _ in 0..100 {
            let mid = 0.5 * (lo + hi);
            if mid == lo || mid == hi {
                break;
            }
            let gm = g(&self.fine_advance(&y0, mid));
            if gm.signum() == g0.signum() && gm != 0.0 {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let h = 0.5 * (lo + hi);
        Some((self.fine_advance(&y0, h), t0 + h))
    }

    fn fine_advance(&self, y0: &[f64; 4], h: f64) -> [f64; 4] {
        let mut y = *y0;
        let mut rk = Rk4::new(4);
        let sub = h / REFINE_SUBSTEPS as f64;
        let mut t = 0.0;
        for _ in 0..REFINE_SUBSTEPS {
            rk.step(&self.geo, t, &mut y, sub);
            t += sub;
        }
        y
    }
}

#[cfg(test)]
mod tests {
    //! Validation tests (docs/VALIDATION.md, "Black hole orbits"). Run with `--nocapture` to see
    //! the measured numbers.

    use super::*;

    const M: f64 = 1.0;
    const BH: Schwarzschild = Schwarzschild { m: M };

    fn dopri(tol: f64) -> Method {
        Method::Dopri {
            rtol: tol,
            atol: tol,
        }
    }

    /// An orbit that starts at apoapsis of (p, e), moving tangentially.
    fn from_pe(p: f64, e: f64, method: Method) -> Orbit {
        let (_, l) = BH.pe_to_el(p, e);
        let r0 = p / (1.0 - e);
        Orbit::new(Geodesic::from_turning_point(M, r0, l), r0, 0.0, method, 1e9)
    }

    #[test]
    fn special_radii_and_v_eff() {
        assert_eq!(BH.horizon(), 2.0);
        assert_eq!(BH.photon_sphere(), 3.0);
        assert_eq!(BH.marginally_bound(), 4.0);
        assert_eq!(BH.isco(), 6.0);
        // V_eff(4M) with L = 4M is exactly 1: the top of the barrier for the E = 1 orbit.
        assert!((BH.v_eff(4.0, 4.0) - 1.0).abs() < 1e-15);
        // Far away, V_eff → 1 (the rest energy).
        assert!((BH.v_eff(1e9, 3.0) - 1.0).abs() < 1e-8);
    }

    #[test]
    fn circular_orbit_formulas() {
        // ISCO: L = 2√3 M and E = √(8/9).
        assert!((BH.l_circular(6.0) - 12.0_f64.sqrt()).abs() < 1e-14);
        assert!((BH.e_circular(6.0) - (8.0_f64 / 9.0).sqrt()).abs() < 1e-14);
        // Marginally bound: E = 1 at 4M.
        assert!((BH.e_circular(4.0) - 1.0).abs() < 1e-14);
        // A circular orbit sits at the bottom of V_eff: V = E², V' = 0.
        for r in [4.0, 6.0, 10.0, 50.0] {
            let (e, l) = (BH.e_circular(r), BH.l_circular(r));
            assert!((BH.v_eff(r, l) - e * e).abs() < 1e-13, "r = {r}");
            let h = 1e-5 * r;
            let slope = (BH.v_eff(r + h, l) - BH.v_eff(r - h, l)) / (2.0 * h);
            assert!(slope.abs() < 1e-9, "V' at r = {r}: {slope:e}");
        }
        // The values the brief quotes for r = 10M.
        assert!((BH.l_circular(10.0) - 3.7796447).abs() < 1e-7);
        assert!((BH.e_circular(10.0) - 0.95618289).abs() < 1e-8);
    }

    #[test]
    fn pe_and_el_round_trip() {
        for (p, e) in [(12.0, 0.5), (1000.0, 0.2), (7.5, 0.1), (30.0, 0.9)] {
            let (en, l) = BH.pe_to_el(p, e);
            let (p2, e2) = BH.el_to_pe(en, l).expect("bound orbit");
            assert!(
                (p2 - p).abs() < 1e-9 * p && (e2 - e).abs() < 1e-9,
                "{p} {e}: {p2} {e2}"
            );
            // The turning points are r = p/(1 ± e).
            assert!((BH.v_eff(p / (1.0 - e), l) - en * en).abs() < 1e-12);
            assert!((BH.v_eff(p / (1.0 + e), l) - en * en).abs() < 1e-12);
        }
    }

    /// A circular orbit at r = 10M for ten turns: radius, coordinate period and proper period.
    #[test]
    fn circular_orbit_at_10m() {
        let r0 = 10.0;
        let geo = Geodesic::circular(M, r0);
        let mut orbit = Orbit::new(geo, r0, 0.0, dopri(1e-12), 1e9);
        let (turns, mut worst_r) = (10.0, 0.0_f64);
        let target = turns * TAU;
        let mut hit = None;
        while hit.is_none() && orbit.status() == Status::Bound {
            orbit.step();
            worst_r = worst_r.max((orbit.state()[R] - r0).abs());
            if let Some((s, tau)) = orbit.locate(|s| s[PHI] - target) {
                hit = Some((s[T], tau));
            }
        }
        let (t_end, tau_end) = hit.expect("ten turns completed");
        let (t_period, tau_period) = (t_end / turns, tau_end / turns);
        let (t_exact, tau_exact) = (BH.period_coordinate(r0), BH.period_proper(r0));
        let (e_t, e_tau) = (
            (t_period / t_exact - 1.0).abs(),
            (tau_period / tau_exact - 1.0).abs(),
        );
        println!(
            "circular 10M: max |r - 10M| {worst_r:e}; coordinate period {t_period:.7} (exact {t_exact:.7}) rel {e_t:e}; proper period {tau_period:.7} (exact {tau_exact:.7}) rel {e_tau:e}"
        );
        assert!((t_exact - 198.6917653).abs() < 1e-6);
        assert!((tau_exact - 166.2374576).abs() < 1e-6);
        assert!(worst_r < 1e-8, "radius drift {worst_r:e}");
        assert!(e_t < 1e-9 && e_tau < 1e-9);
    }

    /// E (recovered from the radial equation) and L over twenty orbits of a strong-field ellipse.
    #[test]
    fn energy_and_angular_momentum_are_conserved() {
        let mut orbit = from_pe(12.0, 0.5, dopri(1e-12));
        let e0 = orbit.energy();
        let (e_exact, l_exact) = BH.pe_to_el(12.0, 0.5);
        assert!((e0 / e_exact - 1.0).abs() < 1e-14 && (orbit.geo.l / l_exact - 1.0).abs() < 1e-14);
        let mut worst = 0.0_f64;
        // Twenty radial periods: the periapsis list says when they are done.
        while orbit.status() == Status::Bound && orbit.periapses().len() < 20 {
            orbit.step();
            worst = worst.max((orbit.energy() / e0 - 1.0).abs());
        }
        println!(
            "p=12 e=0.5, 20 orbits: max |dE/E| = {worst:e}, steps {}",
            orbit.steps()
        );
        assert_eq!(orbit.periapses().len(), 20);
        assert!(worst < 1e-10, "energy drift {worst:e}");
        // L is constant by construction; φ̇ r² reproduces it exactly.
        let mut dy = [0.0; 4];
        orbit.geo.deriv(0.0, orbit.state(), &mut dy);
        assert!((dy[PHI] * orbit.state()[R].powi(2) / orbit.geo.l - 1.0).abs() < 1e-14);
    }

    /// The advance of the periapsis per orbit, measured from successive minima of r.
    fn measured_advance(p: f64, e: f64, orbits: usize, method: Method) -> Vec<f64> {
        let mut orbit = from_pe(p, e, method);
        while orbit.status() == Status::Bound && orbit.periapses().len() < orbits + 1 {
            orbit.step();
        }
        orbit
            .periapses()
            .windows(2)
            .map(|w| w[1].phi - w[0].phi - TAU)
            .collect()
    }

    #[test]
    fn periapsis_advance_matches_the_exact_formula() {
        for (p, e, expect, tol) in [
            (12.0, 0.5, 2.6495774, 1e-7),
            (1000.0, 0.2, 0.018934997, 1e-9),
        ] {
            let exact = BH.periapsis_advance(p, e).unwrap();
            let rel_formula = (exact - expect).abs() / expect;
            let got = measured_advance(p, e, 5, dopri(1e-12));
            let worst = got
                .iter()
                .map(|d| ((d - exact) / exact).abs())
                .fold(0.0, f64::max);
            println!(
                "p={p} e={e}: exact {exact:.9} (brief {expect}), formula vs brief rel {rel_formula:e}; measured {:.9}, worst rel err {worst:e}",
                got[0]
            );
            assert!(
                (exact - expect).abs() < tol,
                "formula {exact} vs brief {expect}"
            );
            assert!(worst < 1e-8, "p={p}: {worst:e}");
        }
    }

    #[test]
    fn weak_field_limit_is_six_pi_m_over_p() {
        let mut diffs = Vec::new();
        for p in [100.0, 1000.0, 10000.0] {
            let exact = BH.periapsis_advance(p, 0.2).unwrap();
            let weak = BH.periapsis_advance_weak(p);
            let rel = (exact - weak) / exact;
            println!("p={p}: exact {exact:.9}, 6πM/p {weak:.9}, relative difference {rel:e}");
            diffs.push((p, rel));
        }
        // The relative difference falls as M/p: ×10 for each factor 10 in p.
        for w in diffs.windows(2) {
            let ratio = w[0].1 / w[1].1;
            assert!((8.0..12.0).contains(&ratio), "ratio {ratio}");
        }
        let at_1000 = BH.periapsis_advance(1000.0, 0.2).unwrap();
        assert!((at_1000 - 0.0189350).abs() < 1e-7);
        assert!((BH.periapsis_advance_weak(1000.0) - 0.0188496).abs() < 1e-7);
    }

    /// A circular orbit pushed by 1e-4 in ṙ.
    fn perturbed_circular(r0: f64, orbits: f64) -> Orbit {
        let geo = Geodesic::circular(M, r0);
        let mut orbit = Orbit::new(geo, r0, 1e-4, dopri(1e-12), 1e9);
        let t_end = orbits * BH.period_proper(r0);
        orbit.integrate_to(t_end);
        orbit
    }

    #[test]
    fn stability_around_the_isco() {
        // 7M is outside the ISCO: the perturbation oscillates but never grows.
        let r0 = 7.0;
        let geo = Geodesic::circular(M, r0);
        let mut orbit = Orbit::new(geo, r0, 1e-4, dopri(1e-12), 1e9);
        let t_end = 20.0 * BH.period_proper(r0);
        let mut worst = 0.0_f64;
        while orbit.status() == Status::Bound && orbit.tau() < t_end {
            orbit.step();
            worst = worst.max((orbit.state()[R] / r0 - 1.0).abs());
        }
        println!("7M, 20 orbits after a 1e-4 kick: max |r/7M - 1| = {worst:e}");
        assert_eq!(orbit.status(), Status::Bound);
        assert!(worst < 0.01);

        // 5M is inside it: the same kick grows and the particle falls in.
        let orbit5 = perturbed_circular(5.0, 40.0);
        let tau_h = orbit5.horizon_tau().expect("5M circular orbit plunges");
        let turns = orbit5.state()[PHI] / TAU;
        println!("5M, kick 1e-4: plunged at tau = {tau_h:.1} M after {turns:.2} turns");
        assert_eq!(orbit5.status(), Status::Plunged);
        assert!(turns < 15.0, "{turns} turns");
    }

    /// E = 1, L = 4M, from far away: the particle winds onto the unstable orbit at 4M.
    #[test]
    fn zoom_whirl_at_the_marginally_bound_orbit() {
        let (r0, l) = (60.0, 4.0);
        let rdot0 = -(1.0 - BH.v_eff(r0, l)).sqrt();
        let geo = Geodesic { m: M, e: 1.0, l };
        let mut orbit = Orbit::new(geo, r0, rdot0, dopri(1e-13), 1e9);
        // Longest stretch with |r − 4M| < 1e-3, as the azimuth swept during it.
        let (mut start, mut best, mut inside) = (0.0, 0.0_f64, false);
        for _ in 0..2_000_000 {
            if orbit.status() != Status::Bound || orbit.tau() > 400.0 {
                break;
            }
            orbit.step();
            let (r, phi) = (orbit.state()[R], orbit.state()[PHI]);
            if (r - 4.0).abs() < 1e-3 {
                if !inside {
                    (inside, start) = (true, phi);
                }
                best = best.max(phi - start);
            } else {
                inside = false;
            }
        }
        let whirls = best / TAU;
        println!(
            "E=1, L=4M: stays within 4M ± 1e-3 for {whirls:.2} whirls (status {:?})",
            orbit.status()
        );
        assert!(whirls >= 3.0, "{whirls} whirls");
    }

    /// Radial fall from rest at 10M, against the cycloid solution.
    #[test]
    fn radial_infall_follows_the_cycloid() {
        let r0 = 10.0;
        let scale = (r0 * r0 * r0 / (8.0 * M)).sqrt();
        let tau_of = |eta: f64| scale * (eta + eta.sin());
        let r_of = |eta: f64| 0.5 * r0 * (1.0 + eta.cos());
        // tau(eta) increases monotonically on [0, pi]: bisect for eta.
        let eta_of = |tau: f64| {
            let (mut lo, mut hi) = (0.0, PI);
            for _ in 0..100 {
                let mid = 0.5 * (lo + hi);
                if tau_of(mid) < tau {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            0.5 * (lo + hi)
        };
        let geo = Geodesic::from_turning_point(M, r0, 0.0);
        let mut orbit = Orbit::new(geo, r0, 0.0, dopri(1e-12), 1e9);
        let mut worst = 0.0_f64;
        while orbit.status() == Status::Bound {
            orbit.step();
            if orbit.status() == Status::Bound {
                let eta = eta_of(orbit.tau());
                worst = worst.max((orbit.state()[R] / r_of(eta) - 1.0).abs());
            }
        }
        let tau_h = orbit.horizon_tau().unwrap();
        // The cycloid reaches r = 2M(1 + 1e-6) at cos η = 2 r_stop / r0 − 1.
        let eta_h = (2.0 * 2.0 * M * (1.0 + HORIZON_MARGIN) / r0 - 1.0).acos();
        let tau_exact = tau_of(eta_h);
        let rel = (tau_h / tau_exact - 1.0).abs();
        let bound = BH.infall_proper_time(r0);
        println!(
            "infall from 10M: tau(horizon) {tau_h:.9} (cycloid {tau_exact:.9}) rel {rel:e}; to r=0 {bound:.4}; worst r rel {worst:e}"
        );
        assert!(tau_h < bound && (bound - 35.124).abs() < 1e-3);
        assert!(rel < 1e-9 && worst < 1e-9);
        // Coordinate time keeps growing as the horizon is approached.
        assert!(orbit.state()[T] > 50.0);
    }

    #[test]
    fn rk4_with_a_small_step_agrees_with_dopri() {
        let a = measured_advance(12.0, 0.5, 2, Method::Rk4 { dt: 0.01 });
        let exact = BH.periapsis_advance(12.0, 0.5).unwrap();
        let err = ((a[0] - exact) / exact).abs();
        println!(
            "RK4 dt=0.01, p=12 e=0.5: advance {:.9} rel err {err:e}",
            a[0]
        );
        assert!(err < 1e-6);
    }

    #[test]
    fn unstable_or_unbound_orbits_have_no_advance() {
        assert!(BH.periapsis_advance(6.9, 0.5).is_none()); // p < 2M(3 + e) = 7
        assert!(BH.el_to_pe(1.2, 4.0).is_none()); // unbound
        assert!(BH.turning_inverse_radii(0.9, 0.0).is_none());
    }
}
