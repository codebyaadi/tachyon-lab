<script lang="ts">
	import 'katex/dist/katex.min.css';
	import {
		type BlackHoleOrbitParams,
		DEFAULTS,
		PRESETS,
		R,
		READOUT_LEN,
		SPECS,
		STATUS,
		VERSION
	} from '#lib/modules/blackhole-orbits/params.ts';
	import AxisLabels from '#lib/shell/AxisLabels.svelte';
	import { fmt } from '#lib/shell/format.ts';
	import LabLessons from '#lib/shell/LabLessons.svelte';
	import ParamPanel from '#lib/shell/ParamPanel.svelte';
	import PresetPicker from '#lib/shell/PresetPicker.svelte';
	import type { Range } from '#lib/shell/plotLayout.ts';
	import { createSimHost } from '#lib/shell/simHost.svelte.ts';
	import SimStatus from '#lib/shell/SimStatus.svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	let mode = $state<'learn' | 'inspect'>('learn');
	let prediction = $state<'' | 'plunge' | 'stay'>('');
	let host: HTMLDivElement;

	const sim = createSimHost<BlackHoleOrbitParams>({
		worker: () =>
			new Worker(new URL('../../../lib/workers/blackhole-orbits.worker.ts', import.meta.url), { type: 'module' }),
		host: () => host,
		specs: SPECS,
		defaults: DEFAULTS,
		version: VERSION,
		presets: PRESETS,
		readoutLen: READOUT_LEN,
		label: 'A particle orbiting a black hole: its path, the Newtonian path, and the horizon, photon sphere and innermost stable orbit'
	});
	const params = $derived(sim.params);
	const readouts = $derived(sim.readouts);
	const { ready, copied, error, slow } = $derived(sim);

	// The worker picks the axis ranges and publishes them.
	const range = $derived<Range>(
		readouts[R.x1] > readouts[R.x0]
			? { x0: readouts[R.x0], x1: readouts[R.x1], y0: readouts[R.y0], y1: readouts[R.y1] }
			: { x0: -1, x1: 1, y0: -1, y1: 1 }
	);
	const orbitView = $derived(params.view === 'orbit');
	const running = $derived(readouts[R.running] === 1);
	const finished = $derived(readouts[R.finished] === 1);
	const status = $derived(readouts[R.status]);
	const plunged = $derived(status === STATUS.plunged);
	const escaped = $derived(status === STATUS.escaped);
	const failed = $derived(status === STATUS.failed);
	const stable = $derived(Number.isFinite(readouts[R.advExact]));
	const useRk4 = $derived(params.method === 'rk4');
	const showNewton = $derived(params.newtonian === 'on');
	const p = $derived(readouts[R.p]);
	// The leading weak-field estimate, for comparison with the exact advance.
	const weak = $derived((6 * Math.PI) / p);
	const turns = $derived(readouts[R.phi] / (2 * Math.PI));
	const percent = (x: number) => (Number.isFinite(x) ? `${fmt(x * 100, 6)}%` : '—');
	const degrees = (rad: number) => (Number.isFinite(rad) ? `${fmt((rad * 180) / Math.PI, 2)}°` : '');
	const outcome = $derived(plunged ? 'plunge' : 'stay');
	const resultKnown = $derived(finished || plunged || escaped);

	const eq = $derived(data.eq);
</script>

<svelte:head>
	<title>Orbits around a black hole · Tachyon Lab</title>
	<meta
		name="description"
		content="Launch a particle around a Schwarzschild black hole and compare its orbit with the Newtonian one: precession, plunging orbits, and the effective potential."
	/>
	<meta name="robots" content="noindex" />
</svelte:head>

<div class="flex flex-wrap items-baseline justify-between gap-3">
	<div>
		<h1 class="text-2xl font-semibold tracking-tight">Orbits around a black hole</h1>
		<p class="text-sm text-muted">
			Launch a particle, predict whether it plunges, then compare its path with what Newton's gravity would give.
		</p>
	</div>
	<div class="flex rounded-md border border-line p-0.5 text-sm" role="tablist" aria-label="View mode">
		{#each ['learn', 'inspect'] as const as m (m)}
			<button
				role="tab"
				aria-selected={mode === m}
				class="rounded px-3 py-1 capitalize {mode === m ? 'bg-ink text-bg' : 'text-muted hover:text-ink'}"
				onclick={() => (mode = m)}>{m}</button
			>
		{/each}
	</div>
</div>

<p class="mt-3 rounded-md border border-line-strong bg-panel px-3 py-2 text-sm" role="note">
	<strong>Preview: lessons coming.</strong> This lab is finished and checked against exact results, but its lessons are
	not written yet, so it is not listed on the site.
</p>

<div class="mt-5 grid gap-5 lg:grid-cols-[1fr_300px]">
	<section class="min-w-0">
		<div bind:this={host} class="panel relative h-[min(62vh,460px)]">
			<AxisLabels
				{range}
				xLabel={orbitView ? 'x (M)' : 'r (M)'}
				yLabel={orbitView ? 'y (M)' : 'V_eff, E²'}
			/>
			<SimStatus {ready} {error} {slow} />
		</div>
		<div class="mt-2 flex flex-wrap items-center gap-x-4 gap-y-1 text-xs text-muted">
			{#if orbitView}
				<span class="flex items-center gap-1.5"
					><i class="inline-block h-0.5 w-5" style="background:var(--series-1)"></i>relativistic orbit</span
				>
				{#if showNewton}
					<span class="flex items-center gap-1.5"
						><i class="inline-block h-0.5 w-5" style="background:var(--series-2)"></i>Newtonian orbit</span
					>
				{/if}
				<span class="flex items-center gap-1.5"
					><i class="inline-block h-2.5 w-2.5 rounded-full" style="background:var(--ink)"></i>horizon 2M</span
				>
				<span class="flex items-center gap-1.5"
					><i class="inline-block w-5 border-t-2 border-dashed" style="border-color:var(--series-3)"></i>photon sphere 3M</span
				>
				<span class="flex items-center gap-1.5"
					><i class="inline-block w-5 border-t-2 border-dashed" style="border-color:var(--series-4)"></i>last stable orbit 6M</span
				>
			{:else}
				<span class="flex items-center gap-1.5"
					><i class="inline-block h-0.5 w-5" style="background:var(--series-1)"></i>V_eff(r) for this L</span
				>
				<span class="flex items-center gap-1.5"
					><i class="inline-block h-0.5 w-5" style="background:var(--series-2)"></i>E²: the energy of this orbit</span
				>
				<span class="flex items-center gap-1.5"
					><i class="inline-block h-2 w-2 rounded-full" style="background:var(--series-1)"></i>the particle (the drop line is ṙ²)</span
				>
			{/if}
		</div>

		<div class="mt-4 flex flex-wrap gap-3">
			<button class="btn btn-primary" disabled={!ready} onclick={() => (running ? sim.pause() : sim.play())}>
				{running ? 'Pause' : finished ? 'Run again' : 'Launch'}
			</button>
			<button class="btn" disabled={!ready} onclick={() => sim.reset()}>Reset</button>
			<button class="btn" onclick={sim.copyLink}>{copied ? 'Link copied' : 'Copy share link'}</button>
		</div>

		<p class="mt-3 text-sm" aria-live="polite">
			{#if failed}
				<span class="text-hot">The integrator could not continue.</span> Loosen the tolerance or choose a smaller step.
			{:else if plunged}
				<strong class="text-hot">Plunged.</strong> The particle reached the horizon at proper time τ = {fmt(readouts[R.horizonTau], 2)} M
				after {fmt(turns, 2)} laps. A far-away observer would never see it cross: the coordinate time t only grows
				without limit.
			{:else if escaped}
				<strong>Escaped.</strong> The particle is moving outward on an unbound path.
			{:else if finished}
				<strong>Stayed in orbit</strong> for the whole run ({fmt(turns, 2)} laps).
			{:else}
				{running ? 'Orbiting…' : 'Ready. Press Launch.'}
			{/if}
		</p>

		<dl class="mt-3 grid grid-cols-2 gap-3 sm:grid-cols-4" aria-live="polite">
			{#each [['proper time τ', `${fmt(readouts[R.tau], 1)} M`], ['distance r', `${fmt(readouts[R.r], 3)} M`], ['laps', fmt(turns, 2)], ['far-away time t', plunged ? 'grows without limit' : `${fmt(readouts[R.t], 1)} M`]] as [label, value] (label)}
				<div class="panel px-3 py-2.5">
					<dt class="label">{label}</dt>
					<dd class="readout text-lg">{value}</dd>
				</div>
			{/each}
		</dl>

		<div class="panel mt-3 p-4">
			<h2 class="text-sm font-semibold">Does the orbit close?</h2>
			{#if stable}
				<dl class="mt-2 grid grid-cols-2 gap-x-6 gap-y-2 text-sm sm:grid-cols-4">
					{#each [['Advance per lap, exact', `${fmt(readouts[R.advExact], 5)} rad`, degrees(readouts[R.advExact])], ['Advance, measured', `${fmt(readouts[R.advMeasured], 5)} rad`, readouts[R.periCount] < 2 ? 'needs two laps' : degrees(readouts[R.advMeasured])], ['Weak-field 6πM/p', `${fmt(weak, 5)} rad`, degrees(weak)], ['Newtonian advance', '0 rad', 'closed ellipse']] as [label, value, note] (label)}
						<div>
							<dt class="label">{label}</dt>
							<dd class="readout">{value}</dd>
							<dd class="text-xs text-muted">{note}</dd>
						</div>
					{/each}
				</dl>
				<p class="mt-2 text-xs text-muted">
					Every lap the near point (periapsis) of the relativistic orbit moves on by the advance. The exact value comes from an
					elliptic integral; the measured one from successive minima of r in the simulation. A Newtonian orbit repeats the same
					ellipse.
				</p>
			{:else}
				<p class="mt-2 text-sm text-muted">
					{plunged
						? 'This orbit is not a stable ellipse: it ends in the black hole, so there is no advance to measure.'
						: 'This is a circle or an unbound path, so it has no turning near point to follow. Launch slower or faster than circular to get an ellipse.'}
				</p>
			{/if}
		</div>

		<div class="panel mt-3 p-4">
			<h2 class="text-sm font-semibold">Is the simulation honest?</h2>
			<dl class="mt-2 grid grid-cols-2 gap-x-6 gap-y-2 text-sm sm:grid-cols-4">
				{#each [['Energy drift', percent(readouts[R.energyDrift]), 'text-hot'], ['Angular momentum', 'exact input', ''], ['Method', useRk4 ? `RK4, step ${fmt(readouts[R.dt], 4)} M` : `Dormand–Prince, rtol ${params.tol.toExponential(0)}`, ''], ['Launch speed (hovering observer)', `${fmt(readouts[R.speed], 4)} c`, '']] as [label, value, tone] (label)}
					<div>
						<dt class="label">{label}</dt>
						<dd class="readout {tone}">{value}</dd>
					</div>
				{/each}
			</dl>
			<p class="mt-2 text-xs text-muted">
				Energy and angular momentum per unit mass are conserved. The angular momentum is a fixed input of the equations; the energy
				is recovered from the radial equation at every step, so its drift is the integrator's error. Try RK4 with a big step near
				the hole.
			</p>
		</div>

		<div class="panel mt-3 p-4">
			<h2 class="text-sm font-semibold">About this orbit</h2>
			<dl class="mt-2 grid grid-cols-2 gap-x-6 gap-y-2 text-sm sm:grid-cols-4">
				{#each [['Energy E', fmt(readouts[R.energy], 5)], ['Angular momentum L', `${fmt(readouts[R.l], 4)} M`], ['Semi-latus rectum p', Number.isFinite(p) ? `${fmt(p, 3)} M` : '—'], ['Eccentricity e', fmt(readouts[R.ecc], 4)], ['Near point', Number.isFinite(readouts[R.rPeri]) ? `${fmt(readouts[R.rPeri], 3)} M` : '—'], ['Far point', Number.isFinite(readouts[R.rApo]) ? `${fmt(readouts[R.rApo], 3)} M` : '—'], ['Newtonian distance', readouts[R.newtonDead] === 1 ? 'reached the centre' : showNewton ? `${fmt(readouts[R.newtonR], 3)} M` : 'hidden'], ['Near points passed', fmt(readouts[R.periCount], 0)]] as [label, value] (label)}
					<div>
						<dt class="label">{label}</dt>
						<dd class="readout">{value}</dd>
					</div>
				{/each}
			</dl>
		</div>

		<article class="mt-6 max-w-prose space-y-3 text-sm leading-relaxed">
			{#if mode === 'learn'}
				<p>
					Near a planet, Newton's gravity gives closed ellipses: a planet repeats the same loop forever. Near a black hole, Einstein's
					gravity adds one more pull that grows very quickly at short range. The result is an ellipse that <strong>does not
					close</strong>: its near point creeps forward every lap, drawing a rosette. This is the same effect that moves Mercury's
					orbit by 43 arcseconds a century, and here it is large enough to see.
				</p>
				<p>
					Distances are in units of the black hole's mass <em>M</em> (so the horizon is at 2). Closer than 6 there is no stable
					circular orbit: a particle that is slightly too slow does not settle into a smaller circle, it
					<strong>plunges</strong>. At 3 even light can circle, and at 2 nothing comes back.
				</p>
				<p>
					Two clocks run here. The particle's own clock, its <strong>proper time</strong> τ, reaches the horizon in a finite time.
					A far-away observer's clock <em>t</em> keeps growing: to them the particle slows down and never quite arrives.
				</p>
				<p>
					Switch the plot to the <strong>effective potential</strong> to see why. The particle can only be where the curve is below
					the energy line. A bump in the curve is a barrier; a particle with too little energy bounces off it, and one with too much
					goes over and falls in. Newton's version of the curve has no bump at all.
				</p>
				<LabLessons href="/lab/blackhole-orbits" />
			{:else}
				<p>
					Units are G = c = 1, with lengths and times in units of the mass <em>M</em>. The particle moves in the equatorial plane. Its
					energy <em>E</em> and angular momentum <em>L</em> (per unit mass) are conserved, and its own proper time τ is the clock:
				</p>
				<div>{@html eq.clocks}</div>
				<p>The radial motion is a particle in an effective potential, as in Newtonian orbits, with an extra shape from relativity:</p>
				<div>{@html eq.radial}</div>
				<p>The simulation integrates the second-order form, so a turning point needs no special care. The last term is new:</p>
				<div>{@html eq.accel}</div>
				<p>The Newtonian orbit in the comparison obeys the same equation without the −3ML²/r⁴ term and with t in place of τ:</p>
				<div>{@html eq.newton}</div>
				<p>Circular orbits sit at the bottom of the potential, and exist for <em>r</em> &gt; 3<em>M</em>:</p>
				<div>{@html eq.circular}</div>
				<p>The special radii:</p>
				<div>{@html eq.radii}</div>
				<p>
					A circular orbit takes the same coordinate time as in Newton's law, but less time on the particle's own clock (valid for
					<em>r</em> &gt; 3<em>M</em>):
				</p>
				<div>{@html eq.periods}</div>
				<p>
					An orbit with turning points <em>p</em>/(1 ± <em>e</em>) has these <em>E</em> and <em>L</em>, with semi-latus rectum
					<em>p</em> and eccentricity <em>e</em>:
				</p>
				<div>{@html eq.pe}</div>
				<p>
					Its periapsis advances every lap by an exact amount. With <em>u</em> = 1/<em>r</em> at the turning points and the third root
					of the radial equation,
				</p>
				<div>{@html eq.roots}</div>
				<div>{@html eq.precession}</div>
				<p>
					where <em>K</em> is the complete elliptic integral of the first kind. Far from the hole it reduces to the weak-field result
					(for Mercury about 43″ a century):
				</p>
				<div>{@html eq.weak}</div>
				<p>A particle dropped from rest at <em>r</em>₀ falls along a cycloid:</p>
				<div>{@html eq.infall}</div>
				<p class="text-muted">
					Solver: Rust compiled to WebAssembly in a Web Worker, with adaptive Dormand–Prince 5(4) or fixed-step RK4. The run stops at
					r = 2M(1 + 10⁻⁶): the coordinate time diverges at the horizon. Closed forms, conservation, the measured advance against
					the exact formula, the stability of orbits either side of 6M, the zoom-whirl at 4M and the radial infall are checked by
					<code>cargo test</code>.
				</p>
			{/if}
		</article>
	</section>

	<aside class="space-y-5">
		<PresetPicker presets={PRESETS} onapply={sim.applyPreset} active={sim.activePreset} />

		<div class="panel p-4">
			<h2 class="mb-3 text-sm font-semibold">Parameters</h2>
			<ParamPanel specs={SPECS} values={params} onchange={sim.onParam} />
		</div>

		<div class="panel p-4">
			<h2 class="text-sm font-semibold">Predict</h2>
			<fieldset class="mt-2">
				<legend class="text-xs text-muted">Before launching: will this orbit plunge into the black hole?</legend>
				<div class="mt-2 flex gap-4 text-sm">
					{#each [['plunge', 'It plunges'], ['stay', 'It stays out']] as [value, label] (value)}
						<label class="flex items-center gap-1.5">
							<input type="radio" name="prediction" {value} bind:group={prediction} class="accent-[var(--accent)]" />
							{label}
						</label>
					{/each}
				</div>
			</fieldset>
			{#if resultKnown && prediction}
				<p class="mt-3 text-sm" aria-live="polite">
					{#if prediction === outcome}
						<strong>Right.</strong>
					{:else}
						<strong>Not this time.</strong>
					{/if}
					{plunged
						? 'The particle plunged into the horizon.'
						: escaped
							? 'The particle escaped (it did not plunge).'
							: 'The particle stayed in orbit for the whole run.'}
				</p>
			{/if}
		</div>
	</aside>
</div>
