# ForgeUI

### Design beautiful native interfaces. Build them with Rust.

ForgeUI is an open-source visual interface designer for [GPUI](https://gpui.rs/), built entirely with Rust.

Inspired by tools like GNOME Glade, ForgeUI aims to bring visual UI development to the GPUI ecosystem through an intuitive drag-and-drop editor, a powerful property inspector, live previews, and native Rust code generation.

The goal is simple: **design visually, customize freely, and generate real GPUI applications.**

## Vision

Building desktop interfaces with Rust and GPUI is powerful, but creating complex layouts still requires writing and maintaining UI code manually.

ForgeUI aims to bridge that gap by providing a visual development environment where developers can compose interfaces, organize widgets, configure properties, preview designs, and generate standalone Rust projects.

ForgeUI is designed to complement code, not replace it.

## Planned Features

### Visual Interface Designer
- Drag-and-drop widget placement.
- Interactive design canvas.
- Hierarchical widget tree.
- Selection, resizing and alignment tools.
- Zoom, pan and grid snapping.

### Property Inspector
- Dynamic widget properties.
- Dimensions, spacing and alignment.
- Colors, typography and styling.
- Component-specific configuration.

### Widget Library
- Containers and layout components.
- Buttons, labels and input controls.
- Navigation components.
- Extensible custom widget definitions.

### Live Preview
- Real-time interface rendering.
- Separate design and preview modes.
- Interactive component testing.
- Layout inspection and validation.

### Rust Code Generation
- Generate native GPUI code.
- Export independent Cargo projects.
- Organize generated code and resources.
- Preserve custom application logic.

## Architecture

ForgeUI is designed around a modular Rust architecture.

The UI Document Model will remain independent of the rendering engine, allowing documents to be serialized, validated, rendered and converted into Rust code.

Planned modules:

| Module | Responsibility |
|---|---|
| `forgeui-app` | Main application and workspace |
| `forgeui-core` | Editor state, commands and history |
| `forgeui-model` | UI document representation |
| `forgeui-renderer` | Visual rendering and canvas |
| `forgeui-widgets` | Widget definitions and registry |
| `forgeui-editor` | Visual editing tools |
| `forgeui-codegen` | Rust code generation |
| `forgeui-project` | Project and asset management |

## Technology Stack

- **Rust** — Core language.
- **GPUI** — Native user interface.
- **Cargo** — Project and dependency management.
- **Serde** — Document serialization.
- **JSON** — UI document format.
- **Syn & Quote** — Rust code generation.

## Platform

Initial development targets Linux, with a focus on native Wayland and X11 environments.

## Project Status

**Early development — foundation phase.**

The project is currently establishing its development environment, application architecture and initial GPUI workspace.

All features listed above are planned capabilities, not claims of existing functionality.

See the [development roadmap](docs/ROADMAP.md) for the current state and implementation milestones.

## Project Philosophy

- **Native first:** Build desktop applications using Rust and GPUI.
- **Visual development:** Make interface composition intuitive.
- **Code ownership:** Generated projects belong to their developers.
- **Extensibility:** Support new widgets and capabilities.
- **Modularity:** Separate the editor, document model and renderer.
- **Open source:** Build a tool the Rust and GPUI communities can improve together.

## Contributing

ForgeUI is in its early stages. Contributions, architectural discussions, ideas and feedback will be welcome as the project matures.

## License

To be determined.
