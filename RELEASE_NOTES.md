# Veyra 1.1.0

**Display and colour control for Windows, with a way back.**

Veyra is a calibration tool, not a game booster: it changes how a display looks, never how a
game performs, and it does not inject into games or touch anti-cheat systems.

## Highlights

- A new, flatter dark interface: neutral charcoal surfaces, one soft-blue accent used only for
  actions and active states, consistent corner radii and spacing, and a short fade when you
  change page. The design tokens are documented in `docs/DESIGN.md`.
- One type family throughout, with evenly spaced text. The monospace face is gone.
- Veyra is now focused on colour. The sidebar holds **Display**, **Customize** and **More**.
- Display keeps driver saturation, gamma, brightness, contrast, temperature, blacks, highlights,
  red tint and saved looks, and gains a **Monitor hardware** panel with the monitor's own
  brightness and contrast over DDC/CI. The panel is hidden on monitors that do not expose them.
- Inputs show placeholder text, and hint text wraps instead of being clipped.

## Changed

- The Resolution, Monitor, Crosshair and Profiles pages are removed from the app, together with
  the tray "Toggle crosshair" item and its global shortcut. Saved looks, settings and profiles
  already on disk are left untouched.
- **Restore original** now also puts the monitor's hardware brightness and contrast back to the
  values read before Veyra first changed them. A contrast reading of 0 is never written back.
- Customize keeps its background picture, soft and petal backdrops, Default and Slate panels and
  panel opacity, recoloured to match the new palette.

## Fixed

- The page subtitle was indented about 90 px on every page.
- Crosshair style descriptions, the Fine-tune hint, the resolution figure and the shortcut fields
  could be clipped or overlap at the minimum window size. The shortcut fields now sit beside
  their labels and errors appear below them.
- Faint text now meets a 4.5:1 contrast ratio on panels.

## Download

- **`Veyra-Portable-1.1.0-x64.zip`** — self-contained Windows x64 build. Extract it and run
  `Veyra.exe`; no installer or administrator rights are required.
- **`SHA256SUMS.txt`** — checksum for the release asset. Verify with
  `Get-FileHash .\Veyra-Portable-1.1.0-x64.zip -Algorithm SHA256`.

There is no MSI for 1.1.0.

## Requirements

- Windows 10 22H2 or later, x64.
- No .NET runtime install is needed.

The binaries are unsigned, so Windows SmartScreen may warn on first launch.

## Verification

- 56 unit tests pass across Core, Storage, Display and Games.
- Display, Customize and More were launched and inspected at 1280x820 and at the 1040x680
  minimum window, at 100% display scaling.
- Not verified: 125%, 150% and 200% display scaling, the Keep/Revert dialog in the new theme, and
  the Customize background picture and backdrop settings after the recolour.
- Verified on an AMD Radeon RX 7800 XT, Ryzen 7 5700X, 16 GB RAM, Windows 10 22H2 x64.

## Known limitations

- NVIDIA Digital Vibrance is implemented but was not tested on NVIDIA hardware.
- Intel driver saturation is not implemented; Intel users get the Windows ramp controls.
- DDC/CI support varies by monitor and adapter. The LS24AG32x used for testing reports its
  contrast unreliably, so the hardware contrast slider may show a wrong starting value.
- HDR capability is read but HDR switching is not offered.
- Windows 11, hybrid laptops and multi-GPU systems are not verified.

## Licence

Veyra is free software licensed under the **GNU General Public License v3.0 or later**.
See [LICENSE](https://github.com/zenou101/veyra/blob/main/LICENSE).

Copyright © 2026 zenou101. Veyra is not affiliated with AMD, NVIDIA, Intel or Microsoft.
