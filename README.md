# CD.Loop Flow for EffectCraft

Animate a strip of a still image between two mask paths or manual cubic curves. An independent Rust implementation using the EffectCraft WASM ABI 2. Tested with the macOS 0.27 CLI.

1. Download RibbonDrift.wasm from Releases and load it through Effect → Load Effect Plug-in. For persistence on Mac put it in ~/Library/Application Support/EffectCraft/Plug-ins and restart after saving.
2. Apply Distort → CD.Loop Flow. Use Show mesh to position the start, two handles and end of each rail. Draw both in the same direction without crossing.
3. For live masks, draw two non-crossing paths in the same direction. Set mask modes to None and select that layer. Run LoopFlow.jsx once. It binds 17 arc-length samples per rail with expressions. Choose Mask 1 and Mask 2 by their one-based indices in the layer mask stack. Changing either index or editing a mask updates the mesh. Keep both indices valid. Reordering masks changes the selected paths. Running the script again replaces the sample expressions. Turn off Use linked masks to use the manual rails.
4. Check the wireframe and invert a path if needed. Turn off Show mesh and adjust Travel, Feather and Transition. Render one period (default 3 seconds), excluding the endpoint. Manual phase uses Manual Time and Phase instead of the timeline.
5. Use Show Background for compositing, Draw Flow Map for a direction visualization, and Loop Mesh Mode for closed paths. Along Base Points controls linked mesh subdivisions. Across Base Points sets the wireframe guides.

This is an independent approximation. Dense curves can lose detail between samples. Self-intersections can cause seams. Density and speed use bias controls instead of arbitrary curves. Noise and flow-map encoding are approximate. Preview alpha displays the feather mask. ABI 2 requires extra frame memory. Use reduced preview resolution on large layers.

Build and test with Rust stable, rustup target add wasm32-unknown-unknown and ./build.sh.
