# Positions from Stellarium, 1900 to 2026

`stellarium.ssc` writes the positions of the Sun, the Moon and seven planets every 5 days.
It has not been run yet.

1. Install Stellarium from <https://stellarium.org>.
2. Optional, more exact planets: put `linux_p1550p2650.440` (JPL DE440, 97.5 MB, from
   <https://ssd.jpl.nasa.gov/ftp/eph/planets/Linux/de440/>) into `%APPDATA%\Stellarium\ephem\`
   and switch DE440 on in the configuration window (F2). Without it Stellarium uses VSOP87.
3. Copy the script into `%APPDATA%\Stellarium\scripts\`.
4. In Stellarium: F12, "Scripts", choose "Anu ephemeris export", run. It takes about twenty minutes.
5. The result is in `%APPDATA%\Stellarium\`: the parts `anu-part-N.txt`, and `anu-ephemeris.txt`
   once all of them are written.

The numbers are a model computed by Stellarium, not observations. A relation found in them
may belong to the model.

## What the positions of 1900 to 2026 showed

Export of 29.12.2026 with DE440: 83502 lines. On 2000-01-02 the Sun, Mercury, Mars, Jupiter and
Saturn agreed with JPL Horizons to a thousandth of a degree, and so did the Moon seen from the
observer's place.

- `meetings.anu` counts the meetings of a planet with the Sun (input: Sun and one planet). For
  1900 to 1962 the mean synodic periods are 115.94 days (Mercury), 583.91 (Venus), 779.74 (Mars),
  398.86 (Jupiter) and 378.04 (Saturn), close to the published values.
- `relations.anu` looks for small fractions next to the ratios of the mean motions, in exact
  arithmetic. No pair scores below the limit 0.0008 set in advance: **nothing beyond chance**.
  62 years are too short for exact mean motions of the slow planets (Jupiter to Saturn scores
  0.10 here and 0.25 with the long-term JPL rates).
- `repeat.anu` finds, in 1900 to 1962 only, after how many years (at most 31) a planet returns,
  and tries that cycle on 1963 to 2026. Mean error in degrees, before and after:

| Planet | Years | 1900-1962 | 1963-2026 |
|---|---:|---:|---:|
| Mercury | 13 | 1.99 | 1.99 |
| Venus | 8 | 0.80 | 0.80 |
| Mars | 15 | 8.84 | 8.86 |
| Jupiter | 12 | 4.19 | 4.18 |
| Saturn | 29 | 5.31 | 5.42 |

The cycles hold, and they are long known. Nothing new was found. VSOP87 has not been compared.
