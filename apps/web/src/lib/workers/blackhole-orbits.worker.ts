/// <reference lib="webworker" />
/**
 * Owns the WebAssembly black-hole orbit simulation AND the plot canvas, so per-frame data never
 * leaves this thread. Two views, chosen by the `view` parameter:
 *
 * - orbit: the x–y plane with the horizon, the photon sphere, the innermost stable orbit, the
 *   relativistic path and the Newtonian path;
 * - potential: the effective potential V_eff(r) for the launch angular momentum, the level E², and
 *   a marker at the particle's radius.
 *
 * The worker chooses the axis ranges and publishes them in the readouts, so the page's HTML tick
 * labels match what is drawn.
 */
import * as Comlink from 'comlink';
import { hexToRgba, LinePlot, type RGBA } from '../gl/linePlot';
import { type BlackHoleOrbitParams, METHOD_CODE, R, RADII, READOUT_LEN } from '../modules/blackhole-orbits/params';
import { fitCentered, plotArea } from '../shell/fitRange';
import type { PlotColors } from '../shell/plotColors';
import init, { BlackHoleOrbitSim, type InitOutput } from '../wasm/pkg/physics_wasm.js';
import wasmUrl from '../wasm/pkg/physics_wasm_bg.wasm?url';

/** Target wall-clock duration of one full run, in seconds. */
const RUN_SECONDS = 8;
/** The animation never advances more than this fraction of the local dynamical time √(r³/M) per frame. */
const FRAME_PHASE = 0.06;
/** The axes stop following a runaway curve at this multiple of the reference extent. */
const MAX_GROWTH = 3;
const CIRCLE_POINTS = 181;

let wasm: InitOutput;
let sim: BlackHoleOrbitSim | undefined;
let plot: LinePlot;
let readouts: Float64Array<ArrayBufferLike> = new Float64Array(READOUT_LEN);
let colors: Record<keyof PlotColors, RGBA>;
let params: BlackHoleOrbitParams;
let running = false;
let dirty = true;
let cssW = 600;
let cssH = 400;
/** Half-extent the orbit view must cover; it grows if a curve leaves the reference extent. */
let ref = 8;
let extent = 8;
let scanned = 0;
let scannedN = 0;
let potentialRange = { x0: 1.5, x1: 30, y0: -0.05, y1: 1.2 };

const circle = { x: new Float64Array(CIRCLE_POINTS), y: new Float64Array(CIRCLE_POINTS) };
const dashed = { x: new Float64Array(CIRCLE_POINTS * 2), y: new Float64Array(CIRCLE_POINTS * 2) };
const seg = { x: new Float64Array(2), y: new Float64Array(2) };
const curve = { x: new Float64Array(400), y: new Float64Array(400) };

const raf: (cb: () => void) => void =
	typeof self.requestAnimationFrame === 'function'
		? (cb) => self.requestAnimationFrame(cb)
		: (cb) => setTimeout(cb, 16);

function getSim(): BlackHoleOrbitSim {
	if (!sim) throw new Error('worker not initialised');
	return sim;
}

function refit() {
	if (params.view === 'orbit') plot.range = fitCentered(extent, extent, cssW, cssH);
	else plot.range = { ...potentialRange };
}

/**
 * Axis range for the potential view: from just outside the horizon to a bit past the far turning
 * point, and tall enough for the barrier and the energy line but not the plunge to V = 0 at the
 * horizon (that part runs off the bottom, which is the point: the curve ends at the horizon).
 */
function fitPotential(s: BlackHoleOrbitSim) {
	const far = Number.isFinite(s.apoapsis_radius()) ? s.apoapsis_radius() : params.r0;
	const x1 = Math.max(14, Math.min(far * 1.15, 2500));
	const e2 = s.energy() ** 2;
	let maxV = e2;
	let low = e2;
	for (let i = 0; i < 400; i++) {
		const r = 3 + ((x1 - 3) * i) / 399;
		const v = s.v_eff(r);
		maxV = Math.max(maxV, v);
		low = Math.min(low, v);
	}
	// The centrifugal wall near the horizon can be enormous for a large L: show the well and the
	// barrier top (about the rest energy 1), and let the wall run off the top of the plot.
	const depth = Math.max(1 - low, 1e-9);
	const top = Math.max(e2, Math.min(maxV, 1 + 0.5 * depth));
	const span = Math.max(top - low, 1e-9);
	potentialRange = { x0: 1.5, x1, y0: low - 0.3 * span, y1: top + 0.15 * span };
}

function applyParams(p: BlackHoleOrbitParams) {
	params = p;
	const args = [p.r0, p.launch, METHOD_CODE[p.method], p.tol, p.dt, p.orbits, p.newtonian === 'on' ? 1 : 0] as const;
	if (sim) sim.set_params(...args);
	else sim = new BlackHoleOrbitSim(...args);
	const far = sim.apoapsis_radius();
	ref = Math.max(p.r0, Number.isFinite(far) ? far : 0, RADII.isco * 1.1);
	extent = ref;
	scanned = 0;
	scannedN = 0;
	fitPotential(sim);
	refit();
	dirty = true;
}

function writeReadouts(s: BlackHoleOrbitSim) {
	readouts[R.tau] = s.tau();
	readouts[R.t] = s.t();
	readouts[R.r] = s.r();
	readouts[R.phi] = s.phi();
	readouts[R.energy] = s.energy();
	readouts[R.energyDrift] = s.energy_drift();
	readouts[R.l] = s.angular_momentum();
	readouts[R.advMeasured] = s.measured_advance();
	readouts[R.advExact] = s.exact_advance();
	readouts[R.status] = s.status();
	readouts[R.horizonTau] = s.horizon_tau();
	readouts[R.periCount] = s.periapsis_count();
	readouts[R.p] = s.semi_latus_rectum();
	readouts[R.ecc] = s.eccentricity();
	readouts[R.rPeri] = s.periapsis_radius();
	readouts[R.rApo] = s.apoapsis_radius();
	readouts[R.newtonR] = s.newton_r();
	readouts[R.newtonDead] = s.newton_dead() ? 1 : 0;
	readouts[R.running] = running ? 1 : 0;
	readouts[R.finished] = s.finished() ? 1 : 0;
	readouts[R.dt] = s.dt();
	readouts[R.speed] = s.local_speed();
	readouts[R.duration] = s.duration();
	const r = plot.range;
	readouts[R.x0] = r.x0;
	readouts[R.x1] = r.x1;
	readouts[R.y0] = r.y0;
	readouts[R.y1] = r.y1;
}

/** A circle of radius `radius` about the origin, as a closed polyline. */
function fillCircle(radius: number) {
	for (let i = 0; i < CIRCLE_POINTS; i++) {
		const a = (2 * Math.PI * i) / (CIRCLE_POINTS - 1);
		circle.x[i] = radius * Math.cos(a);
		circle.y[i] = radius * Math.sin(a);
	}
}

/** A dashed circle: short arcs separated by NaN, which breaks the line. */
function drawDashedCircle(radius: number, color: RGBA, width: number) {
	const dashes = 48;
	let n = 0;
	for (let d = 0; d < dashes; d++) {
		for (let k = 0; k <= 3; k++) {
			const a = (2 * Math.PI * (d + (k / 3) * 0.55)) / dashes;
			dashed.x[n] = radius * Math.cos(a);
			dashed.y[n] = radius * Math.sin(a);
			n++;
		}
		dashed.x[n] = Number.NaN;
		dashed.y[n] = Number.NaN;
		n++;
	}
	plot.series(dashed.x, dashed.y, n, color, width);
}

function drawOrbitView(s: BlackHoleOrbitSim) {
	// Views are re-created each frame: WebAssembly memory can grow and detach old views.
	const n = s.len();
	const xs = new Float64Array(wasm.memory.buffer, s.xs_ptr(), n);
	const ys = new Float64Array(wasm.memory.buffer, s.ys_ptr(), n);
	const nn = s.newton_len();
	const nxs = new Float64Array(wasm.memory.buffer, s.newton_xs_ptr(), nn);
	const nys = new Float64Array(wasm.memory.buffer, s.newton_ys_ptr(), nn);

	// Widen the axes if a curve leaves the reference extent (a Newtonian orbit can run away).
	let grew = false;
	const widen = (v: number) => {
		const a = Math.min(Math.abs(v), ref * MAX_GROWTH);
		if (a > extent) {
			extent = a;
			grew = true;
		}
	};
	for (; scanned < n; scanned++) {
		widen(xs[scanned]);
		widen(ys[scanned]);
	}
	for (; scannedN < nn; scannedN++) {
		widen(nxs[scannedN]);
		widen(nys[scannedN]);
	}
	if (grew) refit();

	const { x0, x1 } = plot.range;
	const area = plotArea(cssW, cssH);
	const pxPerUnit = area.w / (x1 - x0);
	plot.begin(colors.bg);
	plot.grid(colors.grid);

	// Photon sphere (dashed) and innermost stable circular orbit (dashed).
	drawDashedCircle(RADII.photon, colors.s3, 1.5);
	drawDashedCircle(RADII.isco, colors.s4, 1.5);
	// Horizon: a filled disc, drawn as one very thick circle that fills to the centre. It never
	// shrinks below a few pixels, so the hole stays visible when the orbit is far away.
	const rh = Math.max(RADII.horizon, 3.5 / pxPerUnit);
	fillCircle(rh / 2);
	plot.series(circle.x, circle.y, CIRCLE_POINTS, colors.ink, rh * pxPerUnit);

	if (nn > 1) plot.series(nxs, nys, nn, colors.exact, 2);
	if (n > 1) plot.series(xs, ys, n, colors.numeric, 2.5);

	// Markers for the two particles.
	const dot = (x: number, y: number, color: RGBA, width: number) => {
		seg.x[0] = x;
		seg.x[1] = x + 0.0015 * (x1 - x0);
		seg.y[0] = seg.y[1] = y;
		plot.series(seg.x, seg.y, 2, color, width);
	};
	if (params.newtonian === 'on' && nn > 0 && !s.newton_dead()) dot(nxs[nn - 1], nys[nn - 1], colors.exact, 8);
	if (n > 0 && s.status() === 0) dot(xs[n - 1], ys[n - 1], colors.numeric, 9);
}

function drawPotentialView(s: BlackHoleOrbitSim) {
	const { x0, x1, y0 } = plot.range;
	plot.begin(colors.bg);
	plot.grid(colors.grid);
	const e2 = s.energy() ** 2;
	// V_eff(r), sampled densely on a grid that is denser near the horizon.
	const N = curve.x.length;
	for (let i = 0; i < N; i++) {
		const u = i / (N - 1);
		const r = 2 + (x1 - 2) * u * u;
		curve.x[i] = r;
		curve.y[i] = s.v_eff(r);
	}
	plot.series(curve.x, curve.y, N, colors.numeric, 2.5);
	// The level E²: the particle can only be where V_eff ≤ E².
	seg.x[0] = x0;
	seg.x[1] = x1;
	seg.y[0] = seg.y[1] = e2;
	plot.series(seg.x, seg.y, 2, colors.exact, 2);
	// The particle: a marker on the E² line, and a drop line to the curve (its length is ṙ²).
	const r = s.r();
	if (r >= x0 && r <= x1) {
		seg.x[0] = seg.x[1] = r;
		seg.y[0] = s.v_eff(r);
		seg.y[1] = e2;
		plot.series(seg.x, seg.y, 2, colors.ink, 1.5);
		seg.x[1] = r + 0.002 * (x1 - x0);
		seg.y[0] = seg.y[1] = e2;
		plot.series(seg.x, seg.y, 2, colors.numeric, 10);
	}
	// The horizon: the curve ends at r = 2M, where V_eff = 0.
	seg.x[0] = seg.x[1] = 2;
	seg.y[0] = y0;
	seg.y[1] = plot.range.y1;
	plot.series(seg.x, seg.y, 2, colors.ink, 1.5);
}

function draw(s: BlackHoleOrbitSim) {
	if (params.view === 'orbit') drawOrbitView(s);
	else drawPotentialView(s);
}

function frame() {
	const s = getSim();
	if (running) {
		// Steady in proper time, slowed near the hole so a fast whirl stays smooth.
		const dyn = Math.sqrt(Math.max(s.r(), 2) ** 3);
		const dtau = Math.min(s.duration() / (RUN_SECONDS * 60), FRAME_PHASE * dyn);
		running = s.advance_tau(dtau);
		dirty = true;
	}
	if (dirty) {
		draw(s);
		writeReadouts(s);
		dirty = false;
	}
	raf(frame);
}

const api = {
	async init(canvas: OffscreenCanvas, shared: SharedArrayBuffer | null, p: BlackHoleOrbitParams, c: PlotColors) {
		wasm = await init({ module_or_path: wasmUrl });
		plot = new LinePlot(canvas);
		if (shared) readouts = new Float64Array(shared);
		api.setColors(c);
		applyParams(p);
		raf(frame);
	},
	setParams(p: BlackHoleOrbitParams) {
		applyParams(p);
		running = false;
	},
	setColors(c: PlotColors) {
		colors = {
			bg: hexToRgba(c.bg),
			grid: hexToRgba(c.grid),
			numeric: hexToRgba(c.numeric),
			exact: hexToRgba(c.exact, 0.9),
			ink: hexToRgba(c.ink),
			s3: hexToRgba(c.s3),
			s4: hexToRgba(c.s4)
		};
		dirty = true;
	},
	/** Canvas size in device pixels, and the device pixel ratio. */
	resize(width: number, height: number, dpr: number) {
		plot.resize(width, height, dpr);
		cssW = width / dpr;
		cssH = height / dpr;
		refit();
		dirty = true;
	},
	play() {
		const s = getSim();
		if (s.finished()) {
			s.reset();
			scanned = 0;
			scannedN = 0;
			extent = ref;
			refit();
		}
		running = true;
	},
	pause() {
		running = false;
		dirty = true;
	},
	reset() {
		applyParams(params);
		running = false;
	},
	/** Fallback when SharedArrayBuffer is unavailable. */
	getReadouts(): Float64Array {
		return readouts.slice();
	}
};

export type BlackHoleOrbitApi = typeof api;
Comlink.expose(api);
