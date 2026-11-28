<h1 align="center">Lucidpress Pro - Brand Template Design Suite for Windows 10/11</h1>

<p align="center"><i>Lucidpress Pro is a drag-and-drop design application for brochures, flyers, and social posts, backed by shared brand kits and multi-format export. This page documents requirements, configuration paths, shortcut bindings, CLI options, and known Windows-specific fixes. It is written for designers, marketing operations staff, and IT administrators who deploy the app across managed Windows 10/11 fleets.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-44cc11?style=flat&labelColor=24292e" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-8957e5?style=flat&labelColor=24292e" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Lucidpress Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://querycommitbyte.github.io/lucidpress-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#format-comparison">Format Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Lucidpress Pro installs as a desktop canvas editor that syncs brand assets through a local cache and an optional workspace connection. Exports are handled by an embedded print pipeline rather than a browser print dialog.

### What It Does

Composes single-page and multi-page layouts from templates or a blank canvas, applies locked brand kit elements (colors, fonts, logos), and outputs press-ready PDF/X or rasterized social formats. Pages can be published to the web as a hosted viewer link or exported as a self-contained bundle.

### Who It Is For

Marketing teams producing recurring collateral, franchise operators working from a locked brand kit, and print shops that receive Lucidpress source files and need to preflight them before plate output. Administrators use the machine-wide policy file to pin templates and disable cloud sync in restricted environments.

### What Ships in the Build

The installer deploys the main editor executable, a headless export helper (`lucidpress-cli.exe`), the bundled template library, default ICC profiles for the two supported CMYK output intents, and a font subset for kit typography. A separate MSIX package is available for Intune and Group Policy deployment.

## Requirements

| Spec | Minimum | Recommended |
| --- | --- | --- |
| OS | Windows 10 version 1809 (x64) | Windows 11 22H2 or later |
| CPU | 2 cores, 2.0 GHz | 4 cores, 2.8 GHz or faster |
| RAM | 4 GB | 16 GB (large multipage brochures) |
| Display | 1366 x 768, 100% scaling | 1920 x 1080, 125% scaling, GPU-accelerated canvas |
| Storage | 2.5 GB free on system volume | 10 GB free on an SSD, plus scratch space for exports |
| Export pipeline | PDF 1.4 output, sRGB only | PDF/X-4 with embedded ICC, CMYK preflight enabled |

## Key Features

* **Brand Kit Locking** , pins palette, typography, and logo assets so editors cannot override approved values without a kit unlock token.
* **Template Library** , loads 400+ layout presets filtered by trim size, bleed, and fold type.
* **Print Preflight** , flags low-resolution images, missing bleeds, and RGB objects before PDF/X export.
* **Web Publishing** , pushes a layout to a hosted viewer URL with revision history and an optional password gate.
* **Shared Workspaces** , syncs assets and comments across seats through a workspace connection configured at first sign-in.
* **Batch Export** , renders a folder of source files to PDF or PNG through the CLI helper without opening the editor.
* **Canvas Snapping** , aligns objects to grid, bleed, and safe-area guides with adjustable tolerance.
* **Version Rollback** , restores any autosaved revision from the last 30 days from the local revision store.

## Configuration

| Path | Purpose |
| --- | --- |
| `%APPDATA%\LucidpressPro\settings.json` | Per-user preferences: theme, autosave interval, canvas snapping, update channel |
| `%APPDATA%\LucidpressPro\keybinds.json` | User shortcut overrides; merged over the default binding table |
| `%LOCALAPPDATA%\LucidpressPro\Cache\` | Rendered canvas tiles, thumbnail cache, and font subset cache |
| `%LOCALAPPDATA%\LucidpressPro\Revisions\` | Autosave revision store used by version rollback |
| `%PROGRAMDATA%\LucidpressPro\Policy\policy.json` | Machine-wide administrator policy: pinned templates, cloud sync toggle, telemetry |
| `%PROGRAMDATA%\LucidpressPro\Profiles\` | Installed ICC output profiles for PDF/X export intents |

| Setting | Default | Notes |
| --- | --- | --- |
| `editor.autosaveIntervalSec` | `120` | Range 30 to 900; revision store prunes entries older than 30 days |
| `editor.snapTolerancePx` | `6` | Canvas snapping distance in device pixels at 100% zoom |
| `export.defaultIntent` | `PDF/X-4` | Alternatives: `PDF/X-1a`, `PDF 1.7`, `PNG`, `JPG` |
| `export.embedIcc` | `true` | Must stay enabled for any PDF/X intent; ignored for raster output |
| `update.channel` | `stable` | Options: `stable`, `beta`; beta receives preflight engine updates first |
| `telemetry.enabled` | `true` | Disabled machine-wide by `policy.json` when set to `false` |
| `sync.autostart` | `false` | Starts the workspace sync agent with Windows sign-in |

## Format Comparison

| Export Target | Max Resolution | Color Space | Preflight | When to Pick |
| --- | --- | --- | --- | --- |
| PDF/X-4 | Vector, 2400 dpi raster limit | CMYK + spot, ICC embedded | Full | Commercial print, plate output |
| PDF/X-1a | Vector, 2400 dpi raster limit | CMYK, flattened transparency | Full | Legacy print workflows |
| PDF 1.7 | Vector | sRGB or CMYK passthrough | Partial | Office distribution, internal review |
| PNG | 300 dpi at trim size | sRGB, 8-bit | None | Social posts, web hero images |
| Hosted Web Viewer | 1440 px viewport | sRGB | None | Live links, client approval rounds |

## Keyboard Shortcuts

| Action | Shortcut |
| --- | --- |
| New document from template | `Ctrl+N` |
| Place image or asset | `Ctrl+Shift+P` |
| Toggle brand kit panel | `Ctrl+Shift+B` |
| Run print preflight | `Ctrl+Shift+F` |
| Export with last-used preset | `Ctrl+E` |
| Export As (choose intent) | `Ctrl+Shift+E` |
| Toggle safe-area and bleed guides | `Ctrl+;` |
| Group selected objects | `Ctrl+G` |
| Publish to web viewer | `Ctrl+Shift+U` |
| Force sync workspace now | `Ctrl+Alt+S` |

## Command-Line Options

| Flag | Argument | Purpose |
| --- | --- | --- |
| `--export` | `<input.lpres>` | Renders a source file to the target format without opening the editor |
| `--format` | `pdfx4\|pdfx1a\|pdf\|png\|jpg` | Selects the export intent for the render |
| `--out` | `<path>` | Output file or directory; created if missing |
| `--profile` | `<name>` | Applies a named ICC output profile from `%PROGRAMDATA%\LucidpressPro\Profiles` |
| `--preflight` | `strict\|warn\|off` | Controls whether preflight errors abort the export |
| `--batch` | `<folder>` | Walks a folder and exports every `.lpres` file with the given flags |
| `--kit` | `<kit-id>` | Binds the render to a specific brand kit revision |
| `--log-level` | `error\|warn\|info\|debug` | Sets verbosity for the helper's log output |

```bash
lucidpress-cli.exe --batch "D:\Campaigns\Q3" --format pdfx4 --out "D:\Print\Q3" --preflight strict --log-level info
```

| Exit Code | Meaning |
| --- | --- |
| `0` | Export completed and passed preflight |
| `2` | Preflight warnings only, output written |
| `4` | Preflight errors, export aborted |
| `8` | Input file missing or unreadable |
| `16` | Brand kit revision not found or locked |

## Troubleshooting

### PDF/X export fails with a color space error

Preflight aborts because an object remains in RGB or an image lacks an embedded profile.

1. Open the document and run `Ctrl+Shift+F` to list offending objects.
2. Convert flagged images to the target CMYK profile from the Image panel.
3. Confirm `export.embedIcc` is `true` in `settings.json`.
4. Re-run the export; if it still aborts, check the log at `%LOCALAPPDATA%\LucidpressPro\Cache\export.log`.

### Brand kit panel shows a locked kit and no assets

The workspace connection reached a kit revision that the seat token cannot read.

1. Open Settings, then Workspace, and click Refresh Kit.
2. Confirm the seat token matches the kit's assigned group in the admin console.
3. Force a sync with `Ctrl+Alt+S` and reopen the kit panel.
4. If the kit was re-keyed, re-authenticate the workspace connection.

### Canvas renders blank tiles on high-DPI displays

The tile cache fails to invalidate after a display scaling change.

1. Close the editor completely, including the tray agent.
2. Delete the contents of `%LOCALAPPDATA%\LucidpressPro\Cache\`.
3. Set display scaling to a single value across all monitors, then relaunch.
4. If tiles remain blank, disable GPU canvas acceleration in Settings, then Performance.

### Hosted web publish returns an auth error

The publish token expired or the workspace disabled external publishing.

1. Sign out and back in to refresh the publish token.
2. Verify that publishing is enabled for the workspace in the admin console.
3. Retry with `Ctrl+Shift+U`; capture the correlation ID shown in the error dialog.
4. Provide the correlation ID to workspace support if the error persists.

## FAQ

### Can brand kits be edited offline?

Yes. Kit edits made offline are queued in the local revisions store and reconciled on the next sync. Conflicts surface as a diff prompt when the same kit element was changed on two seats.

### Does the CLI helper need the full editor installed?

No. `lucidpress-cli.exe` ships with the same installer but runs standalone when the editor is uninstalled, provided the ICC profiles and font subset remain in `%PROGRAMDATA%\LucidpressPro`.

### How do I pin templates for a managed fleet?

Place a `policy.json` in `%PROGRAMDATA%\LucidpressPro\Policy` with the pinned template IDs and set `cloudSync` to the required state. The MSIX package honors the same policy file through Intune.

## Notes

Lucidpress Pro is a product of Lucid Software Inc. Windows, Intune, and Group Policy are trademarks of Microsoft Corporation. ICC profile names are referenced for interoperability only; all other trademarks belong to their respective owners.