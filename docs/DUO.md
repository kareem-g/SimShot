# iPhone Duo (foldable)

SimShot drives Apple's first foldable iPhone, the iPhone Duo (book-style, 7.6" inner display +
5.4" outer display, iOS 27), as a separate device — one at a time, like the iPhone and iPad.
Duo screenshots are optional in App Store Connect: only capture them if the app targets the Duo.

## Set up a Duo device

```sh
agent-sim setup -d duo --model "iPhone Duo"
agent-sim -d duo up
```

The model is `iPhone19,4` in x86Sim's device list. A first boot is slow (a new device's first
boot takes tens of minutes while the translator warms up), and a new device shares the JIT cache
with the other devices — if it hits the 2,000 MB shared-cache cap the phone SIGABRT-loops the way
the iPad did on 2026-12-05; back the cache up first and run `x86sim-aot build` (see
[docs/IPAD.md](IPAD.md), "The JIT shared-cache cap").

Which runtime the Duo needs is still open: the installed runtime is iOS 27.2 (24B8117), while the
engine's hinge code names the Duo's runtime as 24B91016s. If the Duo will not boot on 24B8117,
fetch that build with `x86sim runtime fetch` — but only after the 24B8117 attempt actually fails,
not speculatively (a runtime is ~8 GB to download, ~27 GB unpacked).

## Fold, unfold, hinge

The engine already models the hinge: `fold`, `unfold` and `hinge <degrees> [ms]` go to simhid as
text lines, and the engine answers with 100 Hz hinge reports (velocity, Began / Changed / Ended
phases), the device state (1 Closed, 2 PartiallyOpen, 3 OpenFlat) and the hinge file the launcher
reads to pick a screen. SimShot exposes that as commands and MCP tools:

```sh
agent-sim -d duo fold            # hinge to 0° (closed)
agent-sim -d duo unfold          # hinge to 180° (open flat)
agent-sim -d duo hinge 90        # hinge to 90° over the default 600 ms
agent-sim -d duo hinge 90 --ms 1200
agent-sim -d duo hinge           # read the hinge: 90.0° (partially open)
```

MCP tools: `fold`, `unfold`, `hinge` (`degrees` + `ms`, omit `degrees` to read the state).
The hinge state comes from the engine's hinge file (`<device>/data/hinge`, degrees with one
decimal); closed is 5° or less, open is 170° or more.

One caveat, from the engine's own comments: with locationd running, SpringBoard reads the fold
through its relay instead of the hinge service — the engine sends the angle to both, so a fold
should still land, but if a fold ever appears to do nothing on a booted Duo, that relay is the
first place to look.

## Two displays

The Duo has two integrated displays: the outer display is display 1 (1398×2034) and the inner
display is display 2 (2007×2853) — the sizes App Store Connect lists for the Duo. Each display
has its own frame ring, so captures and taps take a display:

```sh
agent-sim -d duo screenshot -o duo-outer.png               # display 1, the outer screen
agent-sim -d duo screenshot --display 2 -o duo-inner.png   # display 2, the inner screen
agent-sim -d duo tap --display 2 335 476                   # a point on the inner display
agent-sim -d duo serve --display 2 --view-only             # stream the inner display to a browser
```

The MCP `screenshot` and `tap` tools take the same `display` (default 1). Two limits: a tap on
the inner display takes a point (`X Y` in that display's points) — element references (`@e3`)
and text matches resolve against the outer display's accessibility tree — and an inner screenshot
is returned as its own frame, without the outer display's orientation rotation. (One naming
trap: simfb names an extra display's frame ring after its screenID, not its index — the inner
display is screenID 3, so display 2 reads `<base>-3.ring`; `ring_path_for` picks the extra rings
in screenID order.)

The browser preview (`agent-sim serve`) already streams the screen as H.264 to a page;
`--display 2` streams the inner display, and `--view-only` makes the page watch-only (it shows
the screen and sends no input back). It listens on localhost by default.

## Live proof (2026-12-06, Kareem's PC)

- Device `duo` (iPhone19,4), created with the engine directly — `agent-sim setup` cannot
  create a device on this machine as-is: setup-vm.sh runs `sudo apt-get` and kareem has no
  sudo, so the device was made with the same entry point setup-vm.sh uses:
  `~/.local/share/agent-sim/x86sim-0.5.2/AppRun x86sim device create --model "iPhone Duo" duo`.
- Runtime: the installed iOS 27.2 (24B8117) — the Duo boots on it, no 24B91016s fetch needed
  for boot or capture. First boot reached the home screen in 279 s.
- Outer display: `screenshot` gives 1398×2034, a real home screen (Calendar, Photos, Maps,
  News, Health, Wallet, Siri, Settings, dock) — verified by eye.
- Inner display: `screenshot --display 2` gives 2007×2853, showing the display's own
  "Activate Display / Power Off Display" screen — verified by eye. Point taps on display 2
  land (`tapped (334,377) on display 2`) but do not activate it, and neither does a
  lock/unlock cycle: SpringBoard never claims the inner display on 24B8117. Next step for a
  live inner home screen is either the Duo's own runtime (`x86sim runtime fetch 24B91016s` —
  the devicetype note says iOS 27.2 lists the Duo as unsupported) or the hinge-state relay to
  SpringBoard (with locationd running, SpringBoard reads the fold through its relay, not
  hinge_svc — see the simhid notes in Phase 1).
- `snapshot` (the accessibility tree) does not work on the Duo on this runtime: it fails with
  "process 77 is still starting" even ~25 min after boot, so element/text taps and `snapshot`
  are unavailable; point taps and screenshots work.
- Hinge moves settle in about a second; the hinge file lags behind, so fold/unfold/hinge
  poll the file until the angle is within 2° of the target (up to 30 s) instead of reporting
  the in-flight angle.
- JIT cache: backed up before the Duo's first boot
  (`~/.cache/x86sim/jc-24B8117-backup-20261206-duo`, 8,417,594,519 bytes, restore doc next
  to it). No AOT rebuild was needed and no SIGABRT loop appeared.
