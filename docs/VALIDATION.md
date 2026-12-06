# Validation and accuracy

Tachyon Lab only works if you can trust it, so every solver is checked against a known answer, and a failing physics test blocks the build. This document lists what is checked, how tightly, and what is still planned.

**Status key:** ✅ implemented and run in CI · 🔜 planned with its module.

## Solver checks

| Module                       | Method       | Check                                                              | Tolerance                                              | Status |
| ---------------------------- | ------------ | ------------------------------------------------------------------ | ------------------------------------------------------ | ------ |
| Motion & integrators         | RK4          | Projectile without drag vs the exact parabola                      | rel. error < 1e-8 (dt = 1e-3)                          | ✅     |
| Motion & integrators         | RK4          | Projectile with linear drag vs the closed-form solution            | rel. error < 1e-8 (dt = 1e-3)                          | ✅     |
| Motion & integrators         | RK4          | Quadratic-drag fall reaches the terminal speed √(g/c)              | rel. error < 1e-6                                      | ✅     |
| Motion & integrators         | Euler, RK4   | Convergence order: halving dt divides the error by 2 (Euler), 16 (RK4) | ratio within a few percent                         | ✅     |
| Motion & integrators         | Verlet       | Energy of a harmonic oscillator, 10⁶ steps                         | bounded, no secular drift; \|ΔE/E\| < 1e-4             | ✅     |
| Motion & integrators         | Semi-implicit Euler | Energy of a harmonic oscillator, 10⁶ steps                  | bounded; \|ΔE/E\| < 2·dt                               | ✅     |
| Motion & integrators         | Euler        | Energy of a harmonic oscillator grows exactly as (1 + dt²)ⁿ        | rel. error < 1e-9                                      | ✅     |
| Motion & integrators         | Euler, semi-implicit | With gravity only, height errs by ±½·g·t·dt (Euler high, semi-implicit low) | abs. error < 1e-9                       | ✅     |
| Motion & integrators         | Closed form  | Linear-drag landing time vs RK4 (dt = 1e-3) and as a root of the height | rel. error < 1e-6                                 | ✅     |
| Projectile lab               | RK4          | Landing distance and time vs exact, no drag and linear drag (dt = 1e-3) | rel. error < 1e-6                                 | ✅     |
| Projectile lab               | RK4          | Landing at a coarse step (dt = 0.05) with cubic-Hermite interpolation | rel. error < 1e-9                                   | ✅     |
| Projectile lab               | RK4          | A drag-free ball lands at its launch speed (energy conserved)      | abs. error < 1e-9                                      | ✅     |
| Oscillators & phase space    | RK4          | Damped and driven oscillator vs the analytic solution (undamped, under-, critically and overdamped) | abs. error < 1e-8 (dt = 1e-3) | ✅     |
| Oscillators & phase space    | RK4          | Undamped resonance (ω_d = ω₀) vs the closed form (x = F t sin ω₀t / 2ω₀) | abs. error < 1e-8 (dt = 1e-3)                     | ✅     |
| Oscillators & phase space    | Closed form  | Steady amplitude at resonance equals F / (2ζω₀²)                   | rel. error < 1e-3                                      | ✅     |
| Oscillators & phase space    | Euler        | Energy ratio after n steps equals (1 + (ω₀dt)²)ⁿ in the lab sim    | rel. error < 1e-9                                      | ✅     |
| Oscillators & phase space    | Semi-implicit Euler | Energy stays bounded on the lab sim                         | within 20% of start (dt = 0.05)                        | ✅     |
| Pendulum                     | Closed form  | Elliptic integral K(m) and Jacobi sn, cn, dn vs known values and identities | abs. error < 1e-12                          | ✅     |
| Pendulum                     | RK4          | Nonlinear pendulum vs the exact elliptic-function solution (θ₀ up to 172°) | abs. error < 1e-7                            | ✅     |
| Pendulum                     | Closed form  | Period grows with amplitude: 1.1803 × the small-angle value at 90°  | rel. error < 1e-9                                      | ✅     |
| Pendulum                     | RK4          | The lab's fine-RK4 reference vs the exact solution (20°, 90°, 150°) | abs. error < 1e-8                                     | ✅     |
| Pendulum                     | Euler        | Energy grows, so the swing grows by itself                         | qualitative (asserted in tests)                        | ✅     |
| Orbits & central forces      | Closed form  | Kepler's equation solved to round-off (e up to 0.99)               | residual < 1e-12                                       | ✅     |
| Orbits & central forces      | Closed form  | Exact orbit conserves E and L and returns to the start each period | abs. error < 1e-9                                      | ✅     |
| Orbits & central forces      | RK4          | Orbit vs the exact Kepler solution over two periods (dt = 2e-4)    | position error < 1e-6                                  | ✅     |
| Orbits & central forces      | RK4          | Kepler period vs T² ∝ a³ (five orbits, several μ)                  | rel. error < 1e-5                                      | ✅     |
| Orbits & central forces      | Verlet       | Angular momentum over 4·10⁵ steps; energy error stays bounded     | |ΔL/L| < 1e-10; |ΔE/E| < 5e-3                       | ✅     |
| Orbits & central forces      | Euler        | Energy and angular momentum grow, so the orbit spirals outward     | qualitative (asserted in tests)                        | ✅     |
| Orbits & central forces      | Semi-implicit Euler | A circular orbit stays circular over 2·10⁵ steps            | radius within 1% of start                              | ✅     |
| Adaptive integrator          | Dormand–Prince 5(4) | Exponential decay (t = 10) and harmonic oscillator (t = 20) vs exact at rtol = atol = 1e-10 | global error < 1e-8 (measured 1.8e-11, 8.2e-10) | ✅     |
| Adaptive integrator          | Dormand–Prince 5(4) | Global error vs tolerance at rtol = 1e-6, 1e-8, 1e-10 (decay, oscillator) | each two decades of rtol gives 1–4 decades of error | ✅     |
| Adaptive integrator          | Dormand–Prince 5(4) | Fixed-step mode (fac_min = fac_max = 1): halving h divides the error by 2⁵ | ratio within 25–40 (measured 33.3, 32.3)               | ✅     |
| Adaptive integrator          | Dormand–Prince 5(4) | Kepler e = 0.9, 10 periods at rtol = atol = 1e-12: energy and angular momentum | \|ΔE/E\|, \|ΔL/L\| < 1e-9 (measured 1.8e-10, 1.5e-11) | ✅     |
| Adaptive integrator          | Dormand–Prince 5(4) | Same orbit: position after each period vs the start             | within 1e-6 · a (measured 4.1e-8 · a)                  | ✅     |
| Adaptive integrator          | Dormand–Prince 5(4) | Mean accepted h near apocentre vs near pericentre (e = 0.9)       | ratio ≥ 10 (measured 39)                               | ✅     |
| Adaptive integrator          | Dormand–Prince 5(4) | `integrate_to` lands on the requested end time                    | bit-for-bit equal t                                    | ✅     |
| Adaptive integrator          | Dormand–Prince 5(4) | FSAL: every step after the first costs six evaluations; a collapsing step is an error, not a panic | exact count; error returned | ✅     |
| Black hole orbits            | Closed forms | Circular-orbit E and L, V_eff at its minimum with V′ = 0, the special radii 2M, 3M, 4M, 6M, E = 1 at 4M, and the (p, e) ↔ (E, L) round trip | abs. error < 1e-12 (V′ < 1e-9) | ✅     |
| Black hole orbits            | Dormand–Prince 5(4) | Circular orbit at r = 10M, 10 orbits, rtol = atol = 1e-12: radius, coordinate period 198.6917653 M and proper period 166.2374576 M | radius within 1e-8 M, periods rel. error < 1e-9 (measured 0, 5.6e-16, 2.2e-16) | ✅     |
| Black hole orbits            | Dormand–Prince 5(4) | E (from ṙ² + V_eff) over 20 orbits of the p = 12M, e = 0.5 ellipse at rtol = atol = 1e-12 | relative drift < 1e-10 (measured 9.2e-13) | ✅     |
| Black hole orbits            | Dormand–Prince 5(4) | Periapsis advance from successive r-minima (located inside the step) vs the exact elliptic-integral formula: p = 12M, e = 0.5 (2.6495774 rad) and p = 1000M, e = 0.2 (0.018934997 rad) | rel. error < 1e-8 (measured 3.1e-12, 3.0e-10) | ✅     |
| Black hole orbits            | RK4          | Same advance at p = 12M, e = 0.5 with a fixed step of 0.01 M | rel. error < 1e-6 (measured 4.4e-14) | ✅     |
| Black hole orbits            | Closed form  | Weak-field limit: exact advance vs 6πM/p at p = 100M, 1000M, 10000M (e = 0.2); 0.0189350 against 0.0188496 at 1000M | relative difference falls as M/p (measured 4.5e-2, 4.5e-3, 4.5e-4) | ✅     |
| Black hole orbits            | Dormand–Prince 5(4) | Stability: a circular orbit at 7M kicked by 1e-4 in ṙ for 20 orbits; the same kick at 5M | stays within 1% of 7M (measured 5.3e-4); at 5M it plunges after 9.7 laps (544 M of proper time) | ✅     |
| Black hole orbits            | Dormand–Prince 5(4) | Zoom-whirl: E = 1, L = 4M from r = 60M at rtol = atol = 1e-13 winds onto the unstable circle at 4M | within 4M ± 1e-3 for ≥ 3 whirls (measured 3.7) | ✅     |
| Black hole orbits            | Dormand–Prince 5(4) | Radial infall from rest at 10M against the cycloid r(η), τ(η), and the proper time to the horizon margin r = 2M(1 + 1e-6) | rel. error < 1e-9 (measured 6.3e-12 in r, 4.2e-13 in τ); below π√(r₀³/8M) = 35.124 M (measured 33.70 M) | ✅     |
| Black hole lab               | Dormand–Prince 5(4) | The seven presets: circular and ellipses stay bound, the exact advance equals the measured one, the inside-ISCO and radial presets plunge | asserted in tests | ✅     |
| Coupled oscillators          | Eigen        | Jacobi eigenvalues of N masses (N ≤ 12) vs ωₖ = 2ω₀ sin(kπ / (2(N+1))) | rel. error < 1e-10                                  | ✅     |
| Coupled oscillators          | Closed form  | Mode shapes are orthogonal; a single mode is a standing wave at its own frequency | abs. error < 1e-12                           | ✅     |
| Coupled oscillators          | RK4          | Five masses with one plucked vs the exact normal-mode sum (dt = 1e-3) | abs. error < 1e-8                                 | ✅     |
| Coupled oscillators          | Verlet, Euler | Energy of the chain: bounded under Verlet, grows under Euler      | |ΔE/E| < 1e-3 (Verlet); > 200% (Euler)               | ✅     |
| 1D wavefunction              | Split-step   | Norm after 400 steps through a barrier with a step four times too large | |1 − ‖ψ‖²| < 1e-12                          | ✅     |
| 1D wavefunction              | Split-step   | Free Gaussian width σ(t) vs the analytic spreading; centre vs x₀ + k₀t | rel. error < 1e-5; abs. error < 1e-6                | ✅     |
| 1D wavefunction              | Split-step   | The Gaussian saturates σₓσₚ = ½ at the start and exceeds it after spreading | abs. error < 1e-6                              | ✅     |
| 1D wavefunction              | Split-step   | Coherent state in a harmonic well (ω = 1, x₀ = 2, three periods, dt = 0.005): ⟨x⟩(t) vs x₀ cos(ωt), ⟨p⟩ vs −x₀ω sin(ωt), width vs 1/√(2ω) | abs. error < 1e-3 (N = 1024); measured 4e-5, 4e-5, 2e-6 | ✅     |
| 1D wavefunction              | Imaginary time | Harmonic-oscillator energies Eₙ = (n + ½)ħω, n ≤ 3               | abs. error < 1e-5                                      | ✅     |
| 1D wavefunction              | Imaginary time | Hard-walled box (V = 100) levels vs the exact square-well roots, n ≤ 3; the roots tend to n²π²/(2a²) as V → ∞ | rel. error < 2e-3; < 1e-3 | ✅ |
| 1D wavefunction              | Scattering   | Transmitted share vs momentum-averaged analytic T, rectangular barrier; and a step above its energy | abs. error < 0.01·T + 0.002; < 0.01 | ✅     |
| 1D wavefunction              | Split-step   | Ground-state ⟨E⟩ stays at ½ω and the density does not move over 2000 steps | abs. error < 1e-4; < 1e-3                        | ✅     |
| Qubit & Bloch sphere         | Matrix       | Gate identities (H² = I, HZH = X, HXH = Z, S² = Z, T² = S, XY = iZ) | error < 1e-12                                       | ✅     |
| Qubit & Bloch sphere         | Matrix       | Every gate's matrix agrees with its rotation of the Bloch sphere (up to global phase) | error < 1e-12                          | ✅     |
| Qubit & Bloch sphere         | Matrix       | Pure states stay pure (|r| = 1) through 200 gates; H·T·H gives P(0) = cos²(π/8) | error < 1e-12                          | ✅     |
| Qubit & Bloch sphere         | Kraus        | ρ stays positive semidefinite with trace 1 under 3000 steps of mixed noise and gates | trace error < 1e-12; eigenvalues ≥ −1e-12  | ✅     |
| Qubit & Bloch sphere         | Kraus        | Population relaxes as e^(−t/T₁) and coherence as e^(−t/T₂), whatever the step | abs. error < 1e-12                          | ✅     |
| Two-level systems            | ODE          | Rabi populations vs the generalized Rabi formula                   | abs. error < 1e-6                                      | 🔜     |

The implemented rows live in `crates/physics/src/ode/tests.rs`, `crates/physics/src/projectile.rs`, `crates/physics/src/oscillator.rs`, `crates/physics/src/kepler.rs`, `crates/physics/src/pendulum.rs`, `crates/physics/src/coupled.rs`, `crates/physics/src/qubit.rs`, `crates/physics/src/schrodinger.rs` and the `physics-wasm` simulation tests. Run them with `cargo test --workspace`.

## Lesson accuracy

Lessons are held to the same standard as the solvers (full standard in [CURRICULUM.md](CURRICULUM.md)):

- Every number in a worked example or answer is recomputed independently by a test, so a wrong value fails CI.
- Equations are rendered in strict mode at build time; an invalid equation fails the build.
- Every lesson passes an automated structure check: required sections, word range, valid prerequisites with no cycles, and links to simulations that exist.
- A lesson is labelled **draft** until its author has derived the key steps by hand and marked it **reviewed**.
- Notation is defined once and reused consistently; a symbol never changes meaning between lessons.

## Known limits (shown in the interface when relevant)

- **Split-step is periodic.** Without absorbing boundaries, a wave packet leaving one side comes back on the other.
- **Grid resolution.** The packet's momentum must satisfy |p| ≪ πħ/dx, otherwise the result aliases. The interface warns when p₀ + 3Δp approaches this limit.
- **Drawn potentials are clamped.** Very steep walls need a smaller time step (the interface warns).
- **A packet is not a single energy.** The analytic T(E) for one energy differs from the transmission of a packet; the interface shows both.

## Units

Natural units (ħ = m = 1) by default: lengths in arbitrary units _a_, times in _ma²/ħ_. Atomic units and SI scaling are display-only conversions; solvers always work in natural units.
