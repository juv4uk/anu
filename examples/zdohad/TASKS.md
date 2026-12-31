# Zdohad: what is not done

Written on 2026-12-31, for whoever takes it next. Read [README.md](README.md) first. Each task can be done alone unless it says what it waits for. Take one, say so in the group with the names of the files, and tick it here with the commit.

## First: close the circle

- [x] **1. One way in.** *Done 2026-12-31 for a photograph and a film: `one.sh`, `say.anu`; a film of 230 planted nights gives the same lines as `year.sh`, byte for byte. The series of `zdohad.sh` and the camera of `live.sh` do not go through it yet.* A script `one.sh` that takes a photograph, or a film with its `view`, and goes through all the questions: `gaze`, then `wander` and `expect` with `cloud`, then `next` and `streak` for films, then `why`. It prints lines of `sight`, and at the end a short text for a person: where it looked, what it knew, what does not fit.
  *Done when* the photograph exam of `gaze-check.sh` and the year of `year.sh` both go through it and give what they give today.
- [x] **2. The planets in `expect`.** *Done 2026-12-31 in `one.sh`: `expect` hands on its lights, `wander` names them, `one-check.sh` is the exam.* `expect.anu` does not know the bodies of `wander.anu`, so Jupiter in a photograph is a "flash". Let it take the `body` lines, with the place of the eye from `stand.anu`.
  *Done when* on drawn photographs with planets none of them is a flash, and a body that was removed is `missing`.
- [x] **3. The net learns only the rest.** *[APHYNITY](https://arxiv.org/abs/2010.04456) did this with physics and a net: the net is kept as small as it can be, and the law it was joined with came out more exact, 2.33 % off instead of 6.39 %. Write down too how loud the net is at each place: there the expert knows least.* Second half of step 4 of the plan. What the law and the names foretell goes into the foretelling of `next.anu` before the net does; places with a named cause do not teach it.
  *Waits for* 1 and 2. *Done when* `year.sh`, on years nobody has seen, finds at least as many planted events with fewer false ones.
  *Done 2026-12-31.* The turning of the Earth goes into the foretelling before the net does (`LAW` in `next.anu`), and one wonder no longer teaches a place that wonders are usual there. Four years nobody had seen, seeds 41 to 44, 340 planted events, before and after: right 309 and 317, wrong 2 and 2, invented names 33 and 8, honest false alarms 11 and 12. One year with every part left out in turn: `net without law` 77 of 85 with 12 invented names, the whole 79 with 1. `next 3` says how loud the net is at each of 144 places. Not done: a place whose cause was named still teaches the net. The circuit for the board in `fpga-lisp` is without the law yet.
- [ ] **4. One memory.** The sphere in `next.anu` works only for the old view, a camera that looks straight up. Teach it the view with `focus`, through `place.anu`, so that two photographs with different lenses meet at the same place.
  *Done when* a flash planted in one photograph is recognised in another taken with another scale and turn.
- [ ] **5. Trust is counted.** *Every photograph is an exam for nothing: the stars and planets that must be there and were not seen say how much is missed at each brightness. [ZTF](https://arxiv.org/pdf/1902.01936) counts so with known asteroids.* For every part and every kind of event: how often it was right. `where.anu` already does so for itself. `why.anu` then says how sure it is.
  *Done when* the counts of a year foretell the share of right answers in the next one.

## Then: make it exact

- [ ] **17. The thick of the Milky Way.** `expect.anu` called 22 lights new in one photograph of Carina, and hidden stars are missed there: seeds 21 and 22 of `expect-check.sh` fail. Clumps of faint stars and nebulae pass for lights. `gaze.anu` did not recognise 1 of 16 skies of `one-check.sh`, seed 10, for the same reason, and said so.
- [ ] **18. Two causes.** `why.anu` takes the first cause that fits. When a planet and a cluster both fit, it should say both and be less sure, as [BEARS](https://arxiv.org/pdf/2402.12240) does with several readings that all obey the rules.

- [ ] **6. The air bends light.** Photographs close to the horizon need refraction in `place.anu` or `gaze.anu`; `shells.anu` already has the formula. Aberration, up to 20 seconds of arc, is not counted either.
- [ ] **7. Errors that are known.** Let `wander.anu` carry the bound of its own error with `lib/real.anu` or `lib/measured.anu`, and add it to `body` lines. Today the errors are only measured against Horizons: the Moon 23 seconds of arc in 2026.
- [x] **8. Stars that change.** *Done 2026-12-31: `variable_stars.anu` lists χ Cygni and R Hydrae by AAVSO VSX HIPs; `expect.anu` reports them as `restless`, and `say.anu` names them separately.* `expect.anu` reports variable stars as news: it was right about chi Cygni and R Hydrae, but nobody told it that they vary. Give it a list of variable stars and a word for them.
- [ ] **9. Seams of a film.** 27 false new stars at the places where two films were joined, and 82 false particles, in the hundred years over Hawaii. Find the cause in `next.anu` and `why.anu`.
- [x] **10. `scale.ану` on a new place.** *Done 2026-12-31: the NGC 4258 field at RA 184.7500°, Dec 47.3100° was tested with four HST/Pan-STARRS images at unchanged `LIMIT=40`; same-survey pairs matched, but no HST-to-ground pair was found. `scale.ану` remains unchanged; see `scale-holdout-2026-12-31.md`.* Its limit of 40 was chosen after seeing the four places it was tried on. Try it on a fifth without touching it. It also cannot get from Hubble to the telescopes on the ground in M51.

## Then: more sky

- [ ] **11. The near shells.** Nebulae, clusters and the Milky Way are not on the shells of `shells.anu`; `cloud.anu` has the clusters and nebulae already. *Waits for* the word of the owner.
- [ ] **12. What is here?** One question, a place on the sphere, and one answer from all shells: `names`, `cloud`, `band`, `far`. Each has its own data today and nothing asks them together.
- [ ] **13. Wide things in many kinds of light.** `band.anu` joins points; remnants of supernovae and galaxies are wider than its circle.
- [ ] **14. Another text for `omens.anu`.** Only a new file of lines is needed. Write the omens down before looking at the answer.

## For the machine

- [ ] **15. Sixteen overlapping pieces on the FPGA.** The circuit runs `eye.anu` on one row at a time. The design stands in `zdohad/` of the repository `fpga-lisp`; the answers must stay equal to `next.anu` bit for bit.
- [ ] **16. One finder of stars.** `find.anu`, `points.anu` and others look for bright points each in its own way. Keep the best by exam, give the rest its module.

## Waits for a person

- The first night with a real camera: no photograph of the owner has gone through `gaze.anu` yet.
- Step 6, looking again: a program that turns a camera or a mount is not begun, and it must never point one at the Sun.
