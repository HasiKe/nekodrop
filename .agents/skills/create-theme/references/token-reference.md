# nekodrop Theme Pack v2 (`.nekotheme`) Reference

All built-in themes (`app/client/Themes/*.nekotheme` + `*.styles.xaml`) and custom user themes (`%LocalAppData%\nekodrop\themes\*.nekotheme`) share this exact v2 specification (v1 single-JSON manifests remain 100% supported).

## 1. Package formats

* **Single JSON** (`.nekotheme` / `.nekotheme.json`, <= 256 KB): pure UTF-8 JSON manifest.
* **ZIP Theme Pack** (`.nekotheme`, ZIP archive <= 16 MB, <= 64 entries, <= 4 MB per asset):
  * `theme.json` — required manifest (`schemaVersion: 2`)
  * `styles.xaml` — optional sandboxed WPF `ResourceDictionary` (<= 512 KB)
  * `assets/...` — optional PNG, JPG, JPEG, WEBP, GIF, BMP, ICO images (<= 4096×4096, decoded into frozen memory bitmaps)
  * `fonts/...` — optional `.ttf` / `.otf` fonts (extracted to `<id>.fonts/` on install; referenced as `"font://MyFont.ttf#My Font Family"` in `metrics.uiFont`)

## 2. Top-level manifest fields (`theme.json`)

| Field | Type | Default | Description |
|---|---|---|---|
| `schemaVersion` | `1` \| `2` | required | Use `2` for `chrome`, `geometry`, `art`, and ZIP packs. |
| `id` | string | required | `^[a-z0-9][a-z0-9_-]{0,47}$` (cannot collide with built-ins: `""`, `system`, `auto`, `default`, `colourful`, `blue`, `indigo`, `teal`, `rose`, `ink`, `comic`, `macos`). |
| `name` / `description` | string or `{ "zh": ..., "en": ... }` | `name` required | Localized display label & tooltip description. |
| `author` / `version` | string | `""` | Creator attribution & theme version. |
| `base` | `"fluent"` \| `"framed"` | `"fluent"` | `"framed"` (alias `"manga"`) adds `SkinManga.xaml` before `styles.xaml`. |
| `mode` | `"auto"` \| `"light"` \| `"dark"` | `"auto"` | `"auto"` follows Windows theme and selects `light` or `dark` maps. |
| `chrome` | object | `{}` | `titleBar` (`"windows"` \| `"macos"`), `backdrop` (`"mica"` \| `"acrylic"` \| `"tabbed"` \| `"solid"`), `corners` (`"round"` \| `"roundSmall"` \| `"square"`), `defaultView` (`""` \| `"radar"` \| `"list"` \| `"grid"`). |
| `geometry` | object | `{}` | `cardRadius`, `dialogRadius`, `popupRadius`, `buttonRadius`, `inputRadius`, `segmentRadius`, `menuItemRadius`, `buttonBorderThickness`, `buttonPadding`, `cardPadding`. |
| `art` | object | `{}` | `brandMark`, `hubIcon`, `windowBackground`, `radarOverlay`, `devices` (`phone`, `tablet`, `laptop`, `desktop`, `default`) — all using `asset://...`. |
| `brandMark` | `"airdrop"` \| `"cat"` | `"airdrop"` / `"cat"` | Built-in vector mark used when `art.brandMark` is not provided. |
| `shadowScale` | `0..2` | `1.0` / `0.0` | Multiplier for window/card/menu drop shadows. |
| `dialogAccentBar` | boolean | `true` / `false` | 4 px gradient accent bar at the top of `WarningWindow`/`ConfirmWindow`. |
| `skinStep` | boolean | `false` / `true` | Shows `SkinOnly` decorative layers (hard bottom steps, `Halftone`). |
| `framedCards` | boolean | `false` / `true` | Uses `Frame` border on highlighted cards and bolds relay flow labels. |
| `listRowRadius` | `0..24` | `7.0` / `8.5` | Outer corner radius for list rows (`WifiWindow`). |
| `accent` | object | system | `{ "system": true }` or `{ "light", "dark", "lightOn", "darkOn" }`. |
| `swatch` | hex \| hex[] \| object | derived | Settings preview dot (hex, equal-width bands array, `{light, dark}`, `linear`, `bands`). |
| `metrics` | object | base | `skinLine`, `skinCardBorder`, `skinStroke`, `skinOutline`, `skinOutlineStroke`, `uiFont`. |
| `colors` / `light` / `dark` | object | `{}` | Brush/color overrides (base + polarity-specific). |
| `relayPalette` | `string[4]` | fluent | Four hex or `@Token` entries for `RelayColor1`..`RelayColor4`. |

## 3. Brush expressions (valid in `colors`, `light`, `dark`)

* **Hex**: `"#RGB"`, `"#ARGB"`, `"#RRGGBB"`, `"#AARRGGBB"`, `"transparent"`
* **Token ref**: `"@Accent"`, `"@Text:0.16"` (resolves after literal overrides; optional `0..1` alpha)
* **Linear gradient**: `{ "type": "linear", "from": "#...", "to": "#...", "start": [0,0], "end": [1,1] }` or `"stops": [{ "color": "#...", "offset": 0.0 }, ...]`
* **Radial gradient**: `{ "type": "radial", "center": [0.5, 0.5], "from": "#...", "to": "#..." }` or `"stops"`
* **Flat bands**: `{ "type": "bands", "stops": [{ "color": "#...", "end": 0.33 }, ...] }`
* **Halftone dots**: `{ "type": "dots", "color": "@Accent:0.30", "spacing": 6, "radius": 1 }`
* **Image brush (ZIP pack)**: `{ "type": "image", "src": "asset://bg.png", "stretch": "UniformToFill", "opacity": 0.35, "tile": false }`

## 4. Global style keys overrideable in `styles.xaml`

Because `styles.xaml` is merged **after** `Styles.xaml` (and `SkinManga.xaml`), defining any of these `x:Key` styles replaces that control across every window live:

| Key | TargetType | Controls affected |
|---|---|---|
| `WinCard` | `Border` | Settings cards, list rows, grouped panels |
| `WinButton` / `WinPrimary` | `Button` | Secondary & primary action buttons everywhere |
| `LinkButton` / `QuietButton` / `TitleButton` | `Button` | Inline links, quiet actions, titlebar icon buttons |
| `MacTrafficDot` | `Button` | macOS traffic lights when `chrome.titleBar == "macos"` |
| `WinToggle` | `CheckBox` | All on/off toggle switches |
| `Pivot` | `RadioButton` | Settings top tabs |
| `SegmentBox` / `Segment` | `Border` / `RadioButton` | Radar/List/Grid switch, segmented pickers |
| `ModeCard` | `RadioButton` | Network mode & Apple ID radio cards |
| `WinTextBox` / `WinPasswordBox` | `TextBox` / `PasswordBox` | Text & password inputs |
| `WinCombo` / `WinComboItem` | `ComboBox` / `ComboBoxItem` | Dropdowns & dropdown items |
| `WinContextMenu` / `WinMenuItem` | `ContextMenu` / `MenuItem` | Right-click device menus, theme menus, dropdown menus |
| `TrayMenuPanel` / `TrayMenuItem` | `Border` / `Button` | System tray popup menu surface & every tray menu row |
| `AskBubble` / `Rule` / `Swatch` | `Border` / `RadioButton` | Incoming AirDrop request bubble, dividers, settings swatches |
| *(implicit)* | `ScrollBar` | Thin scrollbars app-wide |

### Sandboxed `styles.xaml` rules
* **Allowed namespaces**: WPF presentation (`http://schemas.microsoft.com/winfx/2006/xaml/presentation`), XAML (`http://schemas.microsoft.com/winfx/2006/xaml` — only `x:Key`, `x:Name`, `{x:Null}`, `{x:Type}`), and `clr-namespace:System.Windows.Shell;assembly=PresentationFramework` (only for `WindowChrome.IsHitTestVisibleInChrome`).
* **Bundled images in XAML**: use `Source="asset://..."` or `ImageSource="asset://..."` — automatically rewritten to `{DynamicResource ThemeAsset:...}`.
* **Blocked**: `ObjectDataProvider`, `x:Code`, `x:Class`, `x:Static`, arbitrary `clr-namespace:`, `MergedDictionaries`, external `http://`/`file://`/`pack://` URIs, DTDs, and event handler attributes.

## 5. Complete semantic color & geometry tokens

* **Surfaces**: `Window`, `WindowOverlay`, `Mica`, `MicaSolid`, `MicaAlt`, `Card`, `CardHover`, `DialogSurface`, `RadarBg`, `DropWell`, `TrayOpenItemBg`, `FloatPillBg`, `FloatCardBg`
* **Text & lines**: `Text`, `Text2`, `Text3`, `TextSecondary`, `Border`, `BorderStrong`, `CardStroke`, `Divider`, `Frame`, `BubbleFrame`, `GlassHighlight`, `Halftone`
* **States**: `Accent`, `AccentSubtle`, `OnAccent`, `AccentText`, `Success`, `SuccessBg`, `Warn`, `WarnBg`, `Caution`, `Error`, `ErrorBg`, `Critical`, `Declined`, `Failed`, `FailedText`, `Sending`, `SendDisc`, `Asking`, `AskingBg`, `AskDisc`
* **Dialogs & relay**: `WarnPillBg`, `WarnPillFg`, `WarnIconBg`, `WarnGlyphFill`, `WarnGlyphStroke`, `WarnBadgeFill`, `WarnBadgeGlyph`, `ConfirmPillBg`, `ConfirmPillFg`, `ConfirmTriangleFill`, `ConfirmTriangleStroke`, `ConfirmTriangleGlyph`, `RelayColor1`..`RelayColor4`
* **Geometry resources**: `CardRadius`, `DialogRadius`, `PopupRadius`, `ButtonRadius`, `InputRadius`, `SegmentRadius`, `MenuItemRadius`, `ButtonBorderThickness`, `ButtonPadding`, `CardPadding`, `SkinOnly`, `SkinLine`, `SkinCardBorder`, `SkinStroke`, `SkinOutline`, `SkinOutlineStroke`, `UiFont`, `IconFont`

See [`app/client/Themes/macos.nekotheme`](../../../../app/client/Themes/macos.nekotheme) and [`app/client/Themes/macos.styles.xaml`](../../../../app/client/Themes/macos.styles.xaml) for a complete production v2 reference.
