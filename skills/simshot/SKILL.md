---
name: simshot
description: Test and drive iOS apps in an iOS simulator on a Linux machine with the simshot CLI. Use when asked to run, test, check or demo an iOS app (.ipa or simulator .app), reproduce an iOS bug, or look at an iOS screen, and the machine is Linux with simshot installed.
---

# simshot

`simshot` runs Apple's iOS simulator runtime on Linux (through x86Sim) and drives it from the command line.
Every command takes `--device NAME` (default `p`, or `$SIMSHOT_DEVICE`).

## The loop

1. `simshot status`: is a phone running? If not, `simshot up` (15-40 s).
2. `simshot install path/to/App.ipa` (or a simulator `.app`, a `.tar.gz` or `.zip` holding one such as an EAS Build artifact, or an http(s) URL of any of these), then `simshot launch <bundle id>` (add `--env KEY=VALUE` and `-- -arg value` to pass environment variables and launch arguments).
   `simshot apps` lists installed apps and their bundle ids.
3. `simshot snapshot`: read the screen. One element per line:
   `@e4 button "Sign in" id="login.submit" (201,640)`: reference, role, label, value/id, center point.
4. Act:
   - `simshot tap @e4` (reference from the last snapshot), `simshot tap "Sign in"` (text), `simshot tap 201 640`
     (screen points)
   - `simshot type "me@example.com"`: tap the field first; `\n` presses Return
   - `simshot scroll down` (shows what is below), `simshot swipe x1 y1 x2 y2`
   - `simshot press home`
   - `simshot open https://example.com` or a deep link
5. `simshot wait "Welcome" --timeout 20` instead of sleeping; `--gone` waits for something to disappear.
6. Snapshot again after every action: references change when the screen does.

## Tips

- Prefer `snapshot` over `screenshot`; use `screenshot -o screen.png` to check visual details or to show a human.
- System alerts (permission prompts) appear first in the snapshot; answer them with `tap "Allow"` or
  `tap "Don't Allow"`.
- A tap on an element that does not react: check it is not `disabled` in the snapshot, or scroll it into view.
- App Store downloads are encrypted and cannot be installed; use an Ad Hoc / Development export or a simulator
  build.
- To give an app documents to open, `simshot files push report.pdf --to Inbox` copies them into the Files app's
  On My iPhone (`files ls`, `files rm` to check and clean up); then pick them in the app's document picker.
- `simshot pool take` hands out an already booted phone when several agents share a machine; give it back with
  `simshot pool release NAME`.
- `simshot screenshot --compare baseline.png --diff diff.png` checks for a visual change (exit 1 on a mismatch);
  `simshot env --appearance light --status-bar-time 9:41` first makes the screen repeatable.
- `simshot artifacts collect DIR --bundle-id ID` saves the screen, its text, the app's logs and the phone's state
  when reporting a bug.
- Foldables: `simshot fold`, `simshot unfold`, `simshot hinge 90` (or `simshot hinge` to read the angle)
  on an iPhone Duo; `screenshot --display 2` and `tap --display 2 X Y` capture and tap the inner display.
- `simshot serve` streams the screen to a browser page; `--display 2` streams a foldable's inner display and
  `--view-only` makes the page watch-only (no input back to the phone).
- As an MCP server (`simshot mcp`) the same commands are tools, and actions return the next snapshot.

## A real Mac (when Xcode or Apple's own Simulator is needed)

If `simshot mac status` lists a Mac (docs/MAC.md), it is a real macOS 26 VM on this machine:

- `simshot mac -m NAME up` boots it and waits for SSH; `simshot mac -m NAME ssh 'xcodebuild -version'` runs
  commands there (passwordless sudo).
- Its screen: `simshot mac -m NAME snapshot` (OCR text with `@e` references), `click @e3` or `click "Terminal"`,
  `type "text\n"`, `key cmd+space`, `screenshot -o mac.png`.
- With Xcode installed, `simshot mac -m NAME sims pool 2` boots simulators, and every phone command takes
  `-d 'mac:NAME/simshot 1'` to act on Apple's Simulator there instead of an x86Sim phone.
- `simshot mac install` and `simshot mac xcode` accept Apple's licenses for macOS and Xcode, so the first time they
  ask for a confirmation. Ask your user to confirm it; don't pass `--accept-apple-licenses` for them.
