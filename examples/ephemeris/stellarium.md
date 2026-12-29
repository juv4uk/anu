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
