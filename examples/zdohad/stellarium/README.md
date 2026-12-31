# Zdohad inside Stellarium

Press a key in [Stellarium](https://stellarium.org) and Zdohad answers on the sky itself.

| Key | What it does |
|---|---|
| F8 | The sky now: which bodies stand above the horizon, which of them a bare eye sees, tithi, nakshatra and lagna |
| F9 | The newest photograph of the folder `photos` is laid on its place of the sky, and Zdohad says what is on it and what should not be |
| Shift+F8 | What the ZTF survey saw for the first time last night, the fifteen brightest with their places |
| Shift+F9 | Takes away all that Zdohad drew and brings the ground and the air back |

```
powershell -ExecutionPolicy Bypass -File install.ps1 -Anu PATH\anu.exe
```

Then start Stellarium by the shortcut "Здогад у Stellarium". The scripts also stand in the list of scripts of Stellarium.

A key starts a script, the script leaves a word in a file, `bridge.rs` finds it, asks the programs and draws through the
[Remote Control plugin](https://stellarium.org/doc/head/remoteControlApi.html), which must be on, without a password, on port 8090.
The place of the observer goes from Stellarium to the programs on the same computer and nowhere else. The network is asked twice:
for the list of clusters once, and for last night's alerts at most every six hours. The bridge is in Rust because Anu has neither files nor sockets.

Tried 2026-12-31 in Stellarium 26.4 with a photograph made of a real sky with Saturn drawn in: the photograph lay star on star, and Saturn was
"not known" without the hour of the photograph and named with it. A photograph straight from a camera has not been tried.
