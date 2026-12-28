# Theme & Color Tokens

This project has **one source of truth for color**: [`src/theme/system.js`](src/theme/system.js).
Components never use raw color literals — they consume **semantic tokens**, which
carry both a light (`_light`) and a `_dark` value, so color mode is a data change,
not a code change.

Always write `_light`, never `base`. Chakra's default theme declares `fg`,
`fg.muted`, `fg.inverted`, `bg.subtle`, `bg.inverted`, `border` and
`border.inverted` with `_light`; merging keeps both keys and `_light` wins, so a
`base` of ours is silently ignored in light mode.
[`src/theme/system.test.ts`](src/theme/system.test.ts) fails if it happens again.

A lint rule (`no-restricted-syntax` in [`eslint.config.js`](eslint.config.js))
**fails the build** on any raw hex / `rgb()` / `hsl()` literal inside
`src/**/*.{jsx,tsx}`. Raw values are allowed only in `src/theme/system.js` (the
token definitions) and in `.css` files (as `var(--chakra-colors-*)`).

## How to use tokens

In Chakra style props, reference the token by name:

```jsx
<Box bg="bg.app" color="fg.muted" borderColor="border" />
<Button bg="accent" color="accent.fg" />
```

Inside shorthand strings or plain CSS, use the emitted CSS variable
(`var(--chakra-colors-<token-with-dashes>)`):

```jsx
<Box css={{ borderBottom: "1px solid var(--chakra-colors-border)" }} />
```

```css
/* src/index.css */
body { background: var(--chakra-colors-bg-app); color: var(--chakra-colors-fg); }
```

The palette is the Auli brand's, ink and violet, not a neutral grey plus an
action blue: the reference is
[`ícones/files/auli-icone-tinta-violeta/LEIAME.md`](../ícones/files/auli-icone-tinta-violeta/LEIAME.md).
[`src/theme/system.test.ts`](src/theme/system.test.ts) checks the contrast of
every text/background pair the app uses, in both modes. Changing a color means
running it; adding a pair means adding a line there.

## Semantic token vocabulary

Keep this set small. If you need a new role, add it here and to `system.js` —
don't reach for a raw value or an off-list Chakra default.

| Token | Role | Light | Dark |
| --- | --- | --- | --- |
| `bg` | Not for our components: the fallback Chakra's own recipes use (table rows, radio). Same as `bg.canvas` | `#ffffff` | `#1b1a28` |
| `bg.canvas` | Card / surface background | `#ffffff` | `#1b1a28` |
| `bg.app` | App / page background | `#f6f6f9` | `#131220` |
| `bg.subtle` | Subtle fill (scrollbar track, row hover) | `#eeedf4` | `#262539` |
| `bg.inverted` | Header / nav (black in **both** modes) | `#000000` | `#000000` |
| `bg.overlay` | Translucent hover overlay on any surface | `rgba(0,0,0,.06)` | `rgba(255,255,255,.1)` |
| `bg.highlight` | Search-term highlight (`<mark>`) — translucent, so it reads on any surface. Amber, not `accent`: marked text in the link color would read as clickable | `rgba(250,204,21,.45)` | `rgba(250,204,21,.28)` |
| `bg.scrollCue` | Edge shadow of the section list (sidebar/drawer) while it has more items past the edge — dark in light mode, light in dark mode, where a black shadow would vanish | `rgba(15,23,42,.18)` | `rgba(255,255,255,.16)` |
| `bg.resumo` | Tint of the brand violet: the answer's Resumo block, the open type selector, the highlighted source | `#f4f1fe` | `#28234a` |
| `bg.navActive` | Fill of the **active** item in the section list (sidebar/drawer), with `accent.strong` text | `#e9e3fd` | `#2c2750` |
| `bg.mapInactive` | Brazil map: inert / unavailable state fill | `#e5e4ec` | `#2f2e42` |
| `bg.mapActive` | Brazil map: selectable state fill (≥ 3:1 on `bg.canvas`, WCAG 1.4.11) | `#9b7bf4` | `#7257d6` |
| `bg.mapActiveHover` | Brazil map: hover/focus fill | `#5527c9` | `#b7a1ff` |
| `fg` | Primary text | `#1b1a2e` | `#f1f0f7` |
| `fg.muted` | Secondary / muted text | `#5d5b72` | `#aba9c0` |
| `fg.disabled` | Label of an **inert** control (a collection the entity lacks). A visible step below `muted`, which is the unselected-but-clickable color — low contrast on purpose, since the dimming *is* the affordance (WCAG 1.4.3 exempts inactive components) | `#9d9bad` | `#6b6982` |
| `fg.inverted` | Text on inverted/black surfaces | `#ffffff` | `#ffffff` |
| `fg.invertedMuted` | Muted text on inverted surfaces (header subtitle) | `rgba(255,255,255,.6)` | `rgba(255,255,255,.6)` |
| `fg.highlight` | Text inside a `<mark>` — the browser default forces near-black, unreadable on a dark surface | `#1b1a2e` | `#ffffff` |
| `fg.mapLabel` | Brazil map: UF label over the hover fill | `#ffffff` | `#1b1a2e` |
| `fg.marca` | The violet of the Auli wordmark ([`Marca`](src/ui/Marca.tsx)). Not `accent`: in dark mode the brand has its own shade | `#6d3bef` | `#8b63f5` |
| `border` | All borders / hairlines | `#e5e4ec` | `#302f44` |
| `border.inverted` | Hairline on inverted/black surfaces | `rgba(255,255,255,.12)` | `rgba(255,255,255,.12)` |
| `accent` | The brand violet: links, primary buttons, focus | `#6d3bef` | `#b7a1ff` |
| `accent.fg` | Text/icon on an `accent` fill. Dark ink in dark mode, where `accent` is light | `#ffffff` | `#1b1a2e` |
| `accent.strong` | One step past `accent`: hover of buttons and links, small text on `bg.resumo` / `bg.navActive` | `#5527c9` | `#cbbcff` |
| `bubble.user` | Chat: the user's message bubble | `#e9e3fd` | `#332c5c` |

Some of these are **flat 2-level leaves** where a 3-level name would read better
(`fg.highlight`, not `fg.highlight.text`; `fg.inverted`/`fg.invertedMuted` rather
than `fg.inverted.muted`). That is not style: Chakra v3 does not reliably emit a
3-level semantic var when the parent carries a `DEFAULT`, and the header subtitle
once fell back to `fg` — invisible on black — because of it.

There are also two **semantic shadow** tokens:

| Token | Role | Light | Dark |
| --- | --- | --- | --- |
| `focusRing` | Accent focus ring for text inputs (`boxShadow="focusRing"`) | `0 0 0 3px rgba(109,59,239,.15)` | `0 0 0 3px rgba(183,161,255,.25)` |
| `cardHover` | Subtle lift on hoverable cards (the state-selection cards) | `0 4px 16px rgba(0,0,0,.08)` | `0 4px 16px rgba(0,0,0,.4)` |

> The raw palette these are built from (`brand.*`, `ink`, `neutral.*`, …) lives
> in the `tokens.colors` block of `system.js`. Treat primitives as private —
> components should reference **semantic** tokens, not primitives.

## Color mode

`next-themes` (via `ColorModeProvider`) drives the mode with
`defaultTheme="system"` + `enableSystem`, so the OS preference wins on first
load and the user's explicit choice persists to `localStorage`. The toggle lives
in the shared `AppHeader`. Adding a new mode-aware color means giving its
semantic token a `_dark` value — never a per-component conditional.
