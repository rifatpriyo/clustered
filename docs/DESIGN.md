# oriole design rules

oriole is calm, quiet and warm: soft ivory on warm charcoal, rounded corners, ivory as the only accent, depth from 1 px edges and small surface steps rather than shadows, and short ease-out motion. When in doubt, choose the quieter option.

The name is always **oriole**, in lowercase, even at the start of a sentence. Never capitalise it in code or CSS.

These rules keep new work in that style. Most of them come from two design skills, adapted to a Windows app with its own identity:

- **Apple Design Skill** by dickwu ([github.com/dickwu/apple-design-skill](https://github.com/dickwu/apple-design-skill), MIT), which reviews a UI through Apple's Human Interface Guidelines.
- **Emil Kowalski's skills** ([github.com/emilkowalski/skills](https://github.com/emilkowalski/skills), MIT), design-engineering rules that are mostly about motion.

`src/lib/design.test.ts` fails the build on the mechanical ones: `transition: all`, ease-in curves, scaling from zero, spinners, the pointing-hand cursor on buttons, and blur.

## Where oriole parts ways with the skills

Both skills were written for other products. Where they clash with oriole or with Windows, oriole wins.

| The skill says | oriole does instead | Why |
| --- | --- | --- |
| Apple: system colours, SF Pro, 17 pt body text, 44 pt targets, title-case labels | oriole's tokens in `app.css`, Segoe UI Variable, 14 px body text, Windows sentence case, targets of at least 32 px | A Windows app with its own identity |
| Apple: no app-specific appearance setting | Keep the theme picker, with Match Windows first | People chose these themes |
| Apple: system window controls and materials (Mica, vibrancy, Liquid Glass) | oriole's own title bar on opaque charcoal. No Mica, acrylic or blur | The palette is exact, and depth comes from edges |
| Translucent bars with `backdrop-filter` | No glass anywhere | Glass never belongs in the content layer |
| Emil: soft shadows instead of borders | 1 px `--border` edges. The dropdown menu is the only surface with a shadow | Thin edges are part of the brand |
| Emil: springs, an animation library, drag gestures, floating toasts | CSS transitions, CSS keyframes for the ring, the colour fill and the icon bounce, and Svelte's `fade` | Nothing in oriole is dragged, and a floating toast would hide under the native service page |
| Emil: staggered entrances and delight in rare moments | No staggers. The welcome grid appears at once | The start screen is seen often, and calm beats lively |
| Apple: spend boldness on one signature element | Loading is shown two ways only: a service's icon **fills with its colour**, and the **ring**, the icon's chat bubble, marks files being saved and update checks | The icon itself says what is loading. Everything else stays quiet |

## Motion

### Tokens (`src/app.css`)

| Token | Value | Use |
| --- | --- | --- |
| `--ease-out` | `cubic-bezier(0.23, 1, 0.32, 1)` | Anything entering, leaving or pressed |
| `--ease-in-out` | `cubic-bezier(0.77, 0, 0.175, 1)` | Something moving from one place on screen to another (rare) |
| `--duration-fast` | 120 ms | Hover, press, and every exit |
| `--duration` | 160 ms | Enters |
| `--duration-theme` | 200 ms | The light/dark crossfade |
| `--duration-fill` | 1000 ms | A service icon filling with its colour on its first load |
| `--duration-hop` | 360 ms | The bounce of a service icon under the pointer |

`--ease-out` shares its name with Tailwind's theme variable. The `:root` value is unlayered, so it wins, and the `ease-out` utility uses the same curve.

### When to animate

- **Never** for rail navigation, switching services or panes, moving the rail to another side, opening or closing Settings and Downloads, or anything done from the keyboard. These stay instant. There is no sliding selection marker.
- **Hover:** colour only, with plain `ease`. The one exception is a service's icon, on the rail and the start screen. It bounces once when the pointer enters its tile: up 4 px at 106 %, then 1 px past rest at 98 %, then still. Only the icon moves, never the tile, badge or marker. It never loops, and never plays on keyboard focus. Downloads and Settings are not services, so they keep colour only.
- **Notices, menus and badges:** 120 to 160 ms, ease-out, opacity and at most a few pixels of movement.
- **Theme changes:** a 200 ms crossfade, only when the brightness flips (Paper to a dark theme or back). Dark to dark is instant, and start-up never fades.
- Never animate the notice strip's height. Each frame would resize the native service page under it.

### How

- Exits are faster than enters.
- List the properties you transition. Never `transition: all`.
- Nothing grows from `scale(0)`. Menus start at 95 %.
- Never use `ease-in`. It starts slowly, at the moment people are watching.
- Press feedback: tiles scale to 0.97, theme cards to 0.98, buttons to 0.97. Caption buttons only change colour, as Windows' do.
- Hover styles apply only under `@media (hover: hover) and (pointer: fine)`, so a tapped tile doesn't stay lit on a touch screen. Tailwind's `hover:` variant already does this.
- Under reduced motion nothing scales, slides or spins. Opacity changes stay, including the crossfade.

## Loading a service

`src/lib/components/shell/ServiceIconFill.svelte` shows a service opening for the first time, on its rail tile and beside "Opening…" on the start screen.

- It starts on the click, with no delay. The icon turns black and white at 70 % opacity, and a coloured copy rises over it from bottom to top in 1 s.
- The fill is a fixed 1 s, not real progress. It always finishes, even if the service is ready sooner. If loading takes longer, the coloured icon breathes between 100 % and 65 % opacity, and settles at the end of a breath.
- A service that is already loaded, opened before or preloaded, switches at once with no fill. Rust answers that through `is_service_loaded`.
- A failure or a newer click puts the icon back to normal at once.
- Under reduced motion the colour fades in over the same second and then holds still. In a Windows contrast theme the icon keeps its colour.

## The ring

`src/lib/components/brand/ProgressRing.svelte` marks files being saved, on the Downloads tile and in the Downloads list, and an update being checked or installed in About. Service tiles never use it. It is a round-capped arc travelling around a faint track, in `--primary`. It is always `aria-hidden`; the text or `aria-busy` beside it carries the meaning.

- It fades in after 200 ms, so work that finishes sooner shows nothing.
- Under reduced motion it holds still and pulses its opacity over 1.6 s, so it never looks stalled.
- In a Windows contrast theme it draws in `Highlight`.

## The rail

The rail sits on the left, top, right or bottom of the window, chosen in Settings and applied through `data-rail` on `<html>`. The title bar is always at the top.

- Its contents, their order and its place in the DOM are the same on every side, so Tab order never changes.
- Its 1 px edge always faces the content. The selected marker sits in the outer gutter, on the window's edge. Tooltips open toward the content.
- On the top and bottom the services scroll sideways, with an ordinary mouse wheel too, and Downloads and Settings stay at the far end.
- Moving the rail is instant. The content area can move without changing size, so `App.svelte` reports its bounds again for the native service page.

## The unread dot

While any service has something unread, a dot sits on the lower right of the taskbar icon and on the corner of the tray icon.

- It is amber, `#F5A524`, with a thin charcoal outline, `#1C1916`, so it shows on light and dark taskbars. It is the same in every theme, because the taskbar follows Windows, not oriole.
- It is drawn in Rust (`src-tauri/src/taskbar.rs`), not from a token or an image file. Windows takes the overlay as an icon from native code, so nothing in the page can draw it.
- It says only that something is new. Counts stay on the rail and in the tray tooltip. It never blinks, and the taskbar button never flashes.

## Pointer and shape

- Buttons use the arrow cursor, as Windows does. The pointing hand is for links only. A busy tile shows `progress`.
- **Concentric corners:** when a rounded shape sits 8 px or less inside another, its radius is the outer radius minus the gap. Theme previews use `calc(var(--radius) - 8px)` inside 8 px of card padding; menu items use `--radius-lg` minus the menu's 4 px padding.
- Icons are Lucide at `strokeWidth` 1.75 above 16 px and 2 at 16 px and below.

## Type

| Token | Size | Use |
| --- | --- | --- |
| `--text-title` | 30 px | Pane titles |
| `--text-display` | 24 px | The welcome heading |
| `--text-wordmark` | 20 px | The name in About |
| `--text-heading` | 16 px | Section headings |
| `--text-body` | 14 px | Body text, labels, the title bar name |
| `--text-secondary` | 13 px | Help text, group headings |
| `--text-caption` | 12 px | Meta lines, column labels |
| `--text-badge` | 11 px | Unread counts |

- Tracking: −0.02em at 20 px and above, 0 below.
- Line height: 1.2 for headings, 1.45 for body text.
- `h1` and `h2` use `text-wrap: balance`. Help paragraphs use `text-wrap: pretty` and stop at `65ch`.
- Sentence case everywhere, including group headings. No uppercase labels.
- A long file name loses the middle of its stem and keeps its extension.

## Colour

- Use tokens only. The Windows close-button red in `TitleBar.svelte` is the one raw colour in a component.
- Small muted text (12 to 13 px) reaches 7:1 on the background and on cards in oriole and Paper. `themes.test.ts` checks it.
- When oriole is in the background, the title bar dims to `--muted-foreground`, as Windows' own captions do.

## Behaviour

- A switch changes on the click and its save is queued (`src/lib/saveQueue.ts`). Clicks are never ignored. A failed save rolls back only that switch.
- A successful download's toast leaves after 8 s, paused while it is hovered or focused, and while oriole is not the active window. A failure stays until it is dismissed.
- Errors say what went wrong and how to fix it, using names people see on screen. A failed load offers Try again.
- Nothing the shell draws may float over a visible service page.
