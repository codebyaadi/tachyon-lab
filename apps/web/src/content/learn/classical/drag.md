---
title: Drag and terminal velocity
summary: Air pushes back on anything moving through it. Slow things feel a push proportional to speed, fast things a push proportional to speed squared, and a falling object levels off at a terminal speed.
level: intermediate
minutes: 14
prerequisites: [classical/describing-motion, classical/projectile-motion]
sim: /lab/projectile
status: draft
predict:
  type: choice
  prompt: A ball is thrown straight up at 100 m/s and comes back down through the air. Compared with 100 m/s, how fast is it moving when it returns to the ground?
  options: [About 100 m/s, About 75 m/s, Under 40 m/s]
  answer: Under 40 m/s
  reveal: Air takes energy away on the way up and again on the way down. A ball with the drag of a baseball rises only about 164 m and comes back at about 37 m/s, because a long fall brings it close to its terminal speed of about 40 m/s, no matter how fast it started.
questions:
  - id: q1
    type: numeric
    prompt: A ball has quadratic drag c = 0.02 per metre. What is its terminal speed in free fall? (g = 9.81 m/s²)
    answer: 22.1
    tolerance: 0.1
    unit: m/s
    solution: At terminal speed gravity balances drag, g = c v², so v = √(g/c) = √(9.81/0.02) = √490.5 ≈ 22.1 m/s.
  - id: q2
    type: numeric
    prompt: A bead sinking in syrup has linear drag k = 4 per second. What is its terminal speed? (g = 9.81 m/s²)
    answer: 2.45
    tolerance: 0.01
    unit: m/s
    solution: Gravity balances drag when g = k v, so v = g/k = 9.81/4 ≈ 2.45 m/s.
  - id: q3
    type: choice
    prompt: A ball falls at one tenth of its terminal speed under quadratic drag. How does the drag compare with gravity?
    options: [One tenth of gravity, One hundredth of gravity, Equal to gravity]
    answer: One hundredth of gravity
    solution: The ratio of drag to gravity is c v² / g = (v / v_t)², since g = c v_t². At v = v_t/10 that is 1/100.
  - id: q4
    type: explain
    prompt: Why does a ball thrown from the ground never land farther than the drag-free range, whatever the drag?
    model: Drag always acts against the motion, so it only ever takes energy away from the ball and never adds any. With less energy than in the drag-free case the ball cannot go farther, so the parabola with no drag is the upper limit.
---

## The big picture

Air pushes back on anything that moves through it, and the faster the thing moves, the harder it pushes. This is why a baseball hit at 40 m/s at 40° lands at about 98 m instead of the 161 m the drag-free formulas give, and why a falling object stops speeding up. By the end you will be able to choose the right drag law, find a terminal speed, and say when the drag-free answer can be trusted.

## Build the intuition

Hold a hand out of a moving car. At walking pace you hardly feel it. At motorway speed the push is strong, and doubling the speed does far more than double it.

There are two regimes. A bead sinking in syrup drags the fluid along in smooth layers, and the push is proportional to its speed: **linear drag**. A ball in air shoves air aside and leaves a messy wake, and the push is proportional to the speed squared: **quadratic drag**. Which one applies is set by the **Reynolds number**, a ratio of how much the fluid's own inertia matters to how sticky it is. It grows with speed and size and falls with stickiness. Below about 1 (dust, tiny bubbles, anything slow in syrup) the stickiness wins and drag is linear. Above about 1,000 (balls, cars, people) inertia wins and drag is quadratic. In between, neither law is exact.

## The math

The lab uses forces per unit mass, so the mass is folded into two numbers. With $\vec v$ the velocity, the acceleration is

$$\vec a = -g\,\hat y - (k + c\,|\vec v|)\,\vec v$$

Here $k = b/m$ in $\text{s}^{-1}$ is the linear drag (from a force $b v$, with $m$ the mass in kg), and $c = \rho C_d A / (2m)$ in $\text{m}^{-1}$ is the quadratic drag. $\rho$ is the air density (kg/m³), $A$ the cross-section (m²), and $C_d$ a shape number with no units. The factor $|\vec v|\,\vec v$ has size $v^2$ and points against the motion.

Why $v^2$? In a time $\Delta t$ the object sweeps a volume $A v\,\Delta t$, holding air of mass $\rho A v\,\Delta t$, and gives it a speed of order $v$. That is a momentum $\rho A v^2\,\Delta t$, so the force is of order $\rho A v^2$.

**Terminal speed.** Falling straight down, the speed stops growing when the acceleration reaches zero:

$$g - k v_t = 0 \;\Rightarrow\; v_t = \frac{g}{k}$$

$$g - c v_t^2 = 0 \;\Rightarrow\; v_t = \sqrt{\frac{g}{c}}$$

In full-mass terms these are $mg/b$ and $\sqrt{mg/C}$ with $C = \rho C_d A/2$, the same results. Dividing the drag by gravity at speed $v$ gives $c v^2/g = (v/v_t)^2$. Drag is 1% of gravity at one tenth of terminal speed, and equal to it at $v_t$. So drag is negligible only when $v \ll v_t$.

**Approaching it, linear case.** Let $w = v_t - v$. Then $\dot w = -\dot v = -(g - k v) = -k w$, so $w = v_t e^{-kt}$ and $v = v_t(1 - e^{-kt})$. It covers 63% of the gap in the time $1/k$.

**Approaching it, quadratic case.** Use the distance fallen $s$ instead of time. Since $\dot v = v\,dv/ds$, we have $v\,dv/ds = g - c v^2$, which says $d(v^2)/ds = 2(g - c v^2)$. With $w = v_t^2 - v^2$ this is $dw/ds = -2c\,w$, so

$$v^2 = v_t^2\left(1 - e^{-2cs}\right)$$

<details>
<summary>Why does this step follow? Why $\dot v = v\,dv/ds$</summary>

By the chain rule, $\dfrac{dv}{dt} = \dfrac{dv}{ds}\dfrac{ds}{dt}$, and $ds/dt$ is the speed $v$. This lets us ask how speed depends on distance, which has a simple answer here, without ever solving for time.

</details>

**The bound.** The power drag takes from the ball per unit mass is $-(k + c|\vec v|)\,|\vec v|^2 \le 0$. Drag never adds energy, so a throw from the ground lands no farther than the drag-free range $R = v_0^2 \sin 2\theta / g$.

## Worked example

A baseball has $m = 0.145\ \text{kg}$, radius $0.0366\ \text{m}$ (so $A = 4.2\times10^{-3}\ \text{m}^2$), $C_d \approx 0.35$, and moves in air with $\rho = 1.2\ \text{kg/m}^3$.

- $c = \rho C_d A/(2m) = 1.2 \times 0.35 \times 0.0042 / 0.29 \approx 0.0061\ \text{m}^{-1}$, which is the lab's 0.006.
- Terminal speed: $v_t = \sqrt{9.81/0.006} = 40.4\ \text{m/s}$.
- Dropped from 100 m: $v^2 = 1635\,(1 - e^{-1.2}) = 1635 \times 0.699$, so $v = 33.8\ \text{m/s}$. With no drag it would be $\sqrt{2 \times 9.81 \times 100} = 44.3\ \text{m/s}$.

**Check.** A step-by-step numerical solution (RK4 with 1 ms steps) gives the same 33.80 m/s. And at 33.8 m/s the drag is $(33.8/40.4)^2 = 0.70$ of gravity, so the ball is still speeding up but slowly, which fits a speed just below $v_t$.

## Try one yourself

A bead has linear drag $k = 0.5\ \text{s}^{-1}$. Fill in the blanks, then open the answer.

- Terminal speed: $v_t = g/k = \_\_\_\ \text{m/s}$
- The time it takes to cover 63% of the way: $1/k = \_\_\_\ \text{s}$
- Speed after that time: $v_t(1 - e^{-1}) = \_\_\_\ \text{m/s}$

<details>
<summary>Answer and full solution</summary>

$v_t = 9.81/0.5 = 19.6\ \text{m/s}$.

$1/k = 2\ \text{s}$.

$v = 19.62 \times (1 - 0.3679) = 12.4\ \text{m/s}$.

</details>

## Common mistakes

- **Using the drag-free formulas for a fast ball.** At 40 m/s a baseball is already at its terminal speed, so drag at launch equals gravity. [See it in the lab](/lab/projectile?preset=real-ball-with-air).
- **Expecting a ball to come back as fast as it left.** The air takes energy on the way up and down. [See it in the lab](/lab/projectile?preset=thrown-straight-up).
- **Thinking terminal speed means the ball has stopped.** It means the forces balance, so the speed stays constant while the ball keeps falling.
- **Mixing up the two laws.** Doubling the speed doubles linear drag but quadruples quadratic drag, and $k$ is in $\text{s}^{-1}$ while $c$ is in $\text{m}^{-1}$. [See the linear case](/lab/projectile?preset=linear-drag).
- **Treating $c$ as a property of the air alone.** It contains the mass, so a heavier ball of the same size has a smaller $c$.

## Where this shows up in the lab

Open the [projectile lab with a real ball in air](/lab/projectile?preset=real-ball-with-air): 40 m/s at 40° with $c = 0.006$ lands at 97.5 m, and the drag-free parabola, drawn for comparison, reaches 160.6 m. Then [throw it straight up at 100 m/s](/lab/projectile?preset=thrown-straight-up) and compare the speed on its way back with the 100 m/s it left with. Finally, [switch to linear drag](/lab/projectile?preset=linear-drag), where an exact answer exists and is drawn: 25 m/s at 40° lands at 28.3 m. The next lesson, [Why we simulate](/learn/classical/numerical-integration), explains how the lab solves quadratic drag, which has no exact answer.
