# Zdohad, the guesser

Zdohad looks at the sky and says what does not fit. It has two parts that never do each other's work:

- **the expert** knows laws, places and names: where the camera looks, which stars must be there, where the planets are;
- **the net**, very small, only notices: it foretells the next picture and is surprised by what comes out otherwise.

What the expert can explain is set aside. What nobody can explain is the find.

Everything lies on one **sphere** with the middle of the Earth in its centre. Parts do not call each other: each reads lines and writes lines, so a new part can be added without touching the rest.

## Try it in a minute

From the root of the repository, no network and no data needed:

```
cargo build --release
./target/release/anu build examples/zdohad/far.anu far.exe
echo "sight galaxy number 1 ra 150093333 dec 2273108 red 14440000" | ./far.exe
```

The answer says that this galaxy is now 33.86 billion light years away (`now`), that its light flew for 13.50 billion years (`flown`) and left when everything was 283 million years old (`age`).

With a photograph of the sky, 1152 x 768 bytes, `one.sh` goes the whole way and answers in sentences: where the camera looked, which planets it saw, what is not as it must be. The words stand in `say-uk.lines`; another language is another such file.

```
sh examples/zdohad/one.sh photo PROGRAMS SKY PHOTOGRAPH 36345 1 2026-12-30T22:15
```

The same answers stand on the sky itself inside of Stellarium, at a key: see [stellarium](stellarium/README.md).

## The one thing to know: a line

```
sight flash picture 12 ra 150093333 dec 2273108 strength 40 by next
```

First what was seen, then pairs of a word and a whole number. Degrees are in millionths. A part reads the words it knows, adds its own at the end and gives back all the rest. A line that begins with `view` says how the camera looks. All words stand at the top of [`sight.anu`](sight.anu).

## The circle

| Question | Programs | State |
|---|---|---|
| 1. Where do I look? | `gaze` `seek` `find` `points` `compare` `where` `stars` `solve` `scale` | works for one photograph |
| 2. What must be there? | `wander` `stand` `star` `expect` `cloud` `names` `shells` | works; in a photograph `one.sh` joins the planets with the stars |
| 3. I look | `fits` `themis` `crop` `colours` `plate` `picture` `fringe` | works |
| 4. What does not fit? | `drift` `next` `flow` `learn` `learn-gpu` `streak` `flash` `new` | works |
| 5. Why? | `why` `rest` `known` `guess` `band` `expert` | works for films |
| 6. Look again | | not begun |
| 7. Remember | the sphere inside `next`, the memory of `zdohad.sh` | two memories, not one |

`one.sh` is the one way in, for a photograph and for a film, and `say` turns the lines into sentences. The circle is not closed yet: `zdohad.sh` for a series of pictures and `live.sh` and `look.sh` for a camera still go their own ways. What is missing stands in [TASKS.md](TASKS.md).

## The rest of the programs

- **Shared modules:** `sight` the lines, `place` a photograph on the sphere and back, `stand` where the eye is, `depth` distance and age from redshift, `points`, `compare`.
- **The spheres:** `shells` what an eye sees by day and by night; `band` one thing in five kinds of light; `far` the galaxies of Webb and the oldest light behind them.
- **The old sky:** `almanac` the day of the Moon and the mansions; `omens` finds the years whose sky a text describes, the text being a file of its own, [`omens-mahabharata.lines`](omens-mahabharata.lines).
- **Made-up skies with a known truth, for exams:** `sky` `film` `plant` `year` `masks`.
- **For the circuit on the FPGA:** `eye`. **Watch over surveys:** `watch`. **Numbers against pi and the SI:** `constants-check`.
- **Early steps, kept:** `model` `sphere`.

## The law asks the eye

The net and the finders only notice; what is too weak they pass over. The expert may ask them to look again where it expects something: `expect` also hands on lights up to 1.25 magnitudes below its limit, marked `faint 1`, and only a body of `wander` standing at that very place may use them. Unasked they are no news. This is how perception and logic correct each other in [abductive learning](https://papers.nips.cc/paper_files/paper/2019/file/9c19a2aa1d84e04b0bd4bc888792bd1e-Paper.pdf).

## How a part proves itself

Every `X-check.sh PROGRAM.exe` holds a part against another source or a second count and ends with an error when it is off. `year.sh` is the great exam: a year with planted events, looked at by the whole and then without each part in turn. A part without which nothing gets worse is not needed.

`fast.sh` builds a program two or three times faster on Windows; the output is the same, byte for byte.

## Rules

Whole numbers and fractions, no floating point. Read the sources named at the top of a program before changing it. Data of others stay out of the repository unless their terms allow it: programs say where to fetch them. After a change that alters an answer, take pictures or years that nobody has seen for the exam.
