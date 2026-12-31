# Scale holdout: NGC 4258 — 2026-12-31

## Setup

`scale.ану` was run unchanged with `FIRST=1000` and the existing `LIMIT=40` on a field centered at RA `184.7500°`, Dec `47.3100°`. This is a fifth sky location, separate from SMACS 0723, COSMOS, the Hubble Ultra Deep Field, and M51.

Four 192×192 cutouts were obtained for the same center:

1. Hubble ACS/WFC F555W
2. Hubble ACS/WFC F814W
3. Pan-STARRS `i`
4. Pan-STARRS `g`

The Hubble cutouts came from [MAST HAPCut](https://mast.stsci.edu/hapcut/api/v0.1/astrocut/); their SCI/WHT FITS extensions report `0.04` arcsec/pixel. The ground-based cutouts came from the [Pan-STARRS image service](https://ps1images.stsci.edu/cgi-bin/ps1filenames.py) at its `0.25` arcsec/pixel skycell scale ([PS1 cutout documentation](https://ps1images.stsci.edu/ps1-moving-database-CADC.html)). Hubble's FITS rows were oriented north-up; valid SCI pixels were square-root normalized using the WHT coverage mask. Pan-STARRS JPEGs used `autoscale=99.5` and `asinh=1`, then the same grayscale normalization. Data was streamed from the services and not retained in the repository.

The WCS scale ratio from Hubble to Pan-STARRS is expected to be `0.25 / 0.04 = 6.25`, or `6250` in `scale.ану`'s thousandths convention.

## Result

```text
pair 1 2 998 0 14 25 60
pair 3 4 1000 0 17 25 84
point 1 1000 0 0
point 2 998 0 1
point 3 unknown
point 4 unknown
```

The same-survey controls matched at the expected scale: Hubble F555W/F814W at `998/1000`, and Pan-STARRS `i`/`g` at `1000/1000`. There was no cross-survey Hubble-to-Pan-STARRS pair at `LIMIT=40`, so points 3 and 4 remained unknown from the Hubble reference. No claim is made about the cause; crowding, image transfer, and the matcher remain possible factors.

The holdout was run without editing `scale.ану` or lowering its threshold. It records a fifth-place result, not a successful cross-telescope match. The known M51 limitation remains unresolved.

## Sources

- [MAST HAPCut API](https://mast.stsci.edu/hapcut)
- [Pan-STARRS cutout documentation](https://ps1images.stsci.edu/ps1-moving-database-CADC.html)
- [Pan-STARRS image cutout service](https://ps1images.stsci.edu/)
- [`scale.ану`](scale.ану)