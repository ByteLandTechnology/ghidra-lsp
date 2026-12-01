# Changelog

## [0.11.0](https://github.com/ByteLandTechnology/ghidra-lsp/compare/v0.10.0...v0.11.0) (2026-12-01)


### Features

* add session delete and fix open binary action ([575e130](https://github.com/ByteLandTechnology/ghidra-lsp/commit/575e130028175d80863e7e560022540b328acd7c))

## [0.10.0](https://github.com/ByteLandTechnology/ghidra-lsp/compare/v0.9.0...v0.10.0) (2026-11-30)


### Features

* diagnose backend failures and add repair command ([c5ff0ce](https://github.com/ByteLandTechnology/ghidra-lsp/commit/c5ff0cee38c17d82886088b1066c466a9ca85eb1))
* **vscode:** offer repairs for diagnosed failures ([b6626b9](https://github.com/ByteLandTechnology/ghidra-lsp/commit/b6626b911f9bf6b59d057f2ca08a8a3fd909c034))

## [0.9.0](https://github.com/ByteLandTechnology/ghidra-lsp/compare/v0.8.1...v0.9.0) (2026-11-30)


### Features

* route VS Code actions via client middleware ([#47](https://github.com/ByteLandTechnology/ghidra-lsp/issues/47)) ([e09d882](https://github.com/ByteLandTechnology/ghidra-lsp/commit/e09d882b50927b752429398ddadcda742355df10))
* **vscode:** add incremental webview updates and status regions ([#55](https://github.com/ByteLandTechnology/ghidra-lsp/issues/55)) ([5b23b47](https://github.com/ByteLandTechnology/ghidra-lsp/commit/5b23b47271d309b3187ba739091da4fda3a3fb40))

## [0.8.1](https://github.com/ByteLandTechnology/ghidra-lsp/compare/v0.8.0...v0.8.1) (2026-11-27)


### Bug Fixes

* **vscode:** render html graph cards with webview elk layout ([#53](https://github.com/ByteLandTechnology/ghidra-lsp/issues/53)) ([4660250](https://github.com/ByteLandTechnology/ghidra-lsp/commit/4660250b29b1885553dab1e295278878aecec1cf))


### Performance Improvements

* isolate engine state with singleflight RPC ([#59](https://github.com/ByteLandTechnology/ghidra-lsp/issues/59)) ([2565f75](https://github.com/ByteLandTechnology/ghidra-lsp/commit/2565f75c507110aa2b9a45cc41e815ffd96e1212))

## [0.8.0](https://github.com/ByteLandTechnology/ghidra-lsp/compare/v0.7.0...v0.8.0) (2026-11-26)


### Features

* forward firmware import flags and open local .gpr projects ([#39](https://github.com/ByteLandTechnology/ghidra-lsp/issues/39)) ([c76a73c](https://github.com/ByteLandTechnology/ghidra-lsp/commit/c76a73c0012f9c9671eb246bfe8f47631fc80f19))


### Bug Fixes

* **vscode:** reflow graph toolbars and chrome for narrow and short viewports ([#58](https://github.com/ByteLandTechnology/ghidra-lsp/issues/58)) ([942443b](https://github.com/ByteLandTechnology/ghidra-lsp/commit/942443b74bb391dc3dddb165338b6252ec5c0ef8))

## [0.7.0](https://github.com/ByteLandTechnology/ghidra-lsp/compare/v0.6.0...v0.7.0) (2026-11-26)


### Features

* add project checkpoints and session reset ([#38](https://github.com/ByteLandTechnology/ghidra-lsp/issues/38)) ([fcb7c95](https://github.com/ByteLandTechnology/ghidra-lsp/commit/fcb7c95ac1365359f6ec9446b73f0e0b25a41b5e))
* **vscode:** add shared accessibility primitives to mutation forms ([#25](https://github.com/ByteLandTechnology/ghidra-lsp/issues/25)) ([455c0b0](https://github.com/ByteLandTechnology/ghidra-lsp/commit/455c0b000afae7b8e108dbde7e3b4cb718a99774))
* **vscode:** expose native table state and live status ([#24](https://github.com/ByteLandTechnology/ghidra-lsp/issues/24)) ([8397b9e](https://github.com/ByteLandTechnology/ghidra-lsp/commit/8397b9e517d011eb31350c8ffb02c72678f1dcda))


### Bug Fixes

* **vscode:** pan graph viewport around floating overlays ([#23](https://github.com/ByteLandTechnology/ghidra-lsp/issues/23)) ([9ae5459](https://github.com/ByteLandTechnology/ghidra-lsp/commit/9ae54598b1521c7f3fc32c6dd20c743c6bab8de5))

## [0.6.0](https://github.com/ByteLandTechnology/ghidra-lsp/compare/v0.5.0...v0.6.0) (2026-11-25)


### Features

* **vscode:** add pure-CSS high-contrast and graph state cues ([#37](https://github.com/ByteLandTechnology/ghidra-lsp/issues/37)) ([68437ad](https://github.com/ByteLandTechnology/ghidra-lsp/commit/68437ad45693ec55c4b2064e6ddbab99c3668174))


### Bug Fixes

* normalize type tables, row labels, moves, and hints ([#44](https://github.com/ByteLandTechnology/ghidra-lsp/issues/44)) ([2477721](https://github.com/ByteLandTechnology/ghidra-lsp/commit/24777216abc00ecf7a3be89df0f36cd24cace5ba))
* **vscode:** replace disclosure menus with popovers ([#50](https://github.com/ByteLandTechnology/ghidra-lsp/issues/50)) ([77b729a](https://github.com/ByteLandTechnology/ghidra-lsp/commit/77b729a044a1c639371f30f218c963a5ce10b1bd))

## [0.5.0](https://github.com/ByteLandTechnology/ghidra-lsp/compare/v0.4.0...v0.5.0) (2026-11-25)


### Features

* **vscode:** add inline disambiguation and accessible labels ([#43](https://github.com/ByteLandTechnology/ghidra-lsp/issues/43)) ([3396d0c](https://github.com/ByteLandTechnology/ghidra-lsp/commit/3396d0ce3cdfa72fe587bfaac89d278987bb7960))


### Bug Fixes

* **vscode:** normalize webview css tokens and selection contrast ([#46](https://github.com/ByteLandTechnology/ghidra-lsp/issues/46)) ([61e90d5](https://github.com/ByteLandTechnology/ghidra-lsp/commit/61e90d5516ae65dfc9789e00cad3578b59fc6942))
* **vscode:** restore keyboard operability and focus in hex view ([#15](https://github.com/ByteLandTechnology/ghidra-lsp/issues/15)) ([5007a83](https://github.com/ByteLandTechnology/ghidra-lsp/commit/5007a83147888daeccbf76a6163b917a5f25593a))


### Performance Improvements

* cache versioned span snapshots in source selection ([#49](https://github.com/ByteLandTechnology/ghidra-lsp/issues/49)) ([fa6f290](https://github.com/ByteLandTechnology/ghidra-lsp/commit/fa6f290d29c437b256d6ab77282ee38143eb8827))
* index session symbols with SymbolIndex ([#42](https://github.com/ByteLandTechnology/ghidra-lsp/issues/42)) ([775dac4](https://github.com/ByteLandTechnology/ghidra-lsp/commit/775dac4b930e68f57e3dd1153c56d9e36bad05dd))

## [0.4.0](https://github.com/ByteLandTechnology/ghidra-lsp/compare/v0.3.1...v0.4.0) (2026-11-24)


### Features

* load binary imports and exports from program sessions ([#10](https://github.com/ByteLandTechnology/ghidra-lsp/issues/10)) ([ab4f320](https://github.com/ByteLandTechnology/ghidra-lsp/commit/ab4f32093915717aba1460832402878ce164a833))
* preserve native decompiler variable symbols ([#3](https://github.com/ByteLandTechnology/ghidra-lsp/issues/3)) ([cf023f5](https://github.com/ByteLandTechnology/ghidra-lsp/commit/cf023f5b584447f1d1b6ac65d1a3527ddf2442bc))
* **vscode:** guard webview single-key shortcuts ([#28](https://github.com/ByteLandTechnology/ghidra-lsp/issues/28)) ([3e7747f](https://github.com/ByteLandTechnology/ghidra-lsp/commit/3e7747f2d337018aeda787a8ac4d8e762e2708de))


### Bug Fixes

* **vscode:** reflow editable form grids and index row labels ([#14](https://github.com/ByteLandTechnology/ghidra-lsp/issues/14)) ([52ef531](https://github.com/ByteLandTechnology/ghidra-lsp/commit/52ef5319a5724a2499f90b40574d29f1dbcb31c5))
* **vscode:** replace SVG comment tabs with Markdown text links ([#12](https://github.com/ByteLandTechnology/ghidra-lsp/issues/12)) ([82f204b](https://github.com/ByteLandTechnology/ghidra-lsp/commit/82f204bd72b8af210a93c9aebe3feb1bf7cc8684))
* **vscode:** restore program listing focus and target sizes ([#21](https://github.com/ByteLandTechnology/ghidra-lsp/issues/21)) ([f16ddf7](https://github.com/ByteLandTechnology/ghidra-lsp/commit/f16ddf7d6b935d3f7cfb32fedcce261a8d78f1bd))
* **vscode:** restructure hex table into per-byte ARIA gridcells ([#16](https://github.com/ByteLandTechnology/ghidra-lsp/issues/16)) ([726f7ec](https://github.com/ByteLandTechnology/ghidra-lsp/commit/726f7ec7ffd80a5fa4228f64b783e815f01bd82e))


### Performance Improvements

* set initial list page limit to 1000 ([#17](https://github.com/ByteLandTechnology/ghidra-lsp/issues/17)) ([16f65f8](https://github.com/ByteLandTechnology/ghidra-lsp/commit/16f65f82c800f472c219e0938a1b65fec0fef073))

## [0.3.1](https://github.com/ByteLandTechnology/ghidra-lsp/compare/v0.3.0...v0.3.1) (2026-11-23)


### Bug Fixes

* **build:** upgrade url to 2.5.9 and remove stale advisory ([6695365](https://github.com/ByteLandTechnology/ghidra-lsp/commit/6695365743cc26784fe832fa0f1c39e45a898716))

## [0.3.0](https://github.com/ByteLandTechnology/ghidra-lsp/compare/v0.2.0...v0.3.0) (2026-11-20)


### Features

* **nvim:** auto-install ghidra-lsp and ghidra-mcp via npm ([b63049e](https://github.com/ByteLandTechnology/ghidra-lsp/commit/b63049e0cf30d15b258eae20312bf747922ceee7))
* **vscode:** auto-install ghidra-lsp and ghidra-mcp via npm ([56e7ce4](https://github.com/ByteLandTechnology/ghidra-lsp/commit/56e7ce410de9d4854bb3ad72886b88f819bba7c3))

## [0.2.0](https://github.com/ByteLandTechnology/ghidra-lsp/compare/v0.1.0...v0.2.0) (2026-11-20)


### Features

* add code intelligence, navigation, and semantic tokens ([919710c](https://github.com/ByteLandTechnology/ghidra-lsp/commit/919710c1ea5b848c8d6e73f634133659c66bdbf9))
* add JSONC data-type documents, validation, and save ([fb7938f](https://github.com/ByteLandTechnology/ghidra-lsp/commit/fb7938f9a11e6e9a1652a150bc9948cb6a7da0be))
* add listing, memory, byte inspector, and graph views ([9af21e8](https://github.com/ByteLandTechnology/ghidra-lsp/commit/9af21e826a5bb90a3b62683ac53f33e468ceb703))
* add scoped rename persistence, binary loader, and MCP policy ([6c50149](https://github.com/ByteLandTechnology/ghidra-lsp/commit/6c50149033b2c937b1c499f0a4b5114bfb5506bd))
* add string lookup and comment, prototype, and variable edits ([f03a8fb](https://github.com/ByteLandTechnology/ghidra-lsp/commit/f03a8fbedefbf6132d50d2709a035c19d7d191f3))
* **nvim:** add Neovim client plugin ([a167f10](https://github.com/ByteLandTechnology/ghidra-lsp/commit/a167f10663b4f28ea93a803e21b7126f696c0823))
* open and synchronize virtual decompilation buffers ([d8e16c3](https://github.com/ByteLandTechnology/ghidra-lsp/commit/d8e16c314e78a72f52741526c0856cacdf573da8))
* start LSP server with MCP client transport ([a3df778](https://github.com/ByteLandTechnology/ghidra-lsp/commit/a3df7787c8b8057d876aaeb268db663b905061d4))
* **vscode:** add VS Code client extension ([17fc266](https://github.com/ByteLandTechnology/ghidra-lsp/commit/17fc2665e8ff1ff0c6a52e4854990e1cd278da63))
* **xtask:** add npm package and license commands ([46751f9](https://github.com/ByteLandTechnology/ghidra-lsp/commit/46751f9c0066aa2ff583da80769120b9118f3322))
