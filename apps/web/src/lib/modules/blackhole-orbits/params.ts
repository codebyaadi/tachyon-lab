import type { ParamSpec } from '../../shell/params';
import type { Preset } from '../../shell/presets';

export const VERSION = 1;

export type BlackHoleOrbitParams = {
	r0: number;
	launch: number;
	orbits: number;
	method: 'dopri' | 'rk4';
	tol: number;
	dt: number;
	newtonian: 'on' | 'off';
	view: 'orbit' | 'potential';
};

/** Default: the strong-field ellipse, whose long axis visibly turns every lap. */
export const DEFAULTS: BlackHoleOrbitParams = {
	r0: 24,
	launch: 0.78174,
	orbits: 6,
	method: 'dopri',
	tol: 1e-9,
	dt: 0.05,
	newtonian: 'on',
	view: 'orbit'
};

export const SPECS: ParamSpec[] = [
	{
		kind: 'number',
		key: 'r0',
		label: 'Start radius',
		min: 3,
		max: 2000,
		step: 0.1,
		log: true,
		unit: 'M',
		help: 'Distance from the centre, in units of the black hole mass M (G = c = 1). The horizon is at 2, the photon sphere at 3, the innermost stable orbit at 6. Mercury is at about 4 million.'
	},
	{
		kind: 'number',
		key: 'launch',
		label: 'Launch speed',
		min: 0,
		max: 1.5,
		step: 0.001,
		unit: '× circular',
		help: 'Sideways speed as a multiple of the circular-orbit speed here, measured by someone hovering at rest. 1 is a circle, below 1 starts at the far end of an ellipse, above 1 at the near end, and 0 is a fall from rest.'
	},
	{ kind: 'number', key: 'orbits', label: 'Run length', min: 1, max: 40, step: 1, unit: 'orbits' },
	{
		kind: 'choice',
		key: 'method',
		label: 'Integrator',
		options: [
			{ value: 'dopri', label: 'Dormand–Prince 5(4) (adaptive)' },
			{ value: 'rk4', label: 'RK4 (fixed step)' }
		]
	},
	{
		kind: 'number',
		key: 'tol',
		label: 'Tolerance',
		min: 1e-12,
		max: 1e-6,
		step: 1e-12,
		log: true,
		help: 'The adaptive integrator keeps its local error below this. Looser is faster and less exact.'
	},
	{
		kind: 'number',
		key: 'dt',
		label: 'Time step (RK4)',
		min: 0.001,
		max: 1,
		step: 0.001,
		log: true,
		unit: 'M',
		help: 'Proper-time step of the fixed-step integrator. Try 1 near the black hole and watch the energy drift.'
	},
	{
		kind: 'choice',
		key: 'newtonian',
		label: 'Newtonian comparison',
		options: [
			{ value: 'on', label: 'Show Newtonian orbit' },
			{ value: 'off', label: 'Hide it' }
		]
	},
	{
		kind: 'choice',
		key: 'view',
		label: 'Plot',
		options: [
			{ value: 'orbit', label: 'Orbit (top view)' },
			{ value: 'potential', label: 'Effective potential' }
		]
	}
];

/**
 * Named setups, opened with ?preset=<id>. Launch speeds for the ellipses are chosen so the orbit has
 * exactly the semi-latus rectum p and eccentricity e in the summary (the start is the far point).
 * The Rust test `the_presets_do_what_their_summaries_say` runs each one: keep the two in step.
 */
export const PRESETS: Preset<BlackHoleOrbitParams>[] = [
	{
		id: 'circular-orbit',
		label: 'A circular orbit at 10M',
		summary:
			'Launched at exactly the circular speed, the particle stays at 10M. A lap takes 198.7 M of far-away time but only 166.2 M on its own clock.',
		params: { r0: 10, launch: 1, orbits: 4, view: 'orbit' }
	},
	{
		id: 'just-outside-isco',
		label: 'Just outside the last stable orbit',
		summary:
			'Starting at 6.5M, a little faster than circular, the ellipse is only barely stable and its long axis turns by about 6 radians (352°) every lap.',
		params: { r0: 6.5, launch: 1.03, orbits: 4, view: 'orbit' }
	},
	{
		id: 'inside-isco',
		label: 'Inside the last stable orbit: it plunges',
		summary:
			'At 5M, slightly slower than circular, there is no stable orbit left. The particle spirals in and crosses the horizon in about 23 M of its own time.',
		params: { r0: 5, launch: 0.95, orbits: 4, view: 'orbit' }
	},
	{
		id: 'zoom-whirl',
		label: 'Zoom-whirl',
		summary:
			'A long ellipse that dips to 4.3M, close to the unstable circle at 4M: the particle zooms in, whirls around the hole almost circularly, then zooms back out.',
		params: { r0: 38.75, launch: 0.59516, orbits: 4, view: 'orbit' }
	},
	{
		id: 'strong-field-ellipse',
		label: 'Strong-field ellipse (p = 12M, e = 0.5)',
		summary:
			'The ellipse does not close: its near point advances by 2.65 radians (152°) every lap. A Newtonian orbit would repeat the same ellipse.',
		params: { r0: 24, launch: 0.78174, orbits: 6, view: 'orbit' }
	},
	{
		id: 'weak-field-mercury',
		label: 'Weak field: a Mercury-like orbit (p = 1000M)',
		summary:
			'Far from the hole the advance is tiny, 0.0189 radians (1.08°) per lap, and almost exactly 6πM/p. The orbit stays close to its Newtonian ellipse.',
		params: { r0: 1250, launch: 0.89479, orbits: 8, view: 'orbit' }
	},
	{
		id: 'radial-plunge',
		label: 'Radial plunge from 10M',
		summary:
			'Dropped from rest, the particle reaches the horizon after 33.7 M of its own time. A Newtonian particle takes 35.1 M to reach the centre, and a far-away observer never sees it cross.',
		params: { r0: 10, launch: 0, orbits: 1, view: 'orbit' }
	}
];

export const METHOD_CODE = { dopri: 0, rk4: 1 } as const;

/** Status codes the wasm sim reports. */
export const STATUS = { bound: 0, plunged: 1, escaped: 2, failed: 3 } as const;

/** Readout slots shared between worker and UI (SharedArrayBuffer or message fallback). */
export const R = {
	tau: 0,
	t: 1,
	r: 2,
	phi: 3,
	energy: 4,
	energyDrift: 5,
	l: 6,
	advMeasured: 7,
	advExact: 8,
	status: 9,
	horizonTau: 10,
	periCount: 11,
	p: 12,
	ecc: 13,
	rPeri: 14,
	rApo: 15,
	newtonR: 16,
	newtonDead: 17,
	running: 18,
	finished: 19,
	dt: 20,
	speed: 21,
	duration: 22,
	x0: 23,
	x1: 24,
	y0: 25,
	y1: 26
} as const;
export const READOUT_LEN = 27;

/** The special radii of a black hole of mass M = 1, for the plot and the page. */
export const RADII = { horizon: 2, photon: 3, marginallyBound: 4, isco: 6 } as const;
