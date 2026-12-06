import katex from 'katex';
import type { PageServerLoad } from './$types';

// Runs only at build time (prerender): KaTeX never ships to the browser,
// the page receives ready-made HTML for each equation.
const tex = (s: string, displayMode = false) => katex.renderToString(s, { displayMode, throwOnError: true });

export const load: PageServerLoad = () => ({
	eq: {
		clocks: tex(String.raw`\frac{dt}{d\tau} = \frac{E}{1 - 2M/r}, \qquad \frac{d\varphi}{d\tau} = \frac{L}{r^2}`, true),
		radial: tex(
			String.raw`\left(\frac{dr}{d\tau}\right)^2 = E^2 - V_\text{eff}(r), \qquad V_\text{eff}(r) = \Bigl(1 - \frac{2M}{r}\Bigr)\Bigl(1 + \frac{L^2}{r^2}\Bigr)`,
			true
		),
		accel: tex(String.raw`\frac{d^2 r}{d\tau^2} = -\frac{M}{r^2} + \frac{L^2}{r^3} - \frac{3ML^2}{r^4}`, true),
		newton: tex(String.raw`\frac{d^2 r}{dt^2} = -\frac{M}{r^2} + \frac{L^2}{r^3}`, true),
		circular: tex(
			String.raw`L_\text{c} = \sqrt{\frac{M r^2}{r - 3M}}, \qquad E_\text{c} = \frac{1 - 2M/r}{\sqrt{1 - 3M/r}} \qquad (r > 3M)`,
			true
		),
		radii: tex(
			String.raw`r_\text{horizon} = 2M, \quad r_\text{photon} = 3M, \quad r_\text{bound} = 4M, \quad r_\text{ISCO} = 6M`,
			true
		),
		periods: tex(String.raw`T_t = 2\pi\sqrt{\frac{r^3}{M}}, \qquad T_\tau = T_t\sqrt{1 - \frac{3M}{r}}`, true),
		precession: tex(
			String.raw`\Delta\varphi = \frac{4K(k^2)}{\sqrt{2M(u_3 - u_1)}} - 2\pi, \qquad k^2 = \frac{u_2 - u_1}{u_3 - u_1}`,
			true
		),
		roots: tex(
			String.raw`u_1 = \frac{1 - e}{p}, \quad u_2 = \frac{1 + e}{p}, \quad u_3 = \frac{1}{2M} - u_1 - u_2`,
			true
		),
		weak: tex(String.raw`\Delta\varphi \approx \frac{6\pi M}{p} \qquad (p \gg M)`, true),
		infall: tex(
			String.raw`r = \tfrac{r_0}{2}(1 + \cos\eta), \quad \tau = \sqrt{\frac{r_0^3}{8M}}\,(\eta + \sin\eta), \quad \tau_{r=0} = \pi\sqrt{\frac{r_0^3}{8M}}`,
			true
		),
		pe: tex(
			String.raw`L^2 = \frac{M p^2}{p - 3M - Me^2}, \qquad E^2 = \frac{(p - 2M)^2 - 4M^2 e^2}{p\,(p - 3M - Me^2)}`,
			true
		)
	}
});
