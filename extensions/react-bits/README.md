# React Bits background renderer

The launcher displays the background renderer as a standalone document in a
sandboxed iframe. The only input is a component ID in the URL fragment. The
renderer receives no launcher state and has no Tauri API dependency.

`bun run build:backgrounds` fetches the pinned upstream commit and builds the
document into `static/react-bits/`. The renderer and original components retain
the [upstream license](https://github.com/DavidHDev/react-bits/blob/5427a690fb5f489113f83cbfbde0f29e7f345e0c/LICENSE.md),
which is included with the generated files. Launcher source and its license
live separately from the fetched code. The background gallery atlas shows
frames captured from that renderer. Aero Shards and Shape Waves use WebGPU.
