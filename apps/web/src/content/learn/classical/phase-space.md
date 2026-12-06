---
title: 'Phase space: seeing the whole motion at once'
summary: Plot position across and velocity up, and a whole motion becomes one curve. Closed loops repeat, spirals lose energy, curves never cross, and the area they enclose tells you whether a simulation is honest.
level: intermediate
minutes: 14
prerequisites: [classical/simple-harmonic-motion, classical/damped-oscillations, classical/pendulum]
sim: /lab/oscillator
status: draft
predict:
  type: choice
  prompt: A mass swings on a frictionless spring. You plot its velocity (up) against its position (across) as it moves. What shape does the plot make?
  options: [A sine wave, A straight line, A closed loop like an ellipse]
  answer: A closed loop like an ellipse
  reveal: Position and velocity are both oscillations, but a quarter of a cycle apart. When the mass is far from the centre it is slow, and when it passes the centre it is fastest. Plotting one against the other joins these into a loop that repeats every swing, and for a spring it is an ellipse.
questions:
  - id: q1
    type: numeric
    prompt: A frictionless spring-mass has ω₀ = 3 rad/s and swings with amplitude 0.2 m. What is its greatest speed, the height of its phase-space ellipse?
    answer: 0.6
    tolerance: 0.01
    unit: m/s
    solution: The ellipse has semi-axes A and Aω₀. The speed is greatest at the centre, where it equals Aω₀ = 0.2 × 3 = 0.6 m/s.
  - id: q2
    type: numeric
    prompt: Euler's method is used on an oscillator with ω₀ = 5 rad/s and a step h = 0.02 s. By what factor does the energy grow in one step?
    answer: 1.01
    tolerance: 0.0005
    solution: Each Euler step multiplies the energy by 1 + ω₀²h² = 1 + (5 × 0.02)² = 1 + 0.01 = 1.01.
  - id: q3
    type: numeric
    prompt: A frictionless pendulum has ω₀ = 4 rad/s. On the separatrix, how fast is it moving when it passes θ = 60°?
    answer: 6.93
    tolerance: 0.02
    unit: rad/s
    solution: On the separatrix θ̇ = 2ω₀ cos(θ/2) = 8 × cos 30° = 8 × 0.866 = 6.93 rad/s.
  - id: q4
    type: choice
    prompt: Two different motions of the same frictionless oscillator are drawn in phase space. Can their curves cross?
    options: [Yes at a shared position, Yes at a shared speed, No never]
    answer: No never
    solution: A crossing would be one state with two different futures. The state (position and velocity) fixes the acceleration, so the future is unique and only one curve passes through each point.
  - id: q5
    type: explain
    prompt: Why does the curve of a damped oscillator spiral inwards, and what happens to the area of a cloud of starting states?
    model: Friction removes energy, so each swing is a little smaller than the one before, and the curve winds into the origin. The cloud of states is squeezed with it, so its area shrinks, by the factor e^(−2ζω₀t) for damping ratio ζ.
---

## The big picture

A graph of position against time shows one number moving along the clock. **Phase space** drops the clock and plots the state itself: position across, velocity up. The whole motion becomes one curve, and its shape tells you at a glance whether the motion repeats, dies away, or runs off. By the end you will be able to draw that curve from the energy and use its area to spot a dishonest simulation.

## Build the intuition

To predict a swinging mass you need two things: where it is, and how fast it is moving. Two masses at the same place but with different velocities have different futures. So the **state** is a pair $(x, v)$, a single point, and as time passes the point moves and traces a curve.

For a spring the point goes round and round a loop, clockwise: above the axis the velocity is positive, so the point drifts right, and below it the point drifts left. A bigger swing is a bigger loop. With friction each lap is smaller, so the curve spirals into the origin, where the mass is at rest in the middle.

Curves cannot cross. The state alone decides the acceleration, so from any point there is exactly one way to go on, and two different curves can never share a point. (A driven oscillator is the exception in two dimensions: the push changes with time, so the state alone is not enough.)

## The math

For a spring per unit mass, $\ddot x = -\omega_0^2 x$ with $\omega_0$ in rad/s, the motion is $x = A\cos\omega_0 t$, so $v = -A\omega_0\sin\omega_0 t$. Using $\cos^2 + \sin^2 = 1$:

$$\left(\frac{x}{A}\right)^2 + \left(\frac{v}{A\omega_0}\right)^2 = 1$$

This is an ellipse with semi-axes $A$ (metres) and $A\omega_0$ (m/s). It is also the energy: $E = \tfrac12 v^2 + \tfrac12\omega_0^2 x^2 = \tfrac12\omega_0^2A^2$ per unit mass. Phase-space curves are curves of constant energy.

**The pendulum.** With $\theta$ in place of $x$, the energy is $\tfrac12\dot\theta^2 + \omega_0^2(1 - \cos\theta)$. The curve that just reaches the top, $\theta = \pi$ with no speed left, has $E = 2\omega_0^2$, so $\dot\theta^2 = 2\omega_0^2(1 + \cos\theta) = 4\omega_0^2\cos^2(\theta/2)$ and

$$\dot\theta = \pm 2\omega_0\cos\frac{\theta}{2}$$

This is the **separatrix**. Inside it the curves are closed loops (swinging), and outside they run on without closing (spinning).

**Area.** Let $y = v/\omega_0$. Then the spring's motion is a point turning round a circle in the $(x, y)$ plane at rate $\omega_0$: a pure rotation. A cloud of starting states is turned as a whole and its area cannot change. This is **Liouville's theorem** for the frictionless spring: without friction, the area of any cloud of states is conserved, even as the cloud stretches and shears. With damping, the area of a small box changes at the fractional rate $\partial\dot x/\partial x + \partial\dot v/\partial v = 0 - 2\zeta\omega_0$ per second (where $\zeta$ is the damping ratio), so it shrinks like $e^{-2\zeta\omega_0 t}$.

<details>
<summary>Why does this step follow? Why the box area changes at the fractional rate $\partial\dot x/\partial x + \partial\dot v/\partial v$</summary>

A small box has width $\Delta x$ and height $\Delta v$. Its two sides in $x$ are moving at velocities $\dot x$ that differ by $(\partial\dot x/\partial x)\Delta x$, so the width grows at rate $(\partial\dot x/\partial x)\Delta x$. In the same way the height grows at rate $(\partial\dot v/\partial v)\Delta v$. The area $\Delta x\Delta v$ then changes at rate $(\partial\dot x/\partial x + \partial\dot v/\partial v)\Delta x\Delta v$, which is the result.

</details>

**Euler's method.** Euler steps with size $h$ (seconds) are $x' = x + hv$ and $v' = v - h\omega_0^2x$. In $(x, y)$ with $\epsilon = h\omega_0$ this is $x' = x + \epsilon y$, $y' = y - \epsilon x$, and

$$x'^2 + y'^2 = (1 + \epsilon^2)(x^2 + y^2)$$

So every step multiplies the energy, and the area, by $1 + \omega_0^2h^2$. The loop spirals outward. With semi-implicit Euler ($v'$ first, then $x' = x + hv'$) the area factor is exactly 1: the loop stays put.

## Worked example

Take $\omega_0 = 2\ \text{rad/s}$, starting at $x = 1\ \text{m}$ at rest.

- The ellipse has semi-axes $1\ \text{m}$ and $2\ \text{m/s}$, so its area is $\pi \times 1 \times 2 = 6.28\ \text{m}^2/\text{s}$.
- One lap takes $2\pi/\omega_0 = 3.14\ \text{s}$. At $t = \pi/4$ the angle is $\pi/2$, so $x = 0$ and $v = -2\ \text{m/s}$: the bottom of the ellipse.
- Energy per unit mass: $\tfrac12 \times 2^2 \times 1^2 = 2$.
- With Euler and $h = 0.1\ \text{s}$ the factor per step is $1 + 4 \times 0.01 = 1.04$, and after 100 steps (10 s) the energy is $1.04^{100} = 50.5$ times larger.

**Check.** Take one Euler step by hand from $(1, 0)$: $x' = 1$, $v' = 0 - 0.1 \times 4 \times 1 = -0.4$. The energy is $\tfrac12(0.4)^2 + \tfrac12 \times 4 \times 1 = 2.08 = 2 \times 1.04$.

## Try one yourself

A pendulum has $\omega_0 = 3\ \text{rad/s}$. Fill in the blanks, then open the answer.

- Separatrix energy $2\omega_0^2 = \_\_\_\ \text{rad}^2/\text{s}^2$
- Speed on the separatrix at $\theta = 0$: $2\omega_0 = \_\_\_\ \text{rad/s}$
- Speed on the separatrix at $\theta = 90^\circ$: $2\omega_0\cos 45^\circ = \_\_\_\ \text{rad/s}$

<details>
<summary>Answer and full solution</summary>

$2 \times 9 = 18$.

$2 \times 3 = 6\ \text{rad/s}$, the speed that just reaches the top.

$6 \times 0.7071 = 4.24\ \text{rad/s}$. As a check, the energy there is $\tfrac12 \times 18 + 9(1 - \cos 90^\circ) = 9 + 9 = 18$.

</details>

## Common mistakes

- **Reading the phase-space loop as the path in space.** The mass moves along a line. The loop is its state, not where it goes. [See it in the lab](/lab/oscillator?preset=phase-ellipse).
- **Calling a growing loop real physics.** A frictionless loop should not grow. That is Euler adding energy, not the spring. [See it in the lab](/lab/oscillator?preset=euler-energy-growth).
- **Thinking any large step ruins a simulation.** Semi-implicit Euler keeps the area at the same large step. [See it in the lab](/lab/oscillator?preset=semi-implicit-keeps-area).
- **Forgetting that friction shrinks the area.** A spiral is correct for a damped oscillator. [See it in the lab](/lab/oscillator?preset=damped-spiral).

## Where this shows up in the lab

Open the [oscillator lab in phase space](/lab/oscillator?preset=phase-ellipse): the state circles the ellipse above, 1 m wide and 2 m/s tall. Switch to [Euler with a large step](/lab/oscillator?preset=euler-energy-growth) and watch the loop widen, then to [semi-implicit Euler](/lab/oscillator?preset=semi-implicit-keeps-area), which stays bounded, and to [light damping](/lab/oscillator?preset=damped-spiral), which spirals in. In the [pendulum lab](/lab/pendulum?preset=near-separatrix), starting at 5° with 5.9 rad/s just below the critical 6 rad/s, the pendulum swings out to about 160° and crawls near the top. At [7 rad/s](/lab/pendulum?preset=spinning) it goes over the top.
