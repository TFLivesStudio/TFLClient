# React Bits background renderer

Each catalog entry bundles the original React Bits component from the pinned
source revision and has its own sandboxed document. The launcher only opens
that document while the background is visible. The frame uses the original
pointer events and scales its final canvas to the window's device pixels.
The shaders, intermediate textures, and deliberate pixel-art effects are
preserved. The generated assets include the upstream license.
