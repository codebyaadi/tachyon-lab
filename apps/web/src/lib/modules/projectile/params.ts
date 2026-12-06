import type { ParamSpec } from '../../shell/params';
import type { Preset } from '../../shell/presets';

export const VERSION = 1;

export type ProjectileParams = {
	speed: number;
	angle: number;
	height: number;
	g: number;
	linear: number;
	quadratic: number;
	dt: number;
	method: 'euler' | 'semi' | 'rk4';
};

export const DEFAULTS: ProjectileParams = {
	speed: 25,
	angle: 40,
	height: 0,
	g: 9.81,
	linear: 0,
	quadratic: 0,
	dt: 0.05,
	method: 'rk4'
};

export const SPECS: ParamSpec[] = [
	{ kind: 'number', key: 'speed', label: 'Launch speed v₀', min: 1, max: 100, step: 0.5, unit: 'm/s' },
	{ kind: 'number', key: 'angle', label: 'Launch angle θ', min: 0, max: 90, step: 1, unit: '°' },
	{ kind: 'number', key: 'height', label: 'Launch height', min: 0, max: 100, step: 1, unit: 'm' },
	{
		kind: 'number',
		key: 'g',
		label: 'Gravity g',
		min: 1.6,
		max: 25,
		step: 0.01,
		unit: 'm/s²',
		help: 'Moon 1.62 · Earth 9.81 · Jupiter 24.8'
	},
	{
		kind: 'number',
		key: 'linear',
		label: 'Linear drag k',
		min: 0,
		max: 2,
		step: 0.01,
		unit: '1/s',
		help: 'Drag proportional to speed (slow, viscous motion). An exact answer exists.'
	},
	{
		kind: 'number',
		key: 'quadratic',
		label: 'Quadratic drag c',
		min: 0,
		max: 0.05,
		step: 0.0005,
		unit: '1/m',
		help: 'Drag proportional to speed squared (fast motion in air). A baseball is about 0.006. No exact answer.'
	},
	{
		kind: 'number',
		key: 'dt',
		label: 'Time step dt',
		min: 0.001,
		max: 0.5,
		step: 0.001,
		unit: 's',
		log: true,
		help: 'Try a large dt with Euler or semi-implicit Euler and watch the landing point move.'
	},
	{
		kind: 'choice',
		key: 'method',
		label: 'Integrator',
		options: [
			{ value: 'euler', label: 'Euler (1st order)' },
			{ value: 'semi', label: 'Semi-implicit Euler (1st order)' },
			{ value: 'rk4', label: 'RK4 (4th order)' }
		]
	}
];

/** Named setups, opened with ?preset=<id>. Ones marked as misconceptions show what a lesson's Common mistakes warn about. */
export const PRESETS: Preset<ProjectileParams>[] = [
	{
		id: 'worked-example',
		label: 'The worked example',
		summary: 'Speed 20 m/s at 30°, no drag. Predict the landing distance (35.3 m) before you launch.',
		params: { speed: 20, angle: 30, height: 0, linear: 0, quadratic: 0, method: 'rk4' }
	},
	{
		id: 'launch-from-height',
		label: 'Launching from above the ground',
		summary:
			'30 m/s sideways and 40 m/s up from 2 m: it lands after about 8.2 s at 246 m. The level-ground range formula does not apply.',
		params: { speed: 50, angle: 53.13, height: 2, linear: 0, quadratic: 0, method: 'rk4' },
		misconception: true
	},
	{
		id: 'real-ball-with-air',
		label: 'A real ball in air',
		summary:
			'Quadratic drag like a baseball: the ball lands short of the drag-free parabola, which is drawn for comparison.',
		params: { speed: 40, angle: 40, height: 0, linear: 0, quadratic: 0.006, method: 'rk4' },
		misconception: true
	},
	{
		id: 'linear-drag',
		label: 'Linear drag (k = 0.5 per second)',
		summary:
			'Drag proportional to speed: 25 m/s at 40° lands at 28.3 m instead of the drag-free 62.7 m, and the exact solution is drawn. A fall under this drag levels off at g/k = 19.6 m/s.',
		params: { speed: 25, angle: 40, height: 0, linear: 0.5, quadratic: 0, method: 'rk4' }
	},
	{
		id: 'thrown-straight-up',
		label: 'Thrown straight up at 100 m/s',
		summary:
			'With quadratic drag c = 0.006 the ball rises only 164 m (510 m without air) and comes back at 37.5 m/s, close to its terminal speed of 40.4 m/s, not the 100 m/s it left with.',
		params: { speed: 100, angle: 90, height: 0, linear: 0, quadratic: 0.006, method: 'rk4' },
		misconception: true
	},
	{
		id: 'euler-large-step',
		label: 'Euler with a large step',
		summary: 'The same throw with Euler and a big dt: the ball goes too high and lands too far.',
		params: { speed: 20, angle: 30, height: 0, linear: 0, quadratic: 0, method: 'euler', dt: 0.2 }
	}
];

/** Method name → the number the wasm `ProjectileSim` expects. */
export const METHOD_CODE = { euler: 0, semi: 1, rk4: 2 } as const;

/** Readout slots shared between worker and UI (SharedArrayBuffer or message fallback). */
export const R = {
	t: 0,
	x: 1,
	y: 2,
	speed: 3,
	energyLost: 4,
	maxHeight: 5,
	landT: 6,
	landX: 7,
	refT: 8,
	refRange: 9,
	refExact: 10,
	landed: 11,
	truncated: 12,
	running: 13,
	dt: 14,
	x0: 15,
	x1: 16,
	y0: 17,
	y1: 18
} as const;
export const READOUT_LEN = 19;
