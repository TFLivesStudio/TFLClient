# React Bits background captures

The launcher plays local WebM loops and displays full-size posters. One video is
mounted at a time and decoding stops while the animation is off screen. The
separate renderer is a development tool for baking the assets; the launcher
never executes shaders or starts an iframe for background playback.

The source components and captured imagery are based on the pinned React Bits
revision listed in `scripts/prepare-react-bits.mjs`. The upstream license is
included with the shipped media. Aero Shards and Shape Waves use the
Canvas 2D adaptations in `software-preview.jsx` for the offline captures.
Other loops are rendered by the upstream components.

To recapture the loops, run `bun run build:backgrounds` and serve `static/`
on port 1494. Run `node scripts/capture-react-bits.mjs` with FFmpeg and
Playwright Chromium installed. Set `PLAYWRIGHT_MODULE` to the module path when
Playwright is installed outside the repository. Pass component IDs as
arguments to recapture individual loops.
