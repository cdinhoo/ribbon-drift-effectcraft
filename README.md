# CD.Loop Flow for EffectCraft

Animate a strip of a still image between two cubic curves. An independent Rust implementation using the EffectCraft WASM ABI 2. Tested with the macOS 0.27 CLI.

1. Download RibbonDrift.wasm from Releases and load it through Effect → Load Effect Plug-in. For persistence on Mac put it in ~/Library/Application Support/EffectCraft/Plug-ins and restart after saving.
2. Apply Distort → CD.Loop Flow. Use Show mesh to position the start, two handles and end of each rail. Draw both in the same direction without crossing.
3. Alternatively draw two open masks with two vertices each, set mask modes to None, select just that layer and run LoopFlow.jsx. It copies the first two mask shapes at the current time into the first CD.Loop Flow effect, creating it if necessary. Rerunning replaces those rail values. This is a snapshot, not a live binding. Use unanimated controls for import.
4. Turn off Show mesh. Adjust Travel, Feather and Transition. Render one period (default 3 seconds), excluding the endpoint. Manual phase lets you keyframe a cycle from 0 to 1.

The mesh uses 64 segments. Self-intersections can cause seams. No external flow maps. ABI 2 ensures time-dependent redraws and requires extra frame memory. Use reduced preview resolution on large layers.

Build and test with Rust stable, rustup target add wasm32-unknown-unknown and ./build.sh.
