# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

HelioVault is a truly open source Solana wallet implementation built with Rust. It leverages the Solana core library (solana-sdk, solana-client, solana-program v2.1) to provide a secure, performant wallet solution with full compatibility with the Solana ecosystem.

The project uses a CLI interface built with `clap` for command parsing and has dependencies on `ratatui` and `crossterm` (suggesting a TUI component is planned or under development).

Work to be done at `TODO.md`

## Build and Development Commands

```bash
# Build the project
cargo build

# Build in release mode
cargo build --release

# Run the wallet CLI
cargo run -- <command>

# Run with specific commands
cargo run -- generate        # Generate a new wallet keypair
cargo run -- balance <addr>  # Check balance for an address

# Run tests
cargo test

# Run a specific test
cargo test <test_name>

# Check code without building
cargo check

# Format code
cargo fmt

# Lint with Clippy
cargo clippy
```

## Architecture

**Entry Point**: `src/main.rs` - CLI application using clap for command parsing

**Current Command Structure**:
- `generate` - Keypair generation (TODO: not yet implemented at src/main.rs:26)
- `balance <address>` - Balance checking (TODO: not yet implemented at src/main.rs:30)

**Key Dependencies**:
- Solana SDK v2.1 - Core blockchain interaction
- Tokio (async runtime with full features) - For async operations
- Serde/Serde_json - Serialization
- Anyhow - Error handling
- Ratatui + Crossterm - Terminal UI (likely for interactive wallet features)

The codebase is in early development with a basic CLI skeleton in place. The main functionality (keypair generation, balance checking, transaction signing) is marked as TODO and needs implementation.

## UI Development with GPUI

HelioVault is transitioning to a full GUI application using **GPUI** (GPU-accelerated UI framework). See `docs/UI_DEVELOPMENT_GUIDE.md` for comprehensive implementation details.

### UI Development Approach

When implementing UI features:

1. **Follow GPUI Patterns**:
   - Use the `Render` trait for declarative views
   - Build with element primitives (`div()`, `text()`, `list()`)
   - Style via method chaining (e.g., `.flex().flex_col().gap_4()`)
   - Use entities for state management

2. **Component Structure**:
   ```
   src/gui/
   ├── mod.rs              # Main GUI module & entry point
   ├── app.rs              # Application setup and lifecycle
   ├── views/              # Full-screen views (dashboard, send, etc.)
   ├── components/         # Reusable UI components (buttons, inputs, modals)
   └── state/              # State management (wallet state, app state)
   ```

3. **Implementation Workflow**:
   - Start by creating the component struct with necessary state fields
   - Implement the `Render` trait with the `render()` method
   - Build element tree using GPUI's element API with method chaining
   - Add event handlers (`.on_click()`, etc.) for interactivity
   - Use `cx.spawn()` for async operations (RPC calls, etc.)
   - Update state and call `cx.notify()` to trigger re-renders

4. **Styling Guidelines**:
   - Use consistent colors from a theme (see UI guide for theme pattern)
   - Follow flexbox layout with explicit sizing where needed
   - Dark theme colors: bg_primary `0x1a1a1a`, bg_secondary `0x2d2d2d`, accent `0x0066cc`
   - Add hover/active/focus states for interactive elements
   - Include `.cursor_pointer()` on clickable elements

5. **Reuse Existing Logic**:
   - The CLI implementation in `src/main.rs` contains core Solana logic
   - Reuse wallet generation, RPC client, transaction signing code
   - GUI layer is just a visual interface over existing functionality
   - Avoid duplicating blockchain logic between CLI and GUI

6. **Key GPUI Concepts**:
   - **Render trait**: Defines how a view renders (`render()` method returns elements)
   - **Elements**: Building blocks like `div()`, `text()`, `list()`
   - **Entities**: Managed state objects created with `app.new_entity()`
   - **Context**: Provides app services, entity observation, async spawning
   - **Method chaining**: All styling done via chained methods (`.px_4().py_2().bg()`)

### Example: Creating a New View

```rust
use gpui::*;

pub struct MyView {
    title: SharedString,
    counter: usize,
}

impl Render for MyView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_4()
            .p_6()
            .bg(rgb(0x1a1a1a))
            .child(
                div()
                    .text_lg()
                    .font_weight(FontWeight::BOLD)
                    .child(self.title.clone())
            )
            .child(
                div()
                    .child(format!("Count: {}", self.counter))
            )
    }
}
```

### Running the GUI

Once implemented, the GUI will be launched via:

```bash
cargo run -- gui
```

This will be added as a new CLI command that starts the GPUI application window.
