# Oriole brand files

Oriole's icon is a soft ivory bird perched on a round chat bubble, on a warm charcoal tile. The bubble doubles as the letter O. These are the source files. The app's own copies live in `src-tauri/icons/` (Windows icon, notification icon, installer art) and in `src/lib/components/brand/OrioleMark.svelte` (the mark inside the app).

| File | Use |
| --- | --- |
| `oriole-app-icon.svg` | Master app icon, for 48 px and up. |
| `oriole-app-icon-small.svg` | Tuned icon for 32 px and below: a bigger glyph and heavier ring, with no wing or eye. |
| `oriole-mark.svg` | The bird and bubble without the tile, for dark surfaces. |
| `oriole-mark-dark.svg` | The same mark for light surfaces such as Paper. |
| `oriole-app-icon-1024.png` | Full-size PNG for websites, store listings and social images. |

## Colours

| Role | Colour | Where it comes from |
| --- | --- | --- |
| Tile (warm charcoal) | `#1C1916` | Icon background |
| Edge | `#2B2622` | 1 px tile outline |
| Ivory glyph | `#E4DCD0` | The bird and bubble |
| Ink (glyph on light surfaces) | `#29231E` | `oriole-mark-dark.svg` |
| Paper | `#F7F3EB` | The light surface the dark mark sits on |

## Rules

- Use the master icon from 48 px up and the small icon at 32 px and below. `src-tauri/icons/icon.ico` already holds both.
- Inside the app, use the mark on a surface, not the tiled icon. `OrioleMark.svelte` follows the theme's colours.
- Never recolour, stretch, outline or add effects to the app icon.
- The mark never replaces or decorates a service's own logo.
- Write the name **Oriole** in anything a person reads. Use lowercase `oriole` only in ids, package names, file names and storage keys.

## In the app

How the app itself looks and moves (motion, the progress ring, type, corners and contrast) is covered in [`docs/DESIGN.md`](../DESIGN.md).
