# Zdohad inside Stellarium

Press a key in [Stellarium](https://stellarium.org) and Zdohad answers on the sky itself.

| Key | What it does |
|---|---|
| F8 | The sky now: which bodies stand above the horizon, which of them a bare eye sees, tithi, nakshatra and lagna. Then Zdohad watches the sky as a stream of pictures without an end: whatever goes its own way among the stars gets a circle, its speed, and, when the laws know it, its name |
| F9 | The newest photograph of the folder `photos` is laid on its place of the sky, and Zdohad says what is on it and what should not be |
| Shift+F8 | What the ZTF survey saw for the first time last night, the fifteen brightest with their places |
| L, J, K | The keys of Stellarium for time. From picture to picture five seconds go by; when time runs quicker, as many times more: by seconds the satellites go, by days the planets |
| Shift+F9 | Ends the watching, puts every switch, the time and the direction back, takes away all that Zdohad drew and brings the ground and the air back |

```
powershell -ExecutionPolicy Bypass -File install.ps1 -Anu PATH\anu.exe
```

Then start Stellarium by the shortcut "Здогад у Stellarium". The scripts also stand in the list of scripts of Stellarium.

A key starts a script, the script leaves a word in a file, `bridge.rs` finds it, asks the programs and draws through the
[Remote Control plugin](https://stellarium.org/doc/head/remoteControlApi.html), which must be on, without a password, on port 8090.
The place of the observer goes from Stellarium to the programs on the same computer and nowhere else. The network is asked twice:
for the list of clusters once, and for last night's alerts at most every six hours. The bridge is in Rust because Anu has neither files nor sockets.

Tried 2026-12-31 in Stellarium 26.4 with a photograph made of a real sky with Saturn drawn in: the photograph lay star on star, and Saturn was
"not known" without the hour of the photograph and named with it. The stream of F8: three quick lights followed over an evening sky, Saturn, Jupiter and Mars named when a day lay between two pictures, and all switches of Stellarium the same before and after. The part that follows, [drift.anu](../drift.anu), found all 220 lights of forty drawn films and invented none.
What it does not do yet: the Moon goes too far in a day to be followed, and satellites have no names.
A photograph straight from a camera has not been tried.
