---
name: anu-physics
description: Compute in Anu the motion of the Sun, planets and Moon, exact time with leap seconds, and places in the sky. Use for lib/gravity.anu, lib/time.anu, lib/si.anu and examples/physics.
---

# Gravity, time and the sky

All in integers: the same bits on every computer.

## Exact time

A `Time` is TAI seconds since 1.1.1970 and attoseconds. UTC has leap seconds; TT is for ephemerides.

```anu
mod time;
use crate::time::Utc;
use crate::time::from_utc;
use crate::time::terrestrial;

fn main() {
    let utc = Utc { year: 2000i64, month: 1i64, day: 1i64, hour: 12i64, minute: 0i64, second: 0i64, atto: 0i64 };
    let t = from_utc(&utc);
    let tt = terrestrial(&t);
    println!("{}.{} {}", tt.seconds, tt.atto, t.seconds);
}
```
```prints
946728064.184000000000000000 946728032
```

`now()` is this moment by the computer's clock, as right as that clock is.

## Gravity

`mod gravity;` holds up to 16 bodies. You choose the unit of length and the step.

- GM in length^3 / step^2; places and speeds in millionths of a unit (speed per step).
- `x_of` and `seen` give whole units. `seen` wants light in whole units per step, as `relativity` does.
- `grain(&mut s, 256i64)` before the first body when the step is short.
- `oblate` for the flattening of the Earth, `relativity` for the Moon. Without them the Moon drifts
  minutes of arc in a century.
- `back` undoes `step` to the last bit; total momentum never changes.

## Programs to start from

| File | What it shows |
|---|---|
| `examples/physics/orbit.anu`, `earth.anu` | the smallest uses |
| `examples/physics/century.anu` | a hundred years, held against JPL Horizons |
| `examples/physics/sky_now.anu` | where everything is at a UTC moment |

## Do not trust a result you did not hold against the sky

Compare with [JPL Horizons](https://ssd.jpl.nasa.gov/horizons/) and write in the file's header the date,
the difference and what the model lacks. `examples/zdohad/wander-check.sh` does it for `century.anu`.
