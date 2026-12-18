<p align="center">
  <a href="https://www.deezer.com/"><img src="assets/icon.png" alt="Deezer" width="88"></a>
</p>

<h1 align="center">GTA VI Deezer Radio</h1>

<h4 align="center">Your Deezer as a real station on GTA VI's radio wheel, played through the game's own audio</h4>

<p align="center">
  <a href="#features">Features</a> &nbsp;•&nbsp;
  <a href="#requirements">Requirements</a> &nbsp;•&nbsp;
  <a href="#install">Install</a> &nbsp;•&nbsp;
  <a href="#configuration">Configuration</a> &nbsp;•&nbsp;
  <a href="#troubleshooting">Troubleshooting</a> &nbsp;•&nbsp;
  <a href="#what-it-touches">What It Touches</a> &nbsp;•&nbsp;
  <a href="#how-it-works">How It Works</a> &nbsp;•&nbsp;
  <a href="#building-from-source">Building From Source</a> &nbsp;•&nbsp;
  <a href="#license">License</a>
</p>

## Features

* **A station on the wheel** — "Deezer", with its own icon, next to the game's stations
* **Through the game's audio** — Deezer plays from the car's speakers like any station, with the game's radio volume
  and the car's sound (distance, effects, ducking)
* **As loud as the game's stations** — Deezer normalizes to the same loudness target the game uses, so your music does
  not jump up or down when you tune in
* **Follows the radio** — tune to it and Deezer plays; tune away or switch the radio off and it pauses
* **Song and artist on the wheel** — the title and artist of what's playing, live
* **Volume on the wheel** — while the Deezer station plays, hold d-pad left (the radio wheel) and press d-pad up or down
  to set the station's volume from 0 to 150 % in 5 % steps (keyboard: hold the left arrow, press up / down). The level is
  shown in place of the song title while it changes, and is kept between game starts
* **Album cover on the wheel** — the station's icon shows the cover of the song that's playing (off with
  `album_art = false`)
* **Dances to the beat** — your character's in-car dance follows the real tempo of the song
* **One file** — `vi_radio.asi`: larp and VODKA load it from their `mods` folder, other runtimes through an .asi
  loader
* **Works with any Deezer account** — Deezer Free or Premium, desktop app from deezer.com or the Microsoft Store; no
  account, login, token or API key is read or needed by the mod

## Requirements

* GTA VI, the Xbox Series build **1.0.2.1**, running on PC under **[larp](https://github.com/larpcity/larp)** v1.0.6 or
  newer (tested with v1.3.1 and the larp-amd 2026.12.06 build), or under
  **[VODKA](https://github.com/skuza-oss/vodka)** (tested with v0.7.1). Other runtimes for that build should work
  through an .asi loader (see Install), untested.
  The DLL finds the game by its code, not by the runtime's name; on any other game build it logs it and changes
  nothing.
* The **Deezer desktop app** for Windows, Free or Premium — the one from
  [deezer.com/download](https://www.deezer.com/download) or the Microsoft Store version. The web player in a browser is
  not supported.
* **Windows 11**. Windows 10 is untested: capturing one application's audio needs the process-loopback API, which
  arrived with Windows 10 build 20348 and is standard on Windows 11.

## Install

1. Download `vi_radio.zip` from [Releases](../../releases) and check its SHA-256 against `SHA256SUMS.txt`.
2. Close the game.
3. Copy `vi_radio.asi` into the folder your runtime loads .asi files from:
   * **larp**: its `mods` folder, `Larp\mods\`, next to `Larp\bin\` (make it if it isn't there).
   * **VODKA**: its `mods` folder, `VODKA\mods\` (it loads the .asi files there through the ViceHook it ships).
   * **Other runtimes** (untested): an .asi loader such as [VISE](https://github.com/letilav0/VISE) (its `plugins\`
     folder) or [ViceASI](https://github.com/PEVsufferer/ViceASI) (its own folder, `plugins\` or `scripts\`).
4. Start Deezer, then start the game (either order works).
5. Get in a car, open the radio wheel and pick **Deezer** — it is added as the last station.

The station is created a couple of minutes after the game world loads, not at the main menu. If the wheel was opened
before it was ready, close it and open it again. The first time, check that you hear Deezer through the car radio (see
[Troubleshooting](#troubleshooting) if you don't).

## Configuration

Settings go in a `vi_radio.toml` text file next to `vi_radio.asi`, one per line, for example `album_art = true`.
All are optional.

| Key | Default | What it does |
| --- | --- | --- |
| `pause_on_start` | `true` | Deezer already playing on the PC when the game world loads is paused once, so it only plays through the station. Set to `false` to leave it playing outside the game; the station then takes it over while you listen and gives it back playing when you tune away. |
| `album_art` | `true` | Show the cover of the current song as the station's icon on the wheel. A song without a cover shows the Deezer icon. Set to `false` to always keep the Deezer icon. |
| `controller_skip` | `true` | While the Deezer station plays, hold d-pad left (the radio wheel) and press **B** for the next song or **X** to go back. Set to `false` to ignore the controller. |
| `volume_control` | `true` | While the Deezer station plays, hold d-pad left (the radio wheel) and press **d-pad up** to turn the station up or **d-pad down** to turn it down, 5 % per step (keyboard: hold the left arrow, press the up / down arrows; hold to repeat). The wheel shows `Volume N %` for a moment. Set to `false` to ignore these keys. |
| `volume` | `100` | Starting volume of the station in percent, 0 to 150 (rounded). The wheel's setting is saved in `vi_radio_volume.txt` next to the DLL and restored at every start; a `volume` line in `vi_radio.toml` overrides the saved level. 100 % is as loud as the game's own stations; above 100 % the station plays louder and a song mastered very loud can distort. |
| `auto_update` | `true` | Release builds check this repository's releases once per game start and install a newer `vi_radio.asi` for the next start (SHA-256 checked; a version that does not run is rolled back). Set to `false` to stay on the version you installed. |

**Skipping songs:** the controller shortcut above, Deezer itself, or your keyboard's media keys (Next / Previous
Track). The wheel follows.

**Volume:** the wheel's volume keys only act while the Deezer station is the one playing on the car radio (the same
when skipping works). The saved level is the file `vi_radio_volume.txt` next to `vi_radio.asi`; delete it to go back to
100 % (or the `volume` setting). This is a separate volume from the game's own radio and master volumes, which still
apply on top.

**Your own icon:** the Deezer icon is built into `vi_radio.asi`; no separate icon file is needed. An optional
`icon_rgba.bin` next to it overrides the built-in icon. Any square picture works: with Python and Pillow, run
`python tools/make_icon.py picture.png icon_rgba.bin`, then put the file next to `vi_radio.asi`. A missing, unreadable
or incorrectly sized override falls back to the built-in icon.

**Uninstall:** delete `vi_radio.asi`, any optional `icon_rgba.bin`, and the `vi_radio*` files it wrote next to them.
Nothing is installed anywhere else.

## Troubleshooting

**The station is not on the wheel.** Wait until the game world has fully loaded (the station is inserted about two
minutes later), then open the radio wheel again. Look in `vi_radio.log` next to `vi_radio.asi`: it says `custom station
inserted at wheel slot …` when the station exists, and names the game build it found. A different game build is
reported and left untouched (see Requirements).

**The station plays but there is no sound.**
* Check the Windows volume mixer: open **Settings > System > Sound > Volume mixer** (or right-click the speaker icon).
  Deezer's output device must be the same device the game plays on, and its volume must not be at 0. The mod lowers
  Deezer's own output while the station plays (it is heard through the game instead) and restores it afterwards; a
  Deezer routed to a *different* or *virtual* device (VR headset, "3D SoundFx", a TV over HDMI, …) is captured but can
  come out silent.
* Make sure the game's radio volume and the car radio are on, and the master volume is up.
* Mute in the volume mixer is undone by the mod while the station plays, but a device that is disabled or unplugged is
  not something the mod can fix.
* Close Deezer completely and start it again, then tune away and back to the station.
* `vi_radio.log` shows what the mod sees: `link: ours=… radio_on=… deezer=playing` when Deezer is feeding the station,
  and `beat: capturing Deezer's audio` when the capture is running.

**Deezer pauses when the game starts.** That is `pause_on_start` (on by default): it prevents the same song playing
twice, once from the desktop and once from the car. Set `pause_on_start = false` to keep it playing outside the game.

**The game takes a while to show the station.** The mod waits for the game's radio object, wheel table and station
texts, then inserts the station and patches its UI; on a slow load this takes a couple of minutes. Nothing is wrong
while `vi_radio.log` is still writing `ready: waiting for …`.

**Antivirus or the game's anti-cheat flags the file.** The mod writes into the running game's memory, which some
scanners treat as suspicious. It changes no game file, opens no network connection except for update checks, and
contains no game code. Build it yourself from the source if you prefer.

## What It Touches

* **The running game's memory**, while it runs: a copy of a station for the wheel, its name and icon, the song text,
  the dance, and the audio of that one station. No game file is changed, and nothing is left behind when the game
  closes.
* **Deezer's volume in the Windows volume mixer**: while the station plays, Deezer's own output is turned down to
  -80 dB, so you only hear it through the game, and it is put back when you tune away or close the game. The old volume
  is kept in `vi_radio_deezer_volume.txt` until then, so after a crash the next start puts it back (or raise Deezer in
  the volume mixer yourself).
* **Deezer's playback**: it plays and pauses Deezer through Windows' media controls (the ones your keyboard's media
  keys use), pauses a Deezer that was already playing when the game world loads (unless `pause_on_start = false`), and
  reads the current title, artist and album from those media controls. It also reads the song's cover from them for the
  wheel icon (`album_art = false` skips that). No Deezer account, token or API key.
* **Deezer's window**, read-only, through Windows UI Automation: the name of the song's artists (the media session
  only carries the first one). It never types, clicks or changes anything in Deezer.
* **Deezer's settings file**, read-only: to tell whether its volume normalization is on.
* **Your controller and keyboard**, read-only: while the game window is in front it reads the controller through XInput
  (Windows' controller API) to see d-pad left + X / B, and d-pad left + up / down, and the arrow keys through
  `GetAsyncKeyState`. Nothing is sent to the controller or keyboard.
* **The internet, for updates only**: once per game start a release build asks GitHub's API for this repository's
  latest release and, if there is a newer one, downloads its `vi_radio.asi` from GitHub. Nothing else is fetched, and
  nothing is sent but a plain HTTPS request (user agent `vi_radio/<version>`). Turned off with `auto_update = false`.
* **Files next to the DLL**: `vi_radio.log` (what it did; look here if something is off), `vi_radio_state.json`,
  `vi_radio_deezer_volume.txt`, `vi_radio_volume.txt` (the station's volume setting); after an update `vi_radio.asi.old`
  and `vi_radio_update.txt` for a while.

## How It Works

* **The station** is a copy of one of the game's stations, made at start-up and added to the wheel with its own name
  and icon.
* **The audio:** the game still streams one of its own songs for the copy (the "carrier"). The DLL hooks the game's
  wave player, and each mixer tick (256 samples) it overwrites the carrier's freshly decoded audio with Deezer's,
  captured from the Deezer process. Everything after that is the game's own mixing: car, distance, volume, effects.
* **The loudness:** every song the game plays has a headroom value in its audio header, and the game plays it at minus
  that headroom (its songs are mastered so that this lands on -14 LUFS). The carrier's headroom would apply to your
  music too, so the DLL raises each block by it. Deezer normalizes to -14 LUFS as well, so they match. The wheel's
  volume setting is a gain of its own on those same blocks (0–150 %), ramped over half a second so a step does not
  click, before the game's own radio, master and distance volumes apply.
* **Song text:** the wheel's title and artist text lookups for this station are answered with the current song.
* **The icon:** a texture the DLL makes with the game's own texture function, put in place of an off-wheel station's
  icon; a cover is a new texture over a second picture buffer.
* **The dance:** the dance reads a beat clock from the station's stream; the DLL gives it one, timed from the tempo it
  measures in Deezer's audio.

## Building From Source

Needs Rust (MSVC toolchain) installed through [rustup](https://rustup.rs). `asi/rust-toolchain.toml` pins the compiler
the releases are built and tested with (rustc 1.100.1), and rustup uses it in `asi/`. A standalone Rust install ignores
that file and builds with whatever version it is.

```
cd asi
cargo build --release
```

The DLL is `asi/target/release/vi_radio.dll`; rename it to `vi_radio.asi` for an .asi loader. `--features dev` adds
research exports (memory dumps, text logs, watchpoints, a mixer recorder) for poking at the game; the normal build
leaves them out.

Self-update is compiled in only when the repository it should download from is known at build time:

```
$env:VI_RADIO_REPO = "your-name/GTA-VI-Deezer-Radio"
cargo build --release
```

The release workflow sets it to the repository it runs in (`${{ github.repository }}`), so releases published from
your own fork update from your fork. A plain local build has updates off.

Tests: `cargo test --release` (one network test is `#[ignore]`d; run it with `cargo test --release -- --ignored live`).
Pushing a tag such as `v0.4.0` builds, tests, checks that the DLL loads, and publishes the release with `vi_radio.zip`,
the DLL, its symbols and `SHA256SUMS.txt`.

## Credits

This is a Deezer port of **[GTA VI Spotify Radio](https://github.com/c4k3ss/GTA-VI-Spotify-Radio)** by
**[c4k3ss](https://github.com/c4k3ss)** (MIT), which this project is derived from and keeps under the same license.

* **[VI-Patch](https://github.com/ZiZc3/VI-Patch)** (PS5): the custom radio's wave player method, found again on the
  Xbox build
* **[larp](https://github.com/larpcity/larp)**: runs the game on PC and loads the `mods` folder; its source showed how
  the game's textures reach the screen there

## License

[MIT](LICENSE). Not affiliated with Rockstar Games, Take-Two Interactive or Deezer. Contains no game files or game
code. Deezer is a trademark of Deezer SA.
