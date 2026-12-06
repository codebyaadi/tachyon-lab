---
title: Scattering and quantum tunnelling
summary: A wave that meets a sudden change in potential splits into a reflected part and a transmitted part. That splits a particle with enough energy as well as one without, and the part that gets through a barrier it cannot climb falls off exponentially with thickness.
level: intermediate
minutes: 15
prerequisites: [quantum/schrodinger-equation]
sim: /lab/wave
status: draft
predict:
  type: choice
  prompt: A wave packet with energy 2 meets a step up of height 1.2, well below its energy. A ball with that energy would always roll over. What does the quantum packet do?
  options: [All of it passes over, Most passes and a little reflects, All of it reflects]
  answer: Most passes and a little reflects
  reveal: A wave reflects wherever its wavelength changes suddenly, as light does at the surface of glass. Over the step the wave number drops from 2 to about 1.27, and that mismatch sends back about 5% of the probability. The other 95% passes.
questions:
  - id: q1
    type: numeric
    prompt: A wave with k = 3 meets a step of height 2 (ħ = m = 1, so E = ½k²). What is the probability that it is transmitted?
    answer: 0.98
    tolerance: 0.005
    solution: The wave number on the step is k′ = √(k² − 2V₀) = √(9 − 4) = 2.236. Then T = 4kk′/(k + k′)² = 4 × 3 × 2.236 / (5.236)² = 26.83 / 27.42 ≈ 0.979, so about 0.98. Only 2% reflects.
  - id: q2
    type: numeric
    prompt: A wave has E = 0.5 and meets a barrier of height V₀ = 1.0. What is the decay constant κ in the barrier (ħ = m = 1)?
    answer: 1
    tolerance: 0.01
    unit: 1/length
    solution: κ = √(2(V₀ − E)) = √(2 × 0.5) = 1.
  - id: q3
    type: numeric
    prompt: For that barrier (κ = 1), by what factor does the transmission fall when the barrier is made 1 unit thicker?
    answer: 0.135
    tolerance: 0.005
    solution: The transmission goes like e^(−2κa), so adding 1 to a multiplies it by e^(−2κ) = e^(−2) ≈ 0.135.
  - id: q4
    type: explain
    prompt: A packet is sent at a barrier. Why does the transmitted share differ from the plane-wave value T(k₀)?
    model: A packet is not one wave number but a spread of them, with width 1/(2σ) for a packet of width σ. Each component passes with its own T(k), and the transmitted share is the average of T over the spread. Since T climbs steeply with k, the average differs from T at the centre, especially for a narrow packet.
---

## The big picture

When a wave meets a sudden change in the potential, it splits: part is **reflected** and part is **transmitted**. This happens even when classical physics says the particle should always pass, and part of the wave gets through even when classical physics says it cannot. By the end you will be able to compute both parts for a step and for a barrier, and explain why tunnelling drops off exponentially with thickness.

## Build the intuition

Shake a rope that changes from thin to thick, or shine light on a window. In both cases some of the wave bounces back, because the wave behaves differently on the two sides of the boundary. A quantum particle is a wave too, and its wavelength depends on the energy it has to spare, $E - V$. A step in the potential is a step in wavelength, and it reflects.

If the barrier is higher than the energy, the wave cannot oscillate inside. It dies away smoothly instead, like a sound fading behind a wall. A thin wall lets some sound through, and a thin barrier lets some wave through. The part of the packet that ends up on the far side is the probability of finding the particle there. The particle has not climbed anything: the average energy stays the same.

## The math

Use units where $\hbar = m = 1$, as the lab does. A wave $e^{ikx}$ has wave number $k$ (radians per unit length), speed $k$ and energy $E = \tfrac12k^2$. The Schrödinger equation for constant energy is $-\tfrac12\psi'' + V\psi = E\psi$, so in a region of constant $V$:

- if $E > V$, $\psi'' = -k'^2\psi$ with $k' = \sqrt{2(E - V)}$, giving waves $e^{\pm ik'x}$;
- if $E < V$, $\psi'' = \kappa^2\psi$ with $\kappa = \sqrt{2(V - E)}$, giving $e^{\pm\kappa x}$.

At a sudden jump in $V$, $\psi''$ is finite, so $\psi$ and $\psi'$ are continuous: integrating $\psi''$ across a thin jump gives no jump in $\psi'$.

**A step** ($V = 0$ for $x < 0$, $V = V_0$ for $x > 0$, with $E > V_0$). Send in $e^{ikx}$ from the left. Then $\psi = e^{ikx} + r\,e^{-ikx}$ for $x < 0$ and $\psi = t\,e^{ik'x}$ for $x > 0$. Continuity of $\psi$ gives $1 + r = t$. Continuity of $\psi'$ gives $k(1 - r) = k't$. Solving,

$$r = \frac{k - k'}{k + k'}, \qquad t = \frac{2k}{k + k'}$$

Probability flows at density times speed. Incident and reflected waves both have speed $k$, and the transmitted wave has speed $k'$, so

$$R = |r|^2 = \left(\frac{k - k'}{k + k'}\right)^2, \qquad T = \frac{k'}{k}|t|^2 = \frac{4kk'}{(k + k')^2}$$

and $R + T = \dfrac{(k - k')^2 + 4kk'}{(k + k')^2} = 1$. No probability is lost. If $E < V_0$ then $k'$ is replaced by $i\kappa$, $|r| = 1$, and everything reflects, after the wave has leaked in as $e^{-\kappa x}$.

**A barrier** of width $a$ and height $V_0 > E$. Inside, the wave is a mix of $e^{-\kappa x}$ and $e^{+\kappa x}$. Matching $\psi$ and $\psi'$ at both edges gives four equations, and solving them gives

$$T = \frac{1}{1 + \dfrac{V_0^2\sinh^2(\kappa a)}{4E(V_0 - E)}}, \qquad R = 1 - T$$

For a thick barrier, $\kappa a \gg 1$ and $\sinh^2(\kappa a) \approx \tfrac14 e^{2\kappa a}$, so

$$T \approx \frac{16E(V_0 - E)}{V_0^2}\,e^{-2\kappa a}$$

<details>
<summary>Why does this step follow? Why $e^{-2\kappa a}$ and not $e^{-\kappa a}$</summary>

Across the barrier the wave's amplitude shrinks by about $e^{-\kappa a}$. Probability is the amplitude squared, so it shrinks by the square of that, $e^{-2\kappa a}$. Each extra unit of width multiplies $T$ by $e^{-2\kappa}$.

</details>

**A packet is not a single wave.** A Gaussian packet of width $\sigma$ has a spread of wave numbers of width $1/(2\sigma)$, and each part passes with its own $T(k)$. The transmitted share of the packet is the average of $T(k)$ over that spread. When $T$ changes quickly with $k$, the average differs from the single-wave value, and a narrower packet (wider spread) differs more.

## Worked example

**A step**, $k = 2$, $V_0 = 1.2$ (energy $2$). Then $k' = \sqrt{4 - 2.4} = 1.265$, so $T = 4 \times 2 \times 1.265 / (3.265)^2 = 0.949$ and $R = (0.735/3.265)^2 = 0.051$. They add to 1.

**A thick barrier**, $k = 1$ ($E = 0.5$), $V_0 = 0.8$, $a = 4$. Then $\kappa = \sqrt{2 \times 0.3} = 0.775$ and $2\kappa a = 6.20$, so $T \approx \dfrac{16 \times 0.5 \times 0.3}{0.64}e^{-6.20} = 3.75 \times 0.00203 = 0.0076$.

**Check.** The full formula with $\sinh$ gives $0.00761$. Cut the width to $a = 2$ and the formula gives $0.157$, which is 21 times larger for half the thickness.

## Try one yourself

A wave with $k = 1.2$ ($E = 0.72$) meets a barrier with $V_0 = 1$ and $a = 3$. Fill in the blanks, then open the answer.

- $\kappa = \sqrt{2(V_0 - E)} = \_\_\_$
- $2\kappa a = \_\_\_$
- $T \approx \dfrac{16E(V_0 - E)}{V_0^2}\,e^{-2\kappa a} = \_\_\_$

<details>
<summary>Answer and full solution</summary>

$\kappa = \sqrt{0.56} = 0.748$.

$2\kappa a = 2 \times 0.748 \times 3 = 4.49$.

$T \approx 3.226 \times e^{-4.49} = 3.226 \times 0.0112 = 0.036$. The exact formula gives $0.0357$.

</details>

## Common mistakes

- **Thinking the particle climbs the barrier or loses energy.** The average energy is unchanged. [See it in the lab](/lab/wave?preset=tunnelling).
- **Expecting a barrier twice as thick to pass half as much.** It is an exponential: here about 21 times less. [See it in the lab](/lab/wave?preset=thick-barrier).
- **Believing that more energy than the step means everything passes.** Part still reflects. [See it in the lab](/lab/wave?preset=step-partial-reflection).
- **Using the single-wave number for a narrow packet.** Its spread of wave numbers changes the answer. [See it in the lab](/lab/wave?preset=narrow-packet-barrier).

## Where this shows up in the lab

Open the [barrier](/lab/wave?preset=tunnelling) with $V_0 = 0.8$, width 2 and $k_0 = 1$, and press Run. The page shows a single-wave value of 0.150, because the lab snaps the width to whole grid cells (2.03), and the packet's transmitted share comes out near 0.156, the average over its spread. Try [a barrier twice as thick](/lab/wave?preset=thick-barrier) (on the grid it is 4.22 wide, a single wave would pass with probability 0.0054, and the packet's share reads 0.008, matching its average of 0.0082), a [narrower packet](/lab/wave?preset=narrow-packet-barrier) (σ = 2.5, about 18.5% passes against 15% for a single wave), a [step below the packet's energy](/lab/wave?preset=step-partial-reflection) and a [step above it](/lab/wave?preset=step-total-reflection).
