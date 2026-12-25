---
name: create-theme
description: Design, port, package, check and look at a custom or built-in `.nekotheme` theme for nekodrop: colours, shapes, pixel corners, icons, pictures, radar, font, motion and layout. Use when a user wants a new theme, wants to mimic another UI style (macOS, Win98/XP, pixel art, anime, Catppuccin, Nord, Gruvbox, cyberpunk), wants their own art or icons in the client, or needs to fix a theme.
---

# Create or adapt a theme for nekodrop

Read the [theme guide](../../../docs/wiki/Theme-Guide-en.md) first. It lists every field with an example. Every field is optional and the guide sets no style: a deliberate choice that goes against its advice is fine.

## Work with the client open

When nekodrop's MCP server is connected, use its tools. `theme_get` reads a theme, `theme_check` reports skipped fields and contrast, `theme_apply` saves and shows the result, `theme_select` goes back. Show, ask what to change, apply again.

## Work from files

1. Write `theme.json`. Start from a pack in [`app/client/Themes/`](../../../app/client/Themes/) when one is close.
2. Without pictures, save the JSON as `<id>.nekotheme`. With pictures or fonts, zip `theme.json`, `assets/` and `fonts/` at the top level and rename the ZIP.
3. Check and look at it. `--demo` uses separate files and does not start sharing:

   ```powershell
   nekodrop.exe --validate-theme .\my-theme.nekotheme
   nekodrop.exe --demo --theme=.\my-theme.nekotheme
   nekodrop.exe --demo --dark --settings --theme=.\my-theme.nekotheme
   ```

4. Look at the main window, Settings, a dialog and an empty radar, in light and dark.
5. Hand over the `.nekotheme` file. Dropping it on **Settings → General** installs it.

## Taste

- A style shows in shapes, radar, motion and the centre picture before it shows in colours.
- Draw pixel art as text in `images`. It stays sharp and needs no files.
- Do not add coloured strips under the title bar or bars down the side of cards and dialogs.
- Bundle only art and fonts the author may redistribute.

## Built-in themes

Put `<id>.nekotheme` in `app/client/Themes/`. Do not build Rust locally; push the branch and use the online checks described in [CLAUDE.md](../../../CLAUDE.md).

[token-reference.md](references/token-reference.md) describes the older WPF client, including `styles.xaml`. The current client ignores that file.
