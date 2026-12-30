# A program as bits

An experiment with one program, the eye of Zdohad ([eye.anu](../../zdohad/eye.anu)). The program is a row of signs in
bits; its words, its names and its look are only ways to show it.

| part | what it is | bytes |
|---|---|---:|
| text | `eye.anu` as people read it | 5320 |
| bits | the program: signs of 2 to 13 bits, a name is a number | 1033 |
| names | a line for each of 43 names | 194 |
| view | comments, and the gaps between words that the common rule does not give | 1080 |

`sh run.sh FOLDER` shows that

- from bits, names and view comes the same text, byte for byte;
- the program without comments and in one line has the same bits, a changed one has others;
- [pipe.anu](../pipe.anu) reads the bits instead of the text ([bitsource.anu](bitsource.anu) in the place of `source.anu`)
  and makes the same circuit, byte for byte.

What it is not yet: the compiler still reads text. A name is one number wherever it is spelled the same, so a field and a
variable called alike cannot be renamed apart. Names from outside, such as `read_some`, need their letters to run on a
processor. The lengths of the signs are not final.

## Measured

`sh bench/run.sh FOLDER PROGRAM.anu` reads one program in four forms and asks the same questions of it. Microseconds,
the median of five runs, each of 101 times, on an i5-6400 under Windows, 30.12.2026, built by Anu a95d64be;
the answers of all four are the same.

| form | eye.anu, bytes | read | plate.anu, bytes | read |
|---|---:|---:|---:|---:|
| text, cut into words | 5320 | 95 | 21991 | 456 |
| bits: signs of 2 to 13 bits by frequency | 1033 | 173 | 4769 | 754 |
| words of exact width, five trits in a byte | 1829 | 181 | 8691 | 922 |
| a whole byte for a sign | 1621 | 20 | 7354 | 90 |

- A whole byte for a sign is read 4 to 5 times faster than text and is 3 times shorter. Packed bits are the shortest
  and are read almost twice as slowly as text: they have to be unpacked first.
- Asking which word stands at a place is 16 to 26 % faster than of text in all three. Finding all places of a name does not differ
  beyond the scatter.
- The whole of `pipe.anu` on eye.anu takes 86 ms from text and from bits: reading is a thousandth of it. A program that
  Anu has compiled runs the same, whatever it was read from.
- Lengths by frequency are compression, not the form of a language. The trit form follows T5 of
  SENS: the width belongs to the word itself, and 2 only stands between words.
- Energy: `unknown`, this computer was not measured for it.
