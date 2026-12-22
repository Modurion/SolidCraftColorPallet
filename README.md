# SolidCraft Color Palet

Native SolidCraft add-in prototype (0.1.1) for visually distinguishing bodies in parts and assemblies. No geometry, constraints, timeline features, or physical material properties are changed.

## Before and after

| Before — default grey | After — palette applied |
|---|---|
| <img src="assets/screenshots/grey-before.png" width="450" alt="Assembly before applying a palette"> | <img src="assets/screenshots/colored.png" width="450" alt="Assembly after applying the Engineering Pastel palette"> |

## View ribbon

![SolidCraft View ribbon with Auto Color, Shuffle Colors, Color Settings and Reset Colors](assets/screenshots/ribbon-buttons.png)

The four actions have original theme-aware icons using the SolidCraft SVG palette. Version 0.1.1 changes only the presentation and package version.

| Action | Behavior |
|---|---|
| <img src="package/solid-color-palet/icons/auto-color.svg" width="28" alt="Palette icon"> Auto Color | Assign palette colors to eligible bodies; keep already managed colors when stability is enabled. |
| <img src="package/solid-color-palet/icons/shuffle-colors.svg" width="28" alt="Shuffle icon"> Shuffle Colors | Reassign eligible palette colors; prefer a different color. |
| <img src="package/solid-color-palet/icons/color-settings.svg" width="28" alt="Settings icon"> Color Settings | Set palette, scope, preservation, adjacency preference and stability. Settings are per-user and shared across documents. |
| <img src="package/solid-color-palet/icons/reset-colors.svg" width="28" alt="Reset icon"> Reset Colors | Restore the previous body appearances tracked in this document, irrespective of active scope. Leave later manual changes intact. |

### Color settings

![Color Settings dialog showing palette, scope and appearance options](assets/screenshots/settings-colors.png)

Settings: all bodies, visible bodies, selected bodies or components, or color by component definition. Manually applied colors and imported/component/face looks are protected by default. Turning protection off allows replacing body looks; it does not edit face or component overrides. Repeated occurrences of the same body definition share the assigned look.

### Palettes

| Palette | Color swatches |
|---|---|
| CAD Soft (default) | ![CAD Soft (default) — #66C2A5, #FC8D62, #8DA0CB, #E78AC3, #A6D854, #FFD92F, #E5C494, #B3B3B3](assets/palettes/cad-soft.svg) |
| Technical Muted | ![Technical Muted — #CC6677, #332288, #DDCC77, #117733, #88CCEE, #882255, #44AA99, #999933, #AA4499](assets/palettes/technical-muted.svg) |
| Technical Bright | ![Technical Bright — #4477AA, #EE6677, #228833, #CCBB44, #66CCEE, #AA3377, #BBBBBB](assets/palettes/technical-bright.svg) |
| Engineering Pastel | ![Engineering Pastel — #8FAFC8, #D6A28D, #9BBDA2, #B2A0C8, #D6C18A, #C99FAE, #8DBDBD, #B9AF9C](assets/palettes/engineering-pastel.svg) |

Inspired by qualitative palettes [ColorBrewer Set2](https://colorbrewer2.org/#type=qualitative&scheme=Set2&n=8), [Paul Tol's qualitative schemes](https://personal.sron.nl/~pault/), and [Glasbey's distinct-color method](https://doi.org/10.1002/col.20327). Engineering Pastel is a project-designed palette. The algorithm prioritizes unused colors, then CIELAB (Delta E76) separation; nearby world-space bounding boxes are a coarse adjacency proxy, not a contact solver. Palette reuse is unavoidable on larger models. Palette choice is a visualization aid, not a safety/inspection code or accessibility certification.

## Install a successful CI build

1. Open [Actions](https://github.com/Modurion/SolidCraftColorPallet/actions), select the latest successful Prototype build and verification run, and download the artifact named `SolidCraftColorPalet-0.1.1-download`.
2. Extract the *inner* plugin ZIP, `SolidCraftColorPalet-0.1.1.zip`, from the downloaded workflow artifact.
3. In SolidCraft 0.68.0 or later, choose Preferences > Plugins > Install plugin…, select that ZIP and review the command permissions.
4. Open View. Test on a copy or disposable design first. Use Reset Colors before uninstalling if you want to restore pre-plugin body colors.

This is a prototype distributed through CI rather than a stable release. The package is generated only after passing the CI checks. Version 0.1.1 passed four unit tests and five native SolidCraft cases, including validation of the final ZIP and icon declarations, during prototype development. The project owner confirmed successful desktop use and update. Detailed save/reopen, Undo and repeated-component acceptance remain pending.

## Build and verification

Rust with wasm32-unknown-unknown, wasm-tools, SolidCraft CLI 0.68.0. From the repository root:

```sh
rustup target add wasm32-unknown-unknown
cargo test
cargo build --release --target wasm32-unknown-unknown
wasm-tools component new target/wasm32-unknown-unknown/release/solidcraft_color_palet.wasm -o package/solid-color-palet/plugin.wasm
solidcraft-cli run fixtures/three-boxes.json --save package/solid-color-palet/tests/three-boxes.design.json --quiet
solidcraft-cli plugin check package/solid-color-palet
solidcraft-cli plugin test package/solid-color-palet --require-cases
```

Prototype limits: up to 100 body definitions/world occurrences and 1024 saved color records per design. Hidden/selected scope acts on definitions and thus also affects other occurrences of those definitions. Component scope groups directly owned bodies while protecting existing colors; later manual appearances can therefore result in mixed colors within a component. Stable colors are not automatically regenerated when the palette changes; use Shuffle Colors. Exact restoration is limited to explicit body appearance values and relies on the plugin's document ledger and matching look marker. No automatic background processing.

SolidCraft API: [plugin guide](https://github.com/tangency-labs/solidcraft/blob/v0.68.0/docs/book/src/dev/plugins.md).

## Third-party attribution

The [WIT interface](wit/plugin.wit) is a reduced compatible subset of the [SolidCraft v0.68.0 interface definition](https://github.com/tangency-labs/solidcraft/blob/v0.68.0/crates/craft-plugin/wit/plugin.wit), which is licensed under [Apache-2.0](wit/LICENSE-Apache-2.0.txt). Unused interfaces and types were removed; the imported command, control, user-storage and exported entry/dialog function signatures remain unchanged. This upstream license applies to the WIT interface; no separate source-code license has been selected for the plugin itself.
