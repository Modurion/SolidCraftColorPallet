# SolidCraft Color Palet

Native SolidCraft add-in (early development) for visually distinguishing bodies in parts and assemblies. No geometry, constraints, timeline features, or physical material properties are changed.

## Before and after

| Before — default grey | After — palette applied |
|---|---|
| <img src="assets/screenshots/grey-before.png" width="450" alt="Assembly before applying a palette"> | <img src="assets/screenshots/colored.png" width="450" alt="Assembly after applying the Engineering Pastel palette"> |

## View ribbon

![SolidCraft View ribbon with Auto Color, Shuffle Colors, Color Settings and Reset Colors](assets/screenshots/ribbon-buttons.png)

The four actions have original theme-aware icons using the SolidCraft SVG palette.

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

## Install

1. Download the checked installable ZIP from the [latest GitHub Release](https://github.com/Modurion/SolidCraftColorPallet/releases/latest) (for example, `solid-color-palet-0.1.1.zip`).
2. In SolidCraft 0.68.0 or later, choose Preferences > Plugins > Install plugin…, select that ZIP and review the command permissions.
3. Open View. Test on a copy or disposable design first. Use Reset Colors before uninstalling if you want to restore pre-plugin body colors.

The release package includes an update link to this public repository. Existing installations of the earlier CI-only build can install the release ZIP once to adopt that link. Future newer releases can be offered from Preferences > Plugins.

The plugin is still in early development. Each released ZIP must pass unit tests, five native SolidCraft cases, the package check and SHA-256 verification. Detailed save/reopen, Undo and repeated-component acceptance remain pending.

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

## Release process

Update the matching versions in `Cargo.toml`, `package/solid-color-palet/plugin.json` and `solidcraft-workshop.json`, including the versioned release asset filename in the Workshop manifest, and record the changes in the changelog. Push to `main` or publish a matching `v<version>` tag. The workflow builds and validates the package before creating a stable release for a new version. Existing releases are never overwritten. The Workshop can then refresh from the release.

## Licence and third-party attribution

Copyright (c) 2026 Modurion. The project is licensed under [Apache-2.0](LICENSE). See [NOTICE](NOTICE) for upstream attribution. This is an independent add-in, not an official Tangency Labs product.

The [WIT interface](wit/plugin.wit) is a reduced compatible subset of the [SolidCraft v0.68.0 interface definition](https://github.com/tangency-labs/solidcraft/blob/v0.68.0/crates/craft-plugin/wit/plugin.wit), which is licensed under [Apache-2.0](wit/LICENSE-Apache-2.0.txt). Unused interfaces and types were removed; the imported command, control, user-storage and exported entry/dialog function signatures remain unchanged. The interface is retained under the upstream Apache-2.0 licence.
