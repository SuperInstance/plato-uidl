# plato-uidl — Universal Interface Description Language

Parse declarative UI descriptions into structured component trees. Define interfaces with text — components, layouts, actions — that any renderer can consume.

**Part of the [Plato](https://github.com/SuperInstance/plato-shell) ecosystem.**

## What This Gives You

- **Declarative components** — Text, Badge, Button, Input, Chart, List
- **Layout primitives** — Vertical, Horizontal, Grid with configurable gaps
- **Action bindings** — components can declare actions (`on_click`, `on_submit`)
- **Attribute maps** — arbitrary key-value pairs on any component
- **Text parser** — parse UIDL from plain text strings

## Quick Start

```rust
use plato_uidl::UIDLParser;

let doc = UIDLParser::parse(r#"
component status-badge Badge text="Active" color="green"
component temp-value Text content="23.5°C"
component toggle-btn Button label="Toggle" action="device.on('light')"

layout Vertical
  status-badge
  temp-value
  toggle-btn
"#)?;

for comp in doc.components() {
    println!("{}: {:?}", comp.id, comp.component_type);
}
```

## How It Fits

Defines the interface layer for agent-facing UIs. [mud2scummvm](https://github.com/SuperInstance/mud2scummvm) uses UIDL to compose visual scenes from MUD state. [plato-shell](https://github.com/SuperInstance/plato-shell) can render rooms as UIDL for any frontend.

## Installation

```toml
[dependencies]
plato-uidl = "0.1"
```

## License

MIT
