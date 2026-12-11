# Oriole design rules

Oriole is calm, quiet and warm: soft ivory on warm charcoal, rounded corners, ivory as the only accent, depth from 1 px edges and small surface steps rather than shadows, and short ease-out motion. When in doubt, choose the quieter option.

These rules keep new work in that style. Most of them come from two design skills, adapted to a Windows app with its own identity:

- **Apple Design Skill** by dickwu ([github.com/dickwu/apple-design-skill](https://github.com/dickwu/apple-design-skill), MIT), which reviews a UI through Apple's Human Interface Guidelines.
- **Emil Kowalski's skills** ([github.com/emilkowalski/skills](https://github.com/emilkowalski/skills), MIT), design-engineering rules that are mostly about motion.

`src/lib/design.test.ts` fails the build on the mechanical ones: `transition: all`, ease-in curves, scaling from zero, spinners, the pointing-hand cursor on buttons, and blur.

## Where Oriole parts ways with the skills

Both skills were written for other products. Where they clash with Oriole or with Windows, Oriole wins.

| The skill says | Oriole does instead | Why |
| --- | --- | --- |
| Apple: system colours, SF Pro, 17 pt body text, 44 pt targets, title-case labels | Oriole's tokens in `app.css`, Segoe UI Variable, 14 px body text, Windows sentence case, targets of at least 32 px | A Windows app with its own identity |
| Apple: no app-specific appearance setting | Keep the theme picker, with Match Windows first | People chose these themes |
| Apple: system window controls and materials (Mica, vibrancy, Liquid Glass) | Oriole's own title bar on opaque charcoal. No Mica, acrylic or blur | The palette is exact, and depth comes from edges |
| Translucent bars with `backdrop-filter` | No glass anywhere | Glass never belongs in the content layer |
| Emil: soft shadows instead of borders | 1 px `--border` edges. The dropdown menu is the only surface with a shadow | Thin edges are part of the brand |
| Emil: springs, an animation library, drag gestures, floating toasts | CSS transitions, CSS keyframes for the ring, and Svelte's `fade` | Nothing in Oriole is dragged, and a floating toast would hide under the native service page |
| Emil: staggered entrances and delight in rare moments | No staggers. The welcome grid appears at once | The start screen is seen often, and calm beats lively |
| Apple: spend boldness on one signature element | The signature is the **ring**, the icon's chat bubble, used as the only loading indicator | One signature, everything else quiet |

## Motion

### Tokens (`src/app.css`)

| Token | Value | Use |
| --- | --- | --- |
| `--ease-out` | `cubic-bezier(0.23, 1, 0.32, 1)` | Anything entering, leaving or pressed |
| `--ease-in-out` | `cubic-bezier(0.77, 0, 0.175, 1)` | Something moving from one place on screen to another (rare) |
| `--duration-fast` | 120 ms | Hover, press, and every exit |
| `--duration` | 160 ms | Enters |
| `--duration-theme` | 200 ms | The light/dark crossfade |

`--ease-out` shares its name with Tailwind's theme variable. The `:root` value is unlayered, so it wins, and the `ease-out` utility uses the same curve.

### When to animate

- **Never** for rail navigation, switching panes, opening or closing Settings and Downloads, or anything done from the keyboard. These stay instant. There is no sliding selection marker.
- **Hover:** colour only, with plain `ease`.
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

## The ring

`src/lib/components/brand/ProgressRing.svelte` is Oriole's only loading indicator: a round-capped arc travelling around a faint track, in `--primary`. It is always `aria-hidden`; the text or `aria-busy` beside it carries the meaning.

- It fades in after 200 ms, so work that finishes sooner shows nothing. Welcome's "Opening…" line does the same.
- Under reduced motion it holds still and pulses its opacity over 1.6 s, so it never looks stalled.
- In a Windows contrast theme it draws in `Highlight`.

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
- Small muted text (12 to 13 px) reaches 7:1 on the background and on cards in Oriole and Paper. `themes.test.ts` checks it.
- When Oriole is in the background, the title bar dims to `--muted-foreground`, as Windows' own captions do.

## Behaviour

- A switch changes on the click and its save is queued (`src/lib/saveQueue.ts`). Clicks are never ignored. A failed save rolls back only that switch.
- A successful download's toast leaves after 8 s, paused while it is hovered or focused, and while Oriole is not the active window. A failure stays until it is dismissed.
- Errors say what went wrong and how to fix it, using names people see on screen. A failed load offers Try again.
- Nothing the shell draws may float over a visible service page.
