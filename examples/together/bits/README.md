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
- with [words.uk](words.uk) and [eye.uk](eye.uk) the same bits are a program in Ukrainian, and back from it come the same bits;
- [pipe.anu](../pipe.anu) reads the bits instead of the text ([bitsource.anu](bitsource.anu) in the place of `source.anu`)
  and makes the same circuit, byte for byte.

What it is not yet: the compiler still reads text. A name is one number wherever it is spelled the same, so a field and a
variable called alike cannot be renamed apart. Names from outside, such as `read_some`, need their letters to run on a
processor. The lengths of the signs are not final.
