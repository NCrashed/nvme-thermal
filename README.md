# NVMe Thermal

System tray monitor for NVMe drive temperature.

- Two-digit live temperature reading rendered directly on the tray icon
- Color-coded by severity (green → yellow → orange → red)
- Desktop notification when temperature crosses the drive's critical threshold
- Tracks the per-session peak temperature
- Optional autostart at login
- Pinned to a specific NVMe controller (e.g. `nvme0`) so external drives in USB enclosures don't confuse it

## Why

Modern NVMe drives throttle aggressively when they get hot. Under sustained load, especially when the drive is near-full and the system's thermal solution is weak, throttling manifests as random UI freezes and slow builds that are easy to mistake for "the SSD is dying" or "the system needs a reboot". The SMART log will confirm it after the fact (rising `Warning Temperature Time`, growing `Thermal Management T1/T2` counters), but by then the damage to the afternoon is done.

This widget surfaces the temperature in the tray in real time so you notice the throttling as it starts, not hours later in `nvme smart-log`.

## How It Works

- **Source**: reads `/sys/class/hwmon/hwmon*/temp1_input` (and `temp1_max`,
  `temp1_crit` for thresholds). No root, no `smartctl`, no `nvme-cli`.
- **Device pinning**: walks `/sys/class/hwmon/*`, picks the entry whose `name`
  is `nvme` *and* whose `device` symlink resolves to the requested controller
  (e.g. `nvme0`). Other NVMe devices that appear later (USB enclosures, hot-
  plugged drives) are ignored.
- **Levels**:
  - `Ok`       — below `temp1_max - 15°C` (green)
  - `Warm`     — within 15°C of `temp1_max` (yellow)
  - `Hot`      — at or above `temp1_max` (orange)
  - `Critical` — at or above `temp1_crit` (red)
- **Notifications** fire on transition *into* `Critical` and again when the
  drive returns to `Warm`/`Ok`. A 60-second cooldown prevents spam when the
  temperature oscillates around the threshold.
- **Tray protocol**: StatusNotifierItem via D-Bus, same as `awg-tray`. Needs an
  SNI host (KDE Plasma works out of the box; on GNOME, install the
  AppIndicator extension).

## Building

With Nix:

```sh
nix build .
# binary in ./result/bin/nvme-thermal
```

With Cargo (inside the dev shell):

```sh
nix develop
cargo build --release
# binary in ./target/release/nvme-thermal
```

## Installation

Install into your user profile (stable path for autostart):

```sh
nix profile install .
# binary at ~/.nix-profile/bin/nvme-thermal
```

Or wire it into your NixOS / home-manager config as a flake input:

```nix
# flake inputs
nvme-thermal.url = "path:/home/user/dev/nvme-thermal";

# system config
environment.systemPackages = [ inputs.nvme-thermal.packages.${system}.default ];
```

## Usage

```sh
nvme-thermal                       # monitor nvme0, poll every 5s
nvme-thermal --device nvme1        # monitor a different controller
nvme-thermal --interval 2          # faster polling
```

Tray menu:

- **Now** / **Peak** / **Warning at** / **Critical at** — informational rows
- **Reset peak** — clear the session high-water mark
- **Autostart** — toggles `~/.config/autostart/nvme-thermal.desktop`
- **Quit**

Hover the tray icon for a tooltip with the full state on one line.

## Autostart

The "Autostart" menu item writes an XDG-autostart desktop entry containing the absolute path to the running executable. Any major desktop environment (GNOME, KDE, XFCE, …) will pick it up at login.

Tip: toggle "Autostart" from a stable binary path (`~/.nix-profile/bin/...` or `./result/bin/...`) rather than from `cargo run` in `target/debug` — otherwise the desktop entry will point at a `target/` path that may move or disappear.

If you rebuild via `nix build` and the store hash changes, re-toggle "Autostart" once to refresh the recorded path. Installing via `nix profile install` avoids this entirely because `~/.nix-profile/bin/` is stable across rebuilds.

## Troubleshooting

- **Icon doesn't appear**: your desktop environment doesn't have an SNI host.
  On GNOME, install and enable the AppIndicator extension. On KDE/XFCE/Cinnamon
  this is built in.
- **`no hwmon entry found for device "nvme0"`**: list controllers with
  `ls /sys/class/nvme/` and pass the correct one via `--device`.
- **Notifications don't show up**: the binary uses `notify-rust`, which talks
  to `org.freedesktop.Notifications`. Make sure a notification daemon is
  running (`dunst`, `mako`, or the one built into your DE).
