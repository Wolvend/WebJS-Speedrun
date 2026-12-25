# Build and review a scene

Maker runs a single scene in Rust and displays it in a local Three.js viewport. The editor, CLI, and MCP tools share the committed scene and its revision. Start the editor with the [README commands](../README.md#open-the-editor), then open the address printed by Maker.

## Place models and preview edits

1. Find a prefab in the model library. Select it, then click the viewport to place it or choose **Add here**.
2. Select an object in the viewport or in the Scene list. Use **Properties** for exact coordinates, rotation, scale, and color. Press **F** to frame it.
3. Use **Move**, **Array**, or **Snap** to preview a layout change. Drag or set the tool inputs and inspect the preview. Choose **Apply preview** to commit it or **Discard** to clear it. An unapplied preview leaves the project revision and file as they were.
4. Use **Undo** or **Redo** to step through committed changes in the current session. Maker saves each successful edit to the project file. The history belongs to the running session.

Press **Ctrl+K** to search commands, objects, or models. Select the scope before typing. The separate command field accepts scene commands and typed JSON edit operations. See [Agent editing](../AGENT-EDITING.md).

## Share visual context

- Open **AI view**, choose **Whole scene** or **Selection**, and choose a camera angle. Maker renders a small construction JPEG locally. Choose **Copy AI brief** to copy the request and revision-specific preview settings. The brief is structured text you can give to a compatible MCP client.
- Use the WebGL viewport to judge curved surfaces, materials, and lighting. Use **Export guides** to save the aligned RGB and linear-depth images with their camera manifest.
- Use **Project JSON** to export the current committed scene. Keep the source project and its exports in a directory you control.

## Recover from a stale edit

If another editor changes the scene, a request pinned to the older revision is rejected. Read the current revision, verify that your target objects still exist, and rebuild the preview or edit before retrying. If a whole-scene CPU preview reaches its work limit, select an object and retry. A successful edit with a preview error is already saved. Inspect the returned revision before retrying any operation.

For automation, use the [MCP and CLI examples](../AGENT-EDITING.md) and keep Maker on a [trusted loopback host](../SECURITY.md).
