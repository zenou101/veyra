# Veyra design system

One token file (`src/Veyra.UI/Theme/Tokens.xaml`) drives every page. Pages reference resource keys, never
raw colours, so a change to a token changes the whole app.

## Principles
- Neutral charcoal surfaces; one restrained accent used only for primary actions, the active nav marker,
  selected items, slider fill and toggle "on". Status colours (success, warning, danger) are for status only.
- Flat fills. No gradients, glows, drop shadows or glass. Borders are used only for input fields and
  focus; panels, chips and buttons separate by tone.
- Nothing decorative runs in the background. The user-chosen background picture and backdrops
  (Customize page) still work and are off by default.

## Tokens
| Token | Value | Use |
| --- | --- | --- |
| Bg | `#0F0F11` | window, page area |
| Surface | `#161618` | panels |
| SurfaceRaised | `#1D1D20` | buttons, chips, cards inside panels |
| SurfaceHover | `#252529` | hover, slider/toggle track |
| Inset | `#111113` | inputs, inset blocks |
| Text / Muted / Faint | `#ECECEE` / `#A2A2AB` / `#888892` | primary, secondary, hints |
| Accent / AccentBright | `#6BB9D6` / `#92D0E6` | the single accent |
| Success / Warning / Danger | `#5CC8A0` / `#E0B060` / `#E5757F` | status only |

Contrast (WCAG) on Surface: Text 15.3, Muted 7.1, Faint 5.2, Accent 8.2. Faint on SurfaceRaised is 4.8.

Radii: 6 (badges), 8 (buttons, inputs, chips), 12 (panels). Spacing grid: 4/8/12/16/24/32; page margin 32.
Type (one family: Segoe UI Variable where installed, else Segoe UI; no monospace; ideal text formatting for even letter spacing): page title 24 semibold, panel title 16, section title 13 semibold, body 13,
caption 12.5, hint 11.5. Motion: 120 ms / 180 ms, ease-out; page fade on navigation, toggle thumb slide.

## Components
`PrimaryButton` (one per view), `SecondaryButton` (default), `GhostButton`, `DangerButton`, `IconButton`;
`ToggleSwitch`, `Slider`, `TextBox` (placeholder text through the `Tag` property), `Chip` list items,
`Panel`/`Card`, `Badge`, `SegmentRadio`. Every interactive control has hover, pressed, disabled and a
keyboard focus ring in the accent colour.

## Scope
The sidebar holds Display (saturation, gamma, brightness, contrast, temperature, saved looks), Customize and More.
The Resolution, Monitor, Crosshair and Profiles pages are no longer reachable; their code is left in place.
The crosshair hotkey and tray entry are removed.

## Compatibility notes
The old gradient and glow brush keys still exist (now flat) so no page breaks. `AppearanceService`
applies the Customize page's panel opacity to the same neutral surface tone.

## Verified at
1280x820 and the 1040x680 minimum window, 100% display scaling, on Windows 10 22H2. Other scaling
factors (125/150/200%) were not tested; WPF PerMonitorV2 scaling is declared in `app.manifest`.
