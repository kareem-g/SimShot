# iPad simulators on Ubuntu

iPad devices work on the same install as the phones. Verified end to end
2026-12-05 on Ubuntu 24.04 with simshot 0.1.0 on x86sim 0.5.2 and the
iOS 27.2 (24B8117) runtime: an iPad Pro 12.9-inch (6th generation) was
created, a universal `.ipa` installed, the app driven over MCP, and a full
17-screen customer journey captured at exactly 2048×2732 — the App Store
iPad 13" screenshot size, with no resize needed.

## Host

- Ubuntu 24.04, x86-64. Verified on 12 CPUs, 46 GB RAM, 1.2 TB disk
  (390 GB free). The iOS runtime alone is 27 GB unpacked, and the JIT/AOT
  image is ~2 GB more (see "JIT shared-cache cap" below).
- Install is the same as for phones:
  `curl -fsSL https://raw.githubusercontent.com/kareem-g/SimShot/main/install.sh | bash`
- The binary is `~/.local/bin/simshot` and is not on the default PATH in
  non-interactive shells; prefix `export PATH=$HOME/.local/bin:$PATH`.
- An installed copy (for example `~/.local/share/simshot/src/`) is **not**
  a git checkout — there is no `.git` there. To change the repo, clone it
  elsewhere and push from that checkout; do not edit the installed copy as
  if it were the repo.

## Runtime — the iPad reuses the iPhone runtime

Only one runtime is needed: iOS 27.2 (24B8117), 27 GB unpacked at
`~/.local/share/x86sim/runtimes/ios-27.2-24B8117-arm64`
(marker `.simshot-fetched-24B8117`). The iPad uses this exact runtime —
no separate iPad iOS download.

## Creating an iPad device

```sh
simshot setup -d ipad --model "iPad Pro (12.9-inch) (6th generation)"
```

`setup` takes `--device`, `--model` and `--fidelity fast|high`, is
re-runnable, and reuses the installed runtime (no new download expected).
The created device records identifier `iPad14,5`, class `J620`, screen
2048×2732 @ 2.0, pitch 264, and lives at
`~/.local/share/x86sim/var/device-a64-ipad`
(`model`, `name`, `runtime`, `capabilities.plist`, `sim.env`, `data/`).

### Which models are exactly 2048×2732

| Model | Identifier | Screenshot size |
|---|---|---|
| iPad Pro 12.9" 4th gen | iPad8,12 | 2048×2732 |
| iPad Pro 12.9" 5th gen | iPad13,10 | 2048×2732 |
| iPad Pro 12.9" 6th gen | iPad14,5 | 2048×2732 |
| iPad Air 13" M2 | iPad14,11 | 2048×2732 |
| iPad Air 13" M3 | iPad15,5 | 2048×2732 |
| iPad Air 13" M4 | iPad16,11 | 2048×2732 |
| iPad Pro 13" M4 | iPad16,6 | 2064×2752 |
| iPad Pro 13" M5 | iPad17,4 | 2064×2752 |

Size math: iPad 12.9" is 1024×1366 pt @ 2x = **2048×2732 px**, exactly the
App Store iPad 13" screenshot size — raw sim screenshots need no resize.
A universal build (`UIDeviceFamily [1, 2]` in `Info.plist`) renders natively
at iPad resolution, not letterboxed.

## Driving it

Select the device on every call, or set it once:

```sh
simshot -d ipad <command>
export SIMSHOT_DEVICE=ipad   # honored by all subcommands, including `mcp`
```

**MCP gotcha:** an MCP server started without `-d` / `SIMSHOT_DEVICE`
silently drives the default phone. When driving over SSH, export
`SIMSHOT_DEVICE=ipad` in the SSH command (or use a direct-call helper
that exposes swipe coordinates, fractional scroll amounts and tap
`hold_ms`).

Commands used with the iPad: `simshot -d ipad up` (boot, waits for the
home screen), `install <app>.ipa` (a device build is converted for the
simulator), `launch <bundle-id>`, `snapshot` (screen as text with `@eN`
refs), `screenshot -o /path/shot.png`, `tap @eN` / `tap x y`, `type`,
`scroll`, `swipe`, `press home`, `wait`, `apps`, `logs`, `status-bar`,
`appearance`, `erase`. Full list: `simshot --help`.

## GPU rendering (when the host has one)

"No Mac, no GPU" means no GPU is *required*. On a host that has one, the
sim can render on it: `simshot up` picks the NVIDIA GPU when NVIDIA's
driver has one, else lavapipe — see [GPU or CPU rendering](../README.md#gpu-or-cpu-rendering)
for the `--gpu` / `SIMSHOT_GPU` switch. Observed on a GeForce GTX 1650 Ti
Mobile (driver 570.86.10), with the sim launched using
`VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/nvidia_icd.json` and the `mtlvk`
process (Metal-over-Vulkan) running with `X86SIM_METAL_IN_SIM=1`
(also visible in the device's `sim.env`).

A machine that used to pin the GPU by patching x86Sim's `boot-a64.sh` to
export `VK_ICD_FILENAMES` unconditionally should make that pin a default
instead — only export it when it is not already set — or the switch cannot
choose lavapipe: the pin would override every boot.

## First boot takes a while

The first iPad boot took **~26 min on the Apple logo** before the Home
Screen appeared. iPhone first boots were ~84 s. Do not mistake the long
Apple-logo phase for a hang — `simshot -d ipad up` waits for the Home
Screen. Never run `simshot -d ipad up` twice concurrently; the second
run restarts the boot.

## JIT shared-cache cap and the AOT rebuild

The sim's JIT translator keeps a shared code cache capped at **2,000 MB**,
while the AOT JIT image is ~1,988 MB — leaving only ~10 MB of
live-translation room.

Symptoms:

- SpringBoard SIGABRT-crashing every ~24–25 s with
  `dynarmic: shared code cache full (2097152000 bytes)`, hundreds of chunks
  stale (624 of 1,542 observed).
- App launches dying the same way (SIGABRT inside
  `Dynarmic::A64::Jit::Impl::GetBlock`): the app is **not** crashing in its
  own code — the JIT translator kills it because first-run iPad code paths
  need more live-translation room than is left. The same build can run fine
  on the iPhone, whose translations are already in the shared `.live`
  cache. Reinstalling the `.ipa` does not help (identical binary, same
  translations needed).

Fix — back up the JIT image **first**, then rebuild:

```sh
# Back up the whole JIT image dir and verify the copy (stop both sims first)
cp -a ~/.cache/x86sim/jc-24B8117 ~/.cache/x86sim/jc-24B8117-backup-YYYYMMDD
diff -rq ~/.cache/x86sim/jc-24B8117 ~/.cache/x86sim/jc-24B8117-backup-YYYYMMDD

# Rebuild the AOT image for the iPad device (~10 min; X86SIM_ROOT is
# required or it dies on a missing dyld cache)
X86SIM_ROOT=$HOME/.local/share/x86sim x86sim-aot \
  --jc $HOME/.cache/x86sim/jc-24B8117 \
  --device $HOME/.local/share/x86sim/var/device-a64-ipad/data update \
  --workers 2
# Expected: exit 0, all chunks up to date, 0 stale.
```

If `update` alone leaves the image at the cap, a full `x86sim-aot build`
re-admits/evicts chunks to fit the budget (observed: 43 chunks rebuilt,
10 previously-evicted chunks re-admitted, 0 libraries over budget).
Restart the iPad with normal shared-cache settings afterwards; the Home
Screen should appear in ~2.5 min.

Last-resort fallback: `X86SIM_A64_SHARED=0` (per-thread JIT caches instead
of the shared one). Boot is ~12× slower and timed out after 900 s without
reaching the Home Screen twice — unproven for getting an app open. Use it
only if the shared-cache path is exhausted.

Sims survive under systemd units (for example
`simshot-phone-ipad.service`); stop them cleanly before touching the
cache.

## Interaction quirks

- **Keyboard-over-button trap:** dismiss the keyboard (tap neutral text)
  before tapping buttons below it.
- Typing crashes the app intermittently; relaunch recovers, login persists.
- Tapping "Go to Home" after sign-in can crash the app back to the Home
  Screen; relaunch recovers.
- OTP digit fields may not appear in the accessibility tree; typing the
  code directly works.
- Some rows can ignore taps until scrolled into a different position
  (observed on a Profile screen Settings row: 6 taps ignored, worked first
  try after scrolling) — likely a sim hit-test quirk, not an app bug.
- An iPhone-first app renders as a stretched phone UI on iPad (wide cards,
  large empty areas) unless it has a real iPad layout — judge from the
  captures.

## Verified end to end

2026-12-05: this setup captured a full 17-screen customer journey
(welcome, onboarding, login, OTP, signed in, Home, Services, service
detail, Cart, booking, profile, chat, notifications, orders, order
detail, My homes, settings) at 2048×2732, each screenshot exactly the
App Store iPad 13" size. The iPad device types already exist in
`cli/lib/devicetypes-a64.json`; x86sim itself needs no iPad-specific work.
