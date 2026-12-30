# craole.cc brand

This is the source of truth for the `craole.cc` visual identity and the approved logo suite.

## Logo suite

Use the light and dark SVG variants from [`assets/icons/brand/`](../assets/icons/brand/):

- `craole-mark-light.svg` and `craole-mark-dark.svg` for the standalone mark.
- `craole-lockup-light.svg` and `craole-lockup-dark.svg` for the horizontal logo.
- `craole-mark.svg` is the editable master mark.
- `favicon.svg`, `favicon.ico`, and `apple-touch-icon.png` are the browser and device icons.

The approved reference is `brand-0193bc-and-petrona.md` from the brand design workspace. The light logo uses cerulean `#0193BC` with brass `#B57417`; the dark logo uses bright cerulean `#38C3E8` with gold `#F2B84B`. The lockup wordmark uses Space Mono Semibold (weight 600), with tightened dot kerning (`dx="-4.2"`). The favicon adapts to the user's color scheme, using `#0193BC` for light mode and `#101A20` with `#38C3E8` for dark mode.

## Typography

- **Petrona** — editorial headlines and expressive serif statements.
- **Space Grotesk** — body text, navigation, labels, and interface copy.
- **Lilex** — code, inline code, and the build stamp. Variable (100–700) in one file, so a
  semibold run inside `code` is a real weight instead of a second static face.

Use the local font files in `assets/fonts/` and the `--font-headline`, `--font-body`, `--font-label`, and `--font-mono` tokens when applying these roles. Font licenses are included alongside the files (`OFL-Lilex.txt`, and `OFL-Space-Mono.txt` — see
below). Ligatures are disabled where Lilex is used: `calt` turns `--build` and `->` into symbols that
are not the characters a reader will paste.

The **wordmark is artwork, not text**: `craole-lockup-*.svg` embeds Space Mono Semibold outlines (weight
600, tightened dot kerning) so it renders identically wherever it is used as an image. Changing the
monospace role does not change the logo, and `OFL-Space-Mono.txt` stays in `assets/fonts/` because those
embedded outlines are Space Mono.

### Headings

Headings are **Title Case**. Never sentence case, never lowercase:

- Capitalise every word except the small connectors — `a an and as at by for from in into of on
  or the to via vs with` — which stay lowercase unless they open or close the heading. "Step by Step"
  is right; "Step By Step" is not.
- Acronyms keep their capitals: `SSH`, `CLI`, `FAQ`, `README`, `LMS`, `IQ`.
- No trailing full stops. A line that ends in one and begins with a lowercase word is a sentence,
  and a sentence belongs in a `<p>`, not in a heading.
- A command or binary keeps the spelling you would type — `sshd`, `socat`, `tailscaled` — which is a
  good reason to put it in the line *under* the heading rather than in the heading itself. That
  sub-label, like a caption, is prose and stays in sentence case.

The rule covers page headings, post and project titles, figure labels, table headers and
empty-state headings, in content and in components alike.

## Applying the brand

Keep logo artwork and favicon files in `assets/icons/brand/`. Define site-wide colors as theme tokens and font roles in `style/base/_fonts.scss`; components should consume those shared values instead of introducing local brand colors or font-family choices.
