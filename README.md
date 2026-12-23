# AdvenRoam

A 3D hill trekking simulator that runs in the browser. Follow red flags uphill through a dense forest to the summit.

Climbing slows you down and drains stamina, and very steep slopes block you. Stand still to recover.

A mini map shows the land around you, your position and direction (yellow arrow) and the next flag (red dot). A flag outside the map sits on its edge.

## Controls

| Action | Phone | Computer |
| --- | --- | --- |
| Walk | Drag on the left side | W A S D or ↑ ↓ |
| Look | Drag on the right side | Click, then move the mouse (Esc releases), or ← → |
| Run | Push the drag further | Shift |
| Jump | Jump button | Space |

## How it works

- `lib.rs`: Rust source for the terrain, forest, movement, stamina, trail and camera, compiled to WebAssembly.
- `index.html`: the playable page. JavaScript reads the controls, draws the mini map and renders with WebGL2.

## Build the WebAssembly

```sh
rustup target add wasm32-unknown-unknown
rustc --edition 2021 --target wasm32-unknown-unknown --crate-type cdylib -C opt-level=3 -C lto -C panic=abort -C strip=symbols -o game.wasm lib.rs
```

`index.html` carries this binary inside it as Base64 text.
