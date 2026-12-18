# ForgeUI Development Roadmap

ForgeUI aims to provide a visual interface designer for native Rust applications built with GPUI, inspired by tools such as [GNOME Glade](https://glade.gnome.org/).

The intended workflow is:

1. Compose an interface visually from registered widgets.
2. Edit the hierarchy, layout and properties in the designer.
3. Save the design as a portable ForgeUI document.
4. Preview the interface as a GPUI application.
5. Export a standalone Rust/GPUI project.

## Product and format direction

GPUI does not provide a standard external UI document format equivalent to GTK's Builder format. ForgeUI will therefore own a versioned `.forgeui` document format, initially represented as JSON using the existing UI document model.

The ForgeUI document is the editable source of truth. Rust/GPUI code is generated as an export artifact; generated code is not parsed back into a design document. This keeps editing predictable and avoids promising round-trip support for arbitrary Rust code.

## Current state

The project has the initial Rust/GPUI application, model, widget registry, validation, editor commands and undo/redo foundation. The application currently includes:

- A widget palette with validated insertion.
- A document tree and selectable widgets.
- A first visual canvas renderer for windows, containers, labels, buttons and text inputs.
- Canvas selection highlighting and basic flex direction, spacing, alignment and justification.
- A basic property inspector with boolean toggles.
- Delete, undo and redo controls.
- A movable, resizable window with a minimum size and panels that adapt to its dimensions.
- JSON serialization methods in the model, but no project-level open/save workflow.

The canvas renderer is an initial approximation, not yet a separate design/preview renderer; grid and absolute layouts, validation diagnostics, project open/save and generated application export remain pending.

## Milestones

### 1. Live design canvas

- [x] Render the built-in window, container, label, button and text input widgets with GPUI.
- [x] Show selection on the canvas and preserve the document hierarchy.
- [x] Render the basic flex direction, gap, alignment and justification settings.
- [ ] Resolve widget presentation from registry metadata rather than hard-coded built-in types.
- [ ] Support grid and absolute layouts.
- [ ] Keep design-time controls separate from the controls in a running preview.
- [ ] Display validation diagnostics in the editor.

**Done when:** adding or changing a supported widget is reflected in the canvas, and invalid documents show actionable diagnostics.

### 2. Complete editing workflow

- Edit string, numeric, boolean, color and enum properties using suitable controls.
- Reorder and reparent widgets through the tree and canvas.
- Add keyboard shortcuts for common operations.
- Preserve validation and undo/redo behavior for every edit.

**Done when:** a user can build and refine a small interface without editing document data manually.

### 3. Projects and persistence

- Define a versioned `.forgeui` project/document format.
- Add create, open, save and save-as flows.
- Preserve document state across application restarts.
- Report malformed files and unsupported versions without silently replacing data.

**Done when:** a project can be saved, reopened and edited with its hierarchy and properties intact.

### 4. Preview mode

- Render the same document without design-time selection and editing decorations.
- Enable supported controls in preview mode.
- Allow the user to switch between design and preview without losing editor state.

**Done when:** preview uses the same document and widget definitions as the design canvas.

### 5. Rust/GPUI export

- Generate a standalone Cargo project from a validated document.
- Generate compilable Rust for supported widgets, properties and layouts.
- Keep generated files separate from the editable `.forgeui` source.
- Verify exported projects with formatting, compilation and focused tests.

**Done when:** a saved design can be exported, built and launched as an independent GPUI application.

### 6. Designer quality and extensibility

- Add adjustable side panels, alignment guides and useful layout controls.
- Support more widget definitions through the registry.
- Improve accessibility, error presentation and interaction tests.
- Document how to add or customize supported widgets.

**Done when:** common design tasks are discoverable, reliable and extensible without duplicating widget metadata across the application.

## Suggested implementation order

Prioritize the live canvas first, then complete property editing and hierarchy operations. Add project persistence before relying on the designer for real work. Implement preview and code export after the document can be edited and reopened reliably.

Each milestone should remain small enough to validate independently. A widget or layout should not be advertised as supported in preview or export until its behavior is implemented and tested there.
