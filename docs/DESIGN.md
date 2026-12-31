# DiskSight's look

How the desktop app looks and behaves, for anyone (or any tool) changing
it. The values live in [`themes.css`](../crates/app/ui/src/lib/themes.css)
(colours) and [`app.css`](../crates/app/ui/src/app.css) (everything
shared); this page says how to use them. If the two disagree, the CSS is
right and this page needs fixing.

DiskSight is a measuring instrument: calm, dense, exact. People open it
when they are worried about their files. Nothing decorates; colour means
something.

## Colour

Never write a colour in a page. Use a variable, so all 12 themes work.

| Use | Variable | Instrument |
| --- | --- | --- |
| Page, side panes, raised blocks | `--bg`, `--sidebar`, `--card` | `#1a1b1b`, `#141515`, `#1f2020` |
| Text, secondary text | `--text`, `--weak` | `#ecebe6`, `#9a9a94` |
| Lines, empty part of a bar | `--line`, `--track` | from `#3b3d3c`, `#343636` |
| The one main button, selection | `--accent`, `--on-accent`, `--accent-soft` | `#ecebe6`, `#141515`, `#2b2d2d` |
| Good, warning, failing | `--green`, `--yellow`, `--red` | `#5fb878`, `#e0a526`, `#f0665a` |
| Kinds of files | `--cat-0` … `--cat-7` | muted |
| Kinds of partitions | `--part-*` | muted |

- Green, yellow and red are only for status. Red is also for anything
  that erases.
- Never by colour alone: status has a word or a sign next to it.
- Text has a contrast of at least 4.5:1 against what is behind it, in
  every theme. Coloured text on its own tint is mixed towards `--text`
  (see `.pill`).

## Type

- Text: Inter, then the system's font. Numbers, device names and column
  heads: `--mono`.
- Sizes: `--fs-xs` 11, `--fs-sm` 12.5, `--fs` 13.5, `--fs-lg` 15,
  `--fs-xl` 20, `--fs-2xl` 22. No others, and nothing below 11.
- One `h1` per page (the drive, or the place), `h2` for its blocks.
- Text that can be cut off has its full text as a tooltip.

## Shape and space

- Corners: `--radius` (2px) for controls, `--radius-lg` (3px) for blocks.
- Blocks are divided by hairlines. Shadows only for what floats: dialogs,
  menus, Details in a narrow window.
- Controls are 28px high, small ones 24px. Nothing to click is smaller.
- The window goes down to 900 × 600, and every page must fit there without
  scrolling sideways. Below 1100px, Details opens over the page.

## Parts

- Don't build what a library does well: dialogs, menus and pop-overs are
  Bits UI, corner messages svelte-sonner, styled with the variables above.
- `Callout` for a message in a page: what happened, then what to do, with
  the button that does it. A red one is read out by screen readers.
- `.pill` for a short state, `.chip` for picking one of a few, `.danger-zone`
  around anything that writes to a drive.
- One `button.primary` per view.
- A clickable table row is `tr.pick` with `{@attach pickable}`, so it works
  from the keyboard. Every field has a label or an `aria-label`.

## States

Every page that reads something handles all four:

- **Reading:** a spinner with what is being read. Never "none found" while
  still looking.
- **Empty:** why it is empty, and one next step.
- **Failed:** a red `Callout` with the reason and a way to try again.
- **Ready.**

## Motion

Short (0.1 to 0.35 s) and only to show where something came from. All of
it is off when the system asks for reduced motion.

In a list or grid, no row or tile has a spinner of its own: a few hundred
of them, even out of view, slow scrolling on Linux. A tile waits as an
empty box. Pictures there are small and still.

## Writing to a drive

- Show the plan first; nothing is written until it is confirmed, and the
  drive's name is typed for anything that erases.
- Cancel comes first in a dialog, because the first control gets the focus.
- Say plainly what will be lost.

## Before calling a screen done

1. All four states.
2. 900 × 600, 1110 and 1280 wide, with a long drive name.
3. A dark, a light and the high contrast theme.
4. Only the keyboard, from start to end.
5. Chinese and Malay: text can be longer or shorter.
