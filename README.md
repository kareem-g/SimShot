# SimShot

**The ultimate tool for App Store screenshots — iPhone, iPad and iPhone Duo simulators on ordinary Linux machines.** No Mac, no GPU.

> **SimShot is built on [agent-sim](https://github.com/Developing-Gamer/agent-sim) by [Developing-Gamer](https://github.com/Developing-Gamer).**
> simshot is the iOS-simulator-on-Linux tool this project continues and rebrands for App Store screenshots. All credit for the simulator itself goes to them — SimShot adds the screenshot-first workflow, the iPad and iPhone Duo setup, and the GPU rendering notes. See [Credits](#credits).

<p align="center"><img src="docs/images/dino.gif" width="540" alt="The dino game in Safari on an iOS simulator running on a Linux VM, played by a script that reads the screen and taps"></p>

<p align="center">Safari on Apple's iOS runtime, on a Linux VM, recorded at 60 fps (the GIF is 15).
<a href="https://github.com/Developing-Gamer/agent-sim/releases/download/v0.1.0/dino.mp4">Full clip</a> ·
<a href="https://github.com/Developing-Gamer/agent-sim/releases/download/v0.1.0/agent-sim-demo.mp4">An agent driving
Settings and Safari</a></p>

> **simshot is built on [x86Sim](https://github.com/x86sim/x86sim) by [designgears](https://github.com/designgears).**
> x86Sim is what runs Apple's iOS simulator on Linux, and it has done that since its first release. simshot is the
> agent layer on top of it. If simshot is useful to you, [star x86Sim](https://github.com/x86sim/x86sim) too.

SimShot takes the iOS simulator that x86Sim runs on an x86-64 Linux VM and gives agents what they need to test iOS
apps and capture App Store screenshots: install a universal `.ipa`, read the screen as text, tap, type, scroll,
fold a Duo, and watch it live in a browser. One command line for scripts and CI, and an MCP server for Claude Code,
Cursor, Codex, Muse and other agents.

> **Status: early.** It works end to end; expect rough edges, and see [what does not work yet](docs/KNOWN_ISSUES.md).

## Devices at a glance

Every device type SimShot supports, what it is for, and what is proven. All three are separate devices — pick
one at a time with `-d NAME` (or `$SIMSHOT_DEVICE`); they are never run as a set.

| Device | Model (ID) | Screen | App Store screenshot size | Status |
|---|---|---|---|---|
| **iPhone** (`p`) | iPhone 17 Pro (iPhone18,1) | 1206×2622 @3x | 6.9" 1320×2868 · 6.5" 1242×2688 | Proven — full app journeys captured |
| **iPad** (`ipad`) | iPad Pro 12.9" 6th gen (iPad14,5) | 2048×2732 @2x | iPad 13" 2048×2732 | Proven — 17-screen journey, pixel-exact, no resize |
| **iPhone Duo** (`duo`) | iPhone Duo (iPhone19,4) | outer 1398×2034 @3x · inner 2007×2853 | Duo outer 1398×2034 · Duo inner 2007×2853 | Outer proven (real home screen); hinge proven; inner captures but does not activate yet — see [Duo](#iphone-duo-foldable) |

More sizes from the same install: a true 6.9" phone is iPhone 16/17/18 Pro Max (1320×2868 @3x); a true
6.5" phone is iPhone 11 Pro Max (1242×2688 @3x) — see [Adding each device](#adding-each-device). Duo
screenshots are optional in App Store Connect: only capture them if the app targets the Duo.

## The one runtime — iPhone and iPad share it

**iPhone and iPad use the same iOS runtime. There is one download, not one per device.**

- Runtime: **iOS 27.2 (build 24B8117)**, ~8.3 GB to download, **~27 GB unpacked**, at
  `~/.local/share/x86sim/runtimes/ios-27.2-24B8117-arm64` (marker `.simshot-fetched-24B8117`).
- The iPad runs on this exact runtime — no separate iPad iOS download, no second setup. Creating an iPad
  reuses the runtime already on disk.
- The **only exception** is the iPhone Duo: it may need its own runtime build, **24B91016s** (also iOS 27.2,
  also ~8.3 GB), which is listed in Apple's catalogue but is **not yet fetched** — the Duo boots and captures
  on 24B8117 today, so only fetch 24B91016s if the Duo will not do what you need on 24B8117. See
  [iPhone Duo](#iphone-duo-foldable).

## Quick start

On an x86-64 Linux machine with Ubuntu 24.04 (8+ CPUs, 16 GB of memory, 60 GB of free disk):

```sh
curl -fsSL https://raw.githubusercontent.com/kareem-g/SimShot/main/install.sh | bash
simshot setup      # once, about half an hour: x86Sim, Apple's iOS runtime (8 GB, from Apple), a first phone
simshot up         # boot it: 12-30 s for an iPhone, depending on the CPU
simshot snapshot
```

The binary is `~/.local/bin/simshot` and is not on the default PATH in non-interactive shells; prefix
`export PATH=$HOME/.local/bin:$PATH`.

> **Which install gives you what.** The one-line installer fetches the SimShot release (v0.2.0 and
> later), which includes everything: iPhone, iPad, and the Duo additions (fold/hinge, display selection,
> the browser preview's `--display`/`--view-only`). Building from a checkout with `cargo build --release`
> gives you the same thing from source; use `target/release/simshot` (or copy it to
> `~/.local/bin`). The installed copy at `~/.local/share/simshot/src/` is **not** a git checkout — there
> is no `.git` there. To change the repo, clone it elsewhere and push from that checkout; do not edit the
> installed copy as if it were the repo.

From a checkout instead: `cargo build --release`, then `scripts/setup-vm.sh` and `target/release/simshot`.

`simshot setup --fidelity high --device hifi` adds a phone that looks exactly like Apple's simulator (3x, every
blur and animation) for screenshots; the default (`fast`) draws at 2x with reduced effects and scrolls twice as
fast. `--fidelity compact` draws at 1x for pools of many phones that animate at once (six at 27 fps on one 8-vCPU VM).

## Adding each device

`simshot setup` is re-runnable: with `-d` it adds another device instead of redoing the first setup, and it
reuses the installed runtime (no new download expected). Verify the model list any time with
`x86sim device models` (binary at `~/.local/share/x86sim/app/0.5.2/cli/x86sim`).

```sh
# iPhone (the default first phone is `p`, iPhone 17 Pro)
simshot setup -d p --model "iPhone 17 Pro"

# iPhone, true 6.9" — pixel-exact 1320x2868 captures instead of upscales
simshot setup -d pmax --model "iPhone 17 Pro Max"

# iPhone, true 6.5" — pixel-exact 1242x2688 captures instead of resizes
simshot setup -d p65 --model "iPhone 11 Pro Max"

# iPad — exactly 2048x2732, the App Store iPad 13" size, no resize needed
simshot setup -d ipad --model "iPad Pro (12.9-inch) (6th generation)"

# iPhone Duo (foldable)
simshot setup -d duo --model "iPhone Duo"
simshot -d duo up
```

Check what exists with `simshot status` (name, running/stopped, model ID):

```
p      stopped  iPhone18,1
ipad   stopped  iPad14,5
duo    running  iPhone19,4
```

### Which models are exactly the App Store sizes

| App Store slot | Size | Models that render it exactly |
|---|---|---|
| iPhone 6.9" | 1320×2868 | iPhone 16 Pro Max (iPhone17,2), iPhone 17 Pro Max (iPhone18,2), iPhone 18 Pro Max (iPhone19,3) |
| iPhone 6.5" | 1242×2688 | iPhone 11 Pro Max (iPhone12,5) |
| iPhone 6.5" (design-tool slot) | 1284×2778 | iPhone 12 Pro Max (iPhone13,4), iPhone 13 Pro Max (iPhone14,3), iPhone 14 Plus (iPhone14,8) |
| iPad 13" | 2048×2732 | iPad Pro 12.9" 4th gen (iPad8,12), 5th gen (iPad13,10), 6th gen (iPad14,5); iPad Air 13" M2 (iPad14,11), M3 (iPad15,5), M4 (iPad16,11) |
| iPad 13" (larger canvas) | 2064×2752 | iPad Pro 13" M4 (iPad16,6), M5 (iPad17,4) |
| Duo outer | 1398×2034 | iPhone Duo (iPhone19,4), outer display |
| Duo inner | 2007×2853 | iPhone Duo (iPhone19,4), inner display |

Size math: iPad 12.9" is 1024×1366 pt @ 2x = **2048×2732 px**, exactly the App Store iPad 13" size. A
universal build (`UIDeviceFamily [1, 2]` in `Info.plist`) renders natively at iPad resolution, not
letterboxed. The current default iPhone (`p`, iPhone 17 Pro, 6.3") captures are upscaled for the 6.9"
slot — use a Pro Max device above when the 6.9" shot must be pixel-exact.

### iPhone Duo (foldable)

The Duo is a separate device, used one at a time like the others. Full detail: [docs/DUO.md](docs/DUO.md).

```sh
simshot -d duo fold            # hinge to 0° (closed)
simshot -d duo unfold          # hinge to 180° (open flat)
simshot -d duo hinge 90        # hinge to 90° over the default 600 ms
simshot -d duo hinge           # read the hinge: 90.0° (partially open)
simshot -d duo screenshot -o duo-outer.png               # display 1, the outer screen
simshot -d duo screenshot --display 2 -o duo-inner.png   # display 2, the inner screen
simshot -d duo tap --display 2 335 476                   # a point on the inner display
```

Proven live (2026-12-06): the Duo boots on the installed iOS 27.2 (24B8117) runtime — home screen after
279 s — the outer display captures a real home screen at 1398×2034, and fold/unfold/hinge settle to the
exact target (0° / 90° / 180°). 2007×2853 is the App Store capture size for the inner display; the panel
itself is 1878×2670. Two limits on this runtime: the inner display captures at 2007×2853 but
shows only its own "Activate Display / Power Off Display" screen — SpringBoard never claims it, so there
is no inner home screen yet — and `snapshot` (the accessibility tree) fails on the Duo ("process 77 is
still starting"), so element/text taps do not work there; point taps and screenshots do. The next step for
a live inner home screen is the Duo's own runtime:

```sh
x86sim runtime fetch 24B91016s   # only after the 24B8117 attempt actually fails — ~8 GB down, ~27 GB unpacked
```

## How to download each thing

| What | How | Size | Where it lands |
|---|---|---|---|
| The tool | `curl -fsSL https://raw.githubusercontent.com/kareem-g/SimShot/main/install.sh \| bash` — or build SimShot's additions from a checkout: `cargo build --release` | ~MBs | `~/.local/bin/simshot`, support files in `~/.local/share/simshot/src/` |
| The iOS runtime | `simshot setup` (first run) — or directly: `x86sim runtime fetch 24B8117`; list what Apple offers: `x86sim runtime list ios` | ~8.3 GB down, ~27 GB unpacked | `~/.local/share/x86sim/runtimes/ios-27.2-24B8117-arm64` |
| The Duo runtime (only if needed) | `x86sim runtime fetch 24B91016s` | ~8.3 GB down, ~27 GB unpacked | `~/.local/share/x86sim/runtimes/ios-27.2-24B91016s-arm64` |
| A device | `simshot setup -d NAME --model "MODEL"` (see [Adding each device](#adding-each-device)) | ~MBs of device data + a share of the JIT cache | `~/.local/share/x86sim/var/device-a64-NAME` |
| An app | `simshot install App.ipa` (or a simulator `.app`, `.tar.gz`/`.zip`, or an http(s) URL of one) | the app | into the selected device |

Runtimes come straight from Apple (x86Sim's downloader reads the same catalogue Xcode reads) and are never
part of this repository. No Apple ID is needed to fetch them.

## Where things live on disk

| Path | What it is |
|---|---|
| `~/.local/bin/simshot` | The CLI + MCP server binary |
| `~/.local/share/simshot/src/` | Installed support files (scripts, hooks) — **not** a git checkout |
| `~/.local/share/x86sim/` | x86Sim: `app/`, `runtimes/`, `var/`, `tools/`, `host/` |
| `~/.local/share/x86sim/runtimes/ios-27.2-24B8117-arm64` | The one shared iOS runtime (iPhone + iPad) |
| `~/.local/share/x86sim/var/device-a64-NAME` | One device: `model`, `name`, `runtime`, `capabilities.plist`, `sim.env`, `data/` |
| `~/.cache/x86sim/jc-24B8117` | The shared JIT/AOT image — see [Troubleshooting](#troubleshooting) |
| `~/.local/share/x86sim/app/0.5.2/cli/x86sim` | The x86Sim engine CLI (`device models`, `runtime fetch`, `runtime list`) |
| `~/.local/share/x86sim/app/0.5.2/tools/launcher/target/release/x86sim-aot` | The AOT rebuild tool (not on PATH — call it by full path) |

## Use it from an agent

As an MCP server:

```sh
claude mcp add simshot -- simshot mcp          # Claude Code
```

```json
{ "mcpServers": { "simshot": { "command": "simshot", "args": ["mcp"] } } }
```

An agent on another machine (your laptop) runs the same server over SSH; MCP's stdio passes through unchanged:

```sh
claude mcp add simshot -- ssh my-linux-vm simshot mcp
```

The tools are `snapshot`, `tap`, `type`, `scroll`, `swipe`, `press`, `launch`, `terminate`, `install`,
`uninstall`, `apps`, `open_url`, `wait_for`, `screenshot` and `boot`, plus `fold`, `unfold` and `hinge`
for the Duo, and `display` on `screenshot` and `tap` (1 outer, 2 inner). Actions answer with the screen
that follows, so an agent sees the result of each step without asking again. For agents that work in a
shell, [skills/simshot/SKILL.md](skills/simshot/SKILL.md) teaches the command line.

**Device selection gotcha:** an MCP server started without `-d` / `SIMSHOT_DEVICE` silently drives the
default phone. Select the device on every call (`simshot -d ipad <command>`) or set it once:

```sh
export SIMSHOT_DEVICE=ipad   # honored by all subcommands, including `mcp`
```

## The command line

```sh
simshot install MyApp.ipa        # a device build is converted for the simulator; a simulator .app works too
simshot install https://expo.dev/artifacts/eas/<id>.tar.gz   # or an archive (.tar.gz, .zip) holding an .app, by path or URL
simshot launch com.example.myapp
simshot snapshot                 # the screen as text, one element per line (--json for frames, ids, states)
simshot tap @e4                  # an element from the last snapshot; or: tap "Sign in"; or: tap 201 320
simshot type "hello@example.com"
simshot scroll down
simshot wait "Welcome" --timeout 20
simshot screenshot -o screen.png
simshot press home
simshot open https://example.com
```

`snapshot` reads the accessibility tree of the app in front, the web pages it shows, and SpringBoard, so system
alerts, the home screen and the status bar are in it too. Out-of-process pickers (the photo picker) are read as
`app <bundle> (modal PhotosPicker)`, and a locked phone reads `lock screen`. Every command takes `--device NAME`; `simshot --help`
lists them all; `simshot doctor` says what is missing when a setup or a boot fails.

The simulator controls Apple's `simctl` has are here too: `appearance dark`, `status-bar --time 9:41`, `clipboard [TEXT]`, `rotate right`, `orientation landscapeLeft`, `pinch`, `record -o video.mp4`, `erase`, `logs`, plus x86Sim's `location`, `push`, `privacy` and `addmedia`.
`files push Scores/ --to Library`, `files ls` and `files rm` put documents in the Files app's On My iPhone for apps
to open.
[docs/PARITY.md](docs/PARITY.md) compares every feature with Apple's Simulator on a Mac.

React Native and Expo apps, development builds with Metro included: [docs/REACT_NATIVE.md](docs/REACT_NATIVE.md).

Device builds run when they are not encrypted. App Store downloads are (FairPlay), so use an Ad Hoc, Development or
Enterprise export, or build for the simulator.

## Watch it in a browser

```sh
simshot serve --listen 0.0.0.0:7979
```

It prints a URL with an access token. The page streams the screen as H.264 over a WebSocket (decoded with
WebCodecs, so a recent Chrome, Edge or Safari) and sends touches, keys, scrolling and the Home and Lock buttons
back. Touches that start at a screen edge are system gestures: a swipe up from the bottom goes home. Keep the token
private.

`--display 2` streams a foldable's inner display instead of the outer one, and `--view-only` turns the page
into a watch-only preview: it shows the screen and sends nothing back. By default it listens on localhost only
(`127.0.0.1:7979`); pass `--listen` with the machine's address to watch it from another machine on the same
network, and keep the token private either way.

## App Store screenshots

SimShot exists to produce the screenshots App Store Connect asks for, straight from a Linux machine:

- **iPhone 6.9" (1320×2868) and 6.5" (1242×2688)** and **iPad 13" (2048×2732)** — the exact sizes, captured from real simulator devices. The iPad shot needs no resize: the iPad Pro 12.9" simulator renders at exactly 2048×2732. Duo outer (1398×2034) and inner (2007×2853) are the sizes App Store Connect lists for the Duo.
- **Agent-driven captures:** install a universal `.ipa`, drive the app over MCP (`snapshot`, `tap`, `type`, `screenshot`), and capture a full customer journey screen by screen.
- **GPU rendering:** on a host with an NVIDIA GPU the simulator renders through Metal-over-Vulkan instead of CPU, so captures stay fast ([GPU or CPU rendering](#gpu-or-cpu-rendering)). Observed on a GeForce GTX 1650 Ti Mobile (driver 570.86.10): the sim launches with `VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/nvidia_icd.json` and the `mtlvk` process runs with `X86SIM_METAL_IN_SIM=1` (also visible in the device's `sim.env`). "No Mac, no GPU" means no GPU is *required*.
- **iPad setup:** [docs/IPAD.md](docs/IPAD.md) — device setup, 2048×2732 screenshots, GPU rendering, the JIT shared-cache cap and the AOT rebuild.
- **iPhone Duo (foldable):** [docs/DUO.md](docs/DUO.md) — fold and unfold the Duo from the CLI or MCP, read its hinge angle, and capture the outer and inner displays separately.

A proven journey (2026-12-05, iPad): a universal `.ipa` installed, the app driven over MCP, and a full
17-screen customer journey captured at exactly 2048×2732 (welcome, onboarding, login, OTP, signed in, Home,
Services, service detail, Cart, booking, profile, chat, notifications, orders, order detail, My homes, settings).

## GPU or CPU rendering

The phone's Metal draws through Vulkan: on an NVIDIA GPU when the host has one, else on Mesa's CPU driver
(lavapipe). The switch is `simshot up --gpu` (or `SIMSHOT_GPU` in the environment; the flag wins for that boot):

```sh
simshot up --gpu auto     # the default: NVIDIA GPU when there is one, else lavapipe
simshot up --gpu nvidia   # require the GPU; the phone does not start without one
simshot up --gpu cpu      # lavapipe even when a GPU is there
SIMSHOT_GPU=cpu simshot up
```

| `--gpu` | Metal runs on |
|---|---|
| `auto` (default) | the NVIDIA GPU when NVIDIA's driver has one (any model, found through `vulkaninfo` or the loaded NVIDIA kernel driver), else lavapipe |
| `nvidia` | the NVIDIA GPU; without one the phone does not start |
| `cpu` | lavapipe, as before (`off` is the old name for it) |

`VK_ICD_FILENAMES`, in the environment or in x86Sim's `x86sim.env`, picks the driver itself and overrides the
switch. The choice applies at boot: changing it restarts the phone, and a bad value leaves a running phone
running. `simshot doctor` shows which backend the next boot would use, and `simshot status` shows which one a
running phone renders on (from its `mtlvk` process).

Use CPU when the host has no GPU, or to reproduce what a GPU-less machine does — a rendering difference that
only shows on one backend, a bug report from a cloud VM. It costs speed: on a laptop with a GTX 1650 Ti, a
first boot took 4 minutes on the GPU instead of 29 on lavapipe, and a warm reboot about 80 seconds.

## Many phones

```sh
simshot pool up 3                # prepare and boot pool1..pool3
phone=$(simshot pool take)       # a booted phone nobody else holds
simshot --device "$phone" snapshot
simshot pool release "$phone"    # it restarts in the background for the next taker
```

Phones share memory through the kernel's KSM: three take 6.8 GB together instead of 8.7 GB. `pool up` turns KSM on
with sudo (it asks on a terminal; without one it needs a cached sudo, or skips KSM and says so; `SIMSHOT_KSM=0`
leaves it off). On a cloud provider with VM memory snapshots, a booted phone can be saved and brought back running in
about 20 seconds ([docs/BENCHMARKS.md](docs/BENCHMARKS.md)).

## In CI

A UI suite split across several phones on one Linux machine, with a screenshot, a video and the screen's text for
every failed test:

```sh
simshot pool up 3
simshot test --xctestrun build/App.xctestrun --shards 3 --retry-failed 1 --artifacts out/ --junit out/junit.xml
```

Each shard runs on its own phone at once; a phone that dies or hangs is replaced and its shard run again; a test that
passes on a retry is reported flaky; the JUnit file covers every shard; `out/index.html` shows each failure's
screenshot and video. `simshot env` sets appearance, language, time zone, status bar and permissions in one go,
`simshot snapshot-phone save|restore` brings a phone back to a saved state, and `simshot screenshot --compare
baseline.png` fails on a visual change. For GitHub Actions:

```yaml
- uses: kareem-g/SimShot@main
  with: { phones: 3 }
- run: simshot test --xctestrun build/App.xctestrun --shards 3 --artifacts simshot-artifacts
- uses: kareem-g/SimShot/cleanup@main
  if: always()
```

[docs/CI.md](docs/CI.md) has the machine it needs, GitHub Actions, GitLab CI and CircleCI setups, and what has and
has not been run end to end.

## What it can and cannot tell you

Pick the checks you need before putting simshot in CI:

| Check | simshot today |
|---|---|
| Agent-driven or scripted UI checks (launch, tap, type, read the screen, record) | yes |
| XCTest and XCUITest suites | `simshot test` runs Xcode-built bundles (`--xctestrun`, `--ui-test-runner` with `--app`) through x86Sim 0.7, sharded over pooled phones with `--shards`; needs XCTest's frameworks from Xcode on the machine; not yet run end to end here |
| Visual regressions | `simshot screenshot --compare baseline.png` (pixel diff, tolerance, masks) |
| Real-device behavior (camera, push delivery, signing, FairPlay/DRM, device performance) | no: use a real device |

[docs/PARITY.md](docs/PARITY.md) compares every feature with Apple's Simulator on a Mac.

## A real Mac, when you need one

`simshot mac` runs a real macOS 26 VM on the same Linux host, for Xcode, `xcodebuild` and Apple's own iOS
Simulator next to the x86Sim phones. No GPU is needed (Reims vGPU's paravirtual Apple GPU runs Metal on Mesa's
lavapipe, or on a GPU when there is one), the install from Apple's recovery image has no human steps, and each Mac
is a copy-on-write clone of one installed disk. Inspired by [macbox](https://github.com/0xdaniell/macbox); see
[docs/MAC.md](docs/MAC.md) for how it works, what was measured, every dependency's license, and Apple's licensing
terms (macOS's license limits it to Apple hardware; simshot ships no Apple software or keys, and asks you to
confirm Apple's licenses once).

```sh
simshot mac build && simshot mac install    # once: the host's tools, then macOS to a golden disk
simshot mac create m1 && simshot mac -m m1 up
simshot mac -m m1 ssh sw_vers
```

## Troubleshooting

### The JIT shared-cache cap (read this before adding a device)

The sim's JIT translator keeps a shared code cache capped at **2,000 MB**, while the AOT JIT image is
~1,988 MB — leaving only ~10 MB of live-translation room. **Every device shares this one cache**
(the iPhone, the iPad and the Duo all translate into `~/.cache/x86sim/jc-24B8117`), so adding a device
can push it over the edge.

Symptoms:

- SpringBoard SIGABRT-crashing every ~24–25 s with `dynarmic: shared code cache full (2097152000 bytes)`,
  hundreds of chunks stale (624 of 1,542 observed).
- App launches dying the same way (SIGABRT inside `Dynarmic::A64::Jit::Impl::GetBlock`): the app is **not**
  crashing in its own code — the JIT translator kills it because first-run code paths need more
  live-translation room than is left. The same build can run fine on the iPhone, whose translations are
  already in the shared `.live` cache. Reinstalling the `.ipa` does not help (identical binary, same
  translations needed).

Fix — back up the JIT image **first**, then rebuild:

```sh
# Back up the whole JIT image dir and verify the copy (stop the sims first)
cp -a ~/.cache/x86sim/jc-24B8117 ~/.cache/x86sim/jc-24B8117-backup-YYYYMMDD
diff -rq ~/.cache/x86sim/jc-24B8117 ~/.cache/x86sim/jc-24B8117-backup-YYYYMMDD

# Rebuild the AOT image for the device (~10 min; X86SIM_ROOT is
# required or it dies on a missing dyld cache). x86sim-aot is not on PATH;
# call it by full path.
X86SIM_ROOT=$HOME/.local/share/x86sim \
  $HOME/.local/share/x86sim/app/0.5.2/tools/launcher/target/release/x86sim-aot \
  --jc $HOME/.cache/x86sim/jc-24B8117 \
  --device $HOME/.local/share/x86sim/var/device-a64-ipad/data update \
  --workers 2
# Expected: exit 0, all chunks up to date, 0 stale.
```

If `update` alone leaves the image at the cap, a full `x86sim-aot build` re-admits/evicts chunks to fit
the budget (observed: 43 chunks rebuilt, 10 previously-evicted chunks re-admitted, 0 libraries over
budget). Restart the device with normal shared-cache settings afterwards; the Home Screen should appear
in ~2.5 min.

Last-resort fallback: `X86SIM_A64_SHARED=0` (per-thread JIT caches instead of the shared one). Boot is
~12× slower and timed out after 900 s without reaching the Home Screen twice — unproven for getting an app
open. Use it only if the shared-cache path is exhausted.

### Slow first boots

A new device's first boot is slow while the translator warms up — do not mistake the long Apple-logo phase
for a hang. Observed: iPhone ~84 s, iPad ~26 min, Duo 279 s to the home screen. `simshot up` waits for
the Home Screen. **Never run `simshot -d NAME up` twice concurrently** — the second run restarts the boot.

### `setup` needs sudo (non-sudo hosts)

`simshot setup` runs `scripts/setup-vm.sh`, which calls `sudo apt-get` (and `sudo loginctl
enable-linger`) — on a host where your user has no sudo it fails. Workaround, the same entry point
setup-vm.sh uses: create the device directly with the engine, no apt step involved:

```sh
~/.local/share/simshot/x86sim-0.5.2/AppRun x86sim device create --model "iPhone Duo" duo
```

That is how the `duo` device was created on a no-sudo host. The same form works for any model
(`--model "iPhone 11 Pro Max" p65`, `--model "iPad Pro (12.9-inch) (6th generation)" ipad`), and
`--ios <build>` pins a runtime (e.g. `--ios 24B91016s`).

### Interaction quirks

- **Keyboard-over-button trap:** dismiss the keyboard (tap neutral text) before tapping buttons below it.
- Typing crashes the app intermittently; relaunch recovers, login persists.
- Tapping "Go to Home" after sign-in can crash the app back to the Home Screen; relaunch recovers.
- OTP digit fields may not appear in the accessibility tree; typing the code directly works.
- Some rows can ignore taps until scrolled into a different position (observed on a Profile screen
  Settings row: 6 taps ignored, worked first try after scrolling) — likely a sim hit-test quirk, not an
  app bug.
- An iPhone-first app renders as a stretched phone UI on iPad (wide cards, large empty areas) unless it
  has a real iPad layout — judge from the captures.
- On the Duo, `snapshot` fails ("process 77 is still starting") and inner-display taps take points only;
  see [docs/DUO.md](docs/DUO.md).

## For AI agents

This section is the machine-readable summary. If you are Claude, Muse, or any other agent, start here
and follow it literally — then read [skills/simshot/SKILL.md](skills/simshot/SKILL.md) for the
driving loop.

**Machine facts**

| Fact | Value |
|---|---|
| Host | Ubuntu 24.04, x86-64. Verified on 12 CPUs, 46 GB RAM (8+ CPUs / 16 GB minimum) |
| Tool | `simshot` 0.1.0, at `~/.local/bin/simshot` (not on default PATH in non-interactive shells — `export PATH=$HOME/.local/bin:$PATH`) |
| Engine | x86Sim 0.5.2, CLI at `~/.local/share/x86sim/app/0.5.2/cli/x86sim` |
| Shared runtime | iOS 27.2 (24B8117), `~/.local/share/x86sim/runtimes/ios-27.2-24B8117-arm64`, ~27 GB unpacked |
| Duo runtime (optional) | 24B91016s, fetchable via `x86sim runtime fetch 24B91016s`, not installed |
| Devices on disk | `~/.local/share/x86sim/var/device-a64-NAME` (`model`, `name`, `runtime`, `capabilities.plist`, `sim.env`, `data/`) |
| JIT cache | `~/.cache/x86sim/jc-24B8117`, cap 2,000 MB, image ~1,988 MB — back up before touching it |
| Default device | `p` (iPhone 17 Pro, iPhone18,1). Select others with `-d NAME` or `SIMSHOT_DEVICE=NAME` |
| Screenshot sizes | iPhone 6.9" 1320×2868 · iPhone 6.5" 1242×2688 · iPad 13" 2048×2732 · Duo outer 1398×2034 · Duo inner 2007×2853 |

**The loop**

1. `simshot status` — is the device running? If not, `simshot -d NAME up` (waits for the home screen; first boot is slow — see above).
2. `simshot -d NAME install App.ipa`, then `simshot -d NAME launch <bundle-id>`.
3. `simshot -d NAME snapshot` — read the screen; act with `tap` / `type` / `scroll` / `swipe`.
4. `simshot -d NAME screenshot -o shot.png` — check visual details or show a human.
5. Snapshot again after every action: references change when the screen does.

**Do**

- Verify with `simshot status` and `simshot --help` before assuming a command exists.
- Prefer `snapshot` over `screenshot` for driving; use screenshots for visuals and proof.
- Use `wait "text" --timeout N` instead of sleeping.
- Back up `~/.cache/x86sim/jc-24B8117` before any AOT rebuild or new-device first boot.
- Stop sims cleanly before touching the JIT cache.

**Do not**

- Run `simshot -d NAME up` twice concurrently for the same device.
- Run `opencode models` anywhere near this host (it hangs and spikes load).
- Edit the installed copy at `~/.local/share/simshot/src/` as if it were the repo — it has no `.git`.
- Reinstall an `.ipa` to fix a JIT-cap crash — it changes nothing; rebuild the AOT image instead.
- Fetch the Duo runtime (24B91016s) speculatively — only after the Duo fails on 24B8117.
- Assume the MCP server drives the device you mean — without `-d` / `SIMSHOT_DEVICE` it drives the default phone.

## How it works

[x86Sim](https://github.com/x86sim/x86sim) runs Apple's arm64 simulator runtime on x86-64 Linux: Darling provides
the macOS kernel interfaces, dynarmic translates the ARM code, and Mesa's CPU Vulkan driver draws Metal through
metal2vulkan. SimShot builds the agent-facing product on top of it:

- **A phone set up for speed:** a pre-translated runtime, the services apps need and none they do not, the screen
  drawn at 2x, and reduced transparency and motion. Scrolling runs at about 55 fps on a Zen 5 VM, and a touch
  reaches the screen in about 14 ms ([docs/BENCHMARKS.md](docs/BENCHMARKS.md)).
- **Fixes in x86Sim** ([patches/x86sim](patches/x86sim)): web workers in Safari, and apps with crash reporters
  no longer crawl.
- **Hooks in the phone** ([hooks](hooks)): an accessibility reader for `snapshot`, and stale permission prompts
  dismissed as on a device.
- **The agent interface:** the CLI, the MCP server, `.ipa` conversion, the phone pool and the browser stream.

## Documentation

- [docs/IPAD.md](docs/IPAD.md): iPad simulators on Ubuntu — device setup, 2048×2732 screenshots, GPU rendering, the JIT shared-cache cap and AOT rebuild
- [docs/DUO.md](docs/DUO.md): the iPhone Duo foldable — fold/unfold, the hinge angle, outer and inner display captures, the browser preview's display selection
- [docs/MAC.md](docs/MAC.md): a real macOS VM for Xcode and Apple's Simulator, inspired by macbox
- [docs/CI.md](docs/CI.md): sharded test runs, failure artifacts, the GitHub Action, GitLab CI and CircleCI
- [docs/PARITY.md](docs/PARITY.md): feature by feature against Apple's Simulator on a Mac
- [docs/BENCHMARKS.md](docs/BENCHMARKS.md): speed, memory, several phones, snapshots
- [docs/KNOWN_ISSUES.md](docs/KNOWN_ISSUES.md): what does not work yet and why
- [docs/ROADMAP.md](docs/ROADMAP.md): what comes next
- [CONTRIBUTING.md](CONTRIBUTING.md) and [SECURITY.md](SECURITY.md)

## Credits

SimShot is a rebranded continuation of [agent-sim](https://github.com/Developing-Gamer/agent-sim) by
[Developing-Gamer](https://github.com/Developing-Gamer) (Armaan Jain), kept under its Apache-2.0 license. The
simulator, the agent layer and the MCP server are their work; SimShot adds the App Store screenshot positioning,
the iPad documentation, and the iPhone Duo support (fold/unfold, hinge, two displays, browser preview display
selection).

simshot builds on [x86Sim](https://github.com/x86sim/x86sim), which runs Apple's simulator runtimes on Linux
through [Darling](https://github.com/darlinghq/darling), [dynarmic](https://github.com/azahar-emu/dynarmic) and
[metal2vulkan](https://github.com/steelbrain/metal2vulkan). Fixes simshot needs in x86Sim itself live in
[patches/x86sim](patches/x86sim), each dropped once an x86Sim release no longer needs it.

Apple's runtimes are downloaded from Apple onto your own machine by x86Sim's runtime downloader and are never part of
this repository.

SimShot is an independent project, built on simshot. It is not affiliated with, endorsed by or sponsored by Apple,
and iOS, Safari and Xcode are trademarks of Apple Inc. Apple's simulator runtimes come with Apple's own license terms;
check that your use complies with them.

`simshot mac` is inspired by [macbox](https://github.com/0xdaniell/macbox) by 0xdaniell and runs
[Reims vGPU](https://github.com/steelbrain/reims-vgpu), its QEMU, [reims-util](https://github.com/steelbrain/reims-util)
and [metal2vulkan](https://github.com/steelbrain/metal2vulkan) as separate programs (GPL-2.0-or-later OR
LGPL-3.0-or-later), with [Tesseract](https://github.com/tesseract-ocr/tesseract) for OCR; docs/MAC.md lists them all.

## License

[Apache-2.0](LICENSE), except the patches in `patches/x86sim`, which follow x86Sim's GPL-3.0-or-later, and the patch
in `patches/reims-qemu`, which follows QEMU's GPL-2.0-or-later.
