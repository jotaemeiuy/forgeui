# ForgeUI — Architecture

## 1. Overview

ForgeUI is a native visual interface designer for GPUI applications, written entirely in Rust.

Its purpose is to provide a visual development environment where developers can design user interfaces, configure widgets, inspect layouts, preview their work, and generate native Rust/GPUI application code.

The architecture prioritizes modularity, separation of concerns, extensibility, and long-term maintainability.

## 2. Core Design Principles

### 2.1 GPUI Native

ForgeUI itself is a native desktop application built with Rust and GPUI.

Generated applications will also use GPUI as their interface framework.

### 2.2 Model Independence

The UI document model must not depend on GPUI.

Widgets, properties, layout definitions, and document structure must be represented independently of the rendering framework.

### 2.3 Separation of Responsibilities

The editor, document model, renderer, project management, and code generator must remain separate components.

### 2.4 Non-destructive Editing

Editing operations should be reversible through an undo/redo history.

### 2.5 Extensibility

New widget types and property definitions should be introduced through a centralized widget registry rather than requiring changes throughout the application.

### 2.6 Generated Code Ownership

Generated applications must be independent Cargo projects. Developers should be able to modify their generated Rust code outside ForgeUI.

## 3. High-Level Architecture

The application is organized into the following logical components:

```text
                  ┌──────────────────────┐
                  │     ForgeUI App      │
                  │   Main Application  │
                  └──────────┬───────────┘
                             │
                  ┌──────────▼───────────┐
                  │     Editor Layer    │
                  │ Canvas / Inspector  │
                  │ Widget Tree / Tools │
                  └──────────┬───────────┘
                             │
                  ┌──────────▼───────────┐
                  │      Core Layer     │
                  │ Commands / History  │
                  │ Selection / State   │
                  └──────────┬───────────┘
                             │
                  ┌──────────▼───────────┐
                  │    Document Model   │
                  │ Widgets / Properties│
                  │ Layout / Hierarchy  │
                  └──────────┬───────────┘
                             │
              ┌──────────────┼──────────────┐
              │              │              │
       ┌──────▼──────┐ ┌─────▼──────┐ ┌─────▼──────┐
       │  Renderer   │ │ Serializer│ │  Codegen   │
       │    GPUI     │ │   JSON    │ │ Rust/GPUI  │
       └─────────────┘ └────────────┘ └────────────┘
```

This diagram represents logical responsibilities, not necessarily the final crate dependency graph.

## 4. Proposed Workspace Structure

The intended Cargo workspace is:

```text
forgeui/
├── Cargo.toml
├── Cargo.lock
├── README.md
├── LICENSE
├── rust-toolchain.toml
├── .gitignore
│
├── crates/
│   ├── forgeui-app/
│   ├── forgeui-core/
│   ├── forgeui-model/
│   ├── forgeui-renderer/
│   ├── forgeui-widgets/
│   ├── forgeui-editor/
│   ├── forgeui-codegen/
│   └── forgeui-project/
│
├── templates/
│   └── gpui-app/
│
├── assets/
│
├── examples/
│
└── docs/
    └── ARCHITECTURE.md
```

The workspace will be introduced incrementally. The initial application can remain a simple Cargo binary until the first architectural boundaries are validated.

## 5. Crate Responsibilities

### forgeui-app

Application entry point and integration layer.

Responsibilities:
- Initialize GPUI.
- Create the main application window.
- Assemble editor components.
- Manage application-level state.
- Coordinate document and project workflows.

### forgeui-core

Editor infrastructure and domain operations.

Responsibilities:
- Editor state.
- Selection management.
- Command execution.
- Undo/redo history.
- Document editing workflows.

This crate coordinates editing operations without owning the visual rendering implementation.

### forgeui-model

The independent UI Document Model.

Responsibilities:
- Widget node definitions.
- Widget identifiers.
- Typed properties.
- Layout definitions.
- Parent/child relationships.
- Document metadata.
- Structural validation.

This crate must not depend on GPUI.

### forgeui-renderer

GPUI-based visual rendering.

Responsibilities:
- Render document nodes.
- Convert model properties into GPUI presentation.
- Render containers and controls.
- Support design and preview rendering modes.

### forgeui-widgets

Widget definitions and registry.

Responsibilities:
- Widget type metadata.
- Property schemas.
- Default values.
- Child constraints.
- Widget categorization.
- Extensible widget registration.

The registry provides the metadata required by the palette, inspector, validator, renderer, and code generator.

### forgeui-editor

Visual editing interface.

Responsibilities:
- Design canvas.
- Widget palette.
- Hierarchical widget tree.
- Property inspector.
- Selection tools.
- Drag and drop.
- Resizing and alignment.
- Zoom and pan.

### forgeui-codegen

Native Rust/GPUI code generation.

Responsibilities:
- Convert UI documents into Rust code.
- Generate widget construction.
- Generate layout structures.
- Resolve widget properties.
- Produce compilable Cargo projects.

The generator should use structured Rust syntax generation rather than relying exclusively on string concatenation.

### forgeui-project

Project and document persistence.

Responsibilities:
- Project creation and loading.
- UI document serialization.
- JSON persistence.
- Asset management.
- Project validation.
- Generated project organization.

## 6. UI Document Model

The document model is the foundation of ForgeUI.

A document represents an interface as a hierarchy of typed widget nodes.

Conceptually:

```text
UiDocument
│
├── metadata
│
└── root
    │
    └── Window
        │
        └── Container
            │
            ├── Label
            │
            └── Button
```

A widget node should contain:

- A stable identifier.
- A widget type.
- A collection of typed properties.
- Layout information.
- Child nodes.
- Optional metadata.

Properties should use explicit value types, such as:

- String
- Boolean
- Integer
- Floating-point number
- Color
- Dimension
- Enumeration
- Resource reference

The model should avoid storing arbitrary GPUI implementation details.

## 7. Widget Registry

The widget registry is the central source of widget metadata.

Each registered widget type should describe:

- Unique widget type identifier.
- Display name.
- Category.
- Default properties.
- Property definitions.
- Accepted child types.
- Layout capabilities.
- Rendering support.
- Code generation support.

The registry must provide consistent metadata to all relevant editor subsystems.

This avoids implementing separate and potentially inconsistent widget definitions in the palette, inspector, renderer, and code generator.

## 8. Editing and Command System

All document modifications should be represented as commands.

Initial command types:

- InsertWidget
- DeleteWidget
- MoveWidget
- ChangeProperty
- ChangeLayout
- DuplicateWidget
- ReparentWidget

Each command should define how it is executed and how its changes can be reversed.

The command system provides the foundation for:

- Undo.
- Redo.
- Consistent editing behavior.
- Future keyboard shortcuts.
- Potential operation grouping.

Commands should operate on the document model, not directly on GPUI views.

## 9. Design Mode and Preview Mode

ForgeUI will provide two separate rendering modes.

### Design Mode

Used for visual editing.

Responsibilities:
- Widget selection.
- Drag and drop.
- Resize handles.
- Alignment guides.
- Layout visualization.
- Property editing.

Interactive controls must not accidentally execute their application behavior while being edited.

### Preview Mode

Used to inspect the resulting interface.

Responsibilities:
- Render the interface as an application UI.
- Enable interactive controls where supported.
- Test layout behavior.
- Inspect the result without editing the document.

Both modes should consume the same underlying UI document.

## 10. Serialization and Persistence

The initial document format will use JSON with Serde.

The format should support:

- Document metadata.
- Widget hierarchy.
- Typed properties.
- Layout definitions.
- Resource references.
- Format versioning.

A possible project structure:

```text
MyProject/
├── project.uiproj
├── Cargo.toml
│
├── ui/
│   ├── main.uidoc
│   ├── settings.uidoc
│   └── about.uidoc
│
├── assets/
│
└── generated/
```

The project format and document format should be versioned to support future migrations.

## 11. Code Generation

The code generator transforms a validated UI document into native Rust/GPUI source code.

Conceptual pipeline:

```text
UI Document
    │
    ▼
Document Validation
    │
    ▼
Widget Resolution
    │
    ▼
Layout Resolution
    │
    ▼
Rust Syntax Generation
    │
    ▼
Generated Cargo Project
```

The generated project should include:

- Cargo manifest.
- Rust source files.
- Required assets.
- Appropriate GPUI dependencies.

The initial generator should prioritize correctness and compilable output over advanced code customization.

## 12. Dependency Boundaries

The intended dependency direction is:

```text
forgeui-app
    │
    ├── forgeui-editor
    ├── forgeui-core
    ├── forgeui-project
    ├── forgeui-renderer
    ├── forgeui-codegen
    └── forgeui-widgets

forgeui-editor
    ├── forgeui-core
    ├── forgeui-model
    ├── forgeui-widgets
    └── forgeui-renderer

forgeui-core
    ├── forgeui-model
    └── forgeui-widgets

forgeui-renderer
    ├── forgeui-model
    └── forgeui-widgets

forgeui-codegen
    ├── forgeui-model
    └── forgeui-widgets

forgeui-project
    └── forgeui-model
```

These are intended logical dependencies. The exact crate graph will be refined during implementation to avoid unnecessary coupling and circular dependencies.

## 13. Development Roadmap

Development should proceed through small, verifiable milestones.

### Phase 1 — Foundation
- Establish the Rust and GPUI application.
- Validate native window creation.
- Establish workspace conventions.
- Define initial document types.

### Phase 2 — Document Infrastructure
- Implement the UI Document Model.
- Implement widget identifiers.
- Implement typed properties.
- Add JSON serialization.
- Implement basic validation.

### Phase 3 — Editor Foundation
- Create the main editor layout.
- Implement the widget palette.
- Implement the document tree.
- Implement the initial canvas.
- Add widget selection.

### Phase 4 — Editing Operations
- Add property inspector.
- Implement widget insertion and deletion.
- Implement drag and drop.
- Add layout editing.
- Implement undo and redo.

### Phase 5 — Rendering and Preview
- Implement GPUI document rendering.
- Separate Design and Preview modes.
- Add interactive preview support.

### Phase 6 — Code Generation
- Generate Rust/GPUI source.
- Generate independent Cargo projects.
- Validate generated applications.

### Phase 7 — Advanced Features
- Multiple documents.
- Asset management.
- Advanced layout tools.
- Alignment guides.
- Zoom and pan.
- Extensible widget definitions.

## 14. Initial Scope and Non-Goals

The initial implementation focuses exclusively on GPUI.

The following are outside the initial scope:

- GTK rendering backend.
- Qt rendering backend.
- Electron or WebView-based editor.
- General-purpose multi-framework UI generation.
- Visual scripting system.

These boundaries keep the initial architecture focused and manageable.

## 15. Architectural Evolution

This document describes the intended architecture, not a claim that every component has already been implemented.

Architecture decisions may evolve as GPUI capabilities and implementation requirements become clearer.

Significant changes should be documented and reflected in the workspace structure.

---

**ForgeUI**  
*Visual interface design for the GPUI ecosystem.*
