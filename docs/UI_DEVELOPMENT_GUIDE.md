# HelioVault UI Development Guide with GPUI

## Table of Contents
1. [Overview](#overview)
2. [GPUI Architecture](#gpui-architecture)
3. [Required UI Elements](#required-ui-elements)
4. [Setting Up GPUI](#setting-up-gpui)
5. [Core Concepts](#core-concepts)
6. [Building UI Components](#building-ui-components)
7. [State Management](#state-management)
8. [Styling System](#styling-system)
9. [Implementation Patterns](#implementation-patterns)
10. [Example Implementations](#example-implementations)

---

## Overview

HelioVault is transitioning from a CLI-only Solana wallet to a full GUI application using **GPUI** (GPU-accelerated UI framework for Rust). This guide provides comprehensive instructions for implementing the wallet's user interface.

### What is GPUI?

GPUI is a GPU-accelerated UI framework developed by Zed Industries for the Zed code editor. It's designed for high-performance, cross-platform desktop applications in Rust.

**Key Features:**
- GPU-accelerated rendering
- Hybrid immediate and retained mode UI
- Declarative component model via the `Render` trait
- Imperative element construction
- Integrated async executor
- Cross-platform (macOS, Linux)
- Web-based layout rules (Flexbox via Taffy)

---

## GPUI Architecture

### Core Components

```
┌─────────────────────────────────────────┐
│           Application                   │
│  - Entry point                          │
│  - Manages app lifecycle                │
└─────────────────────────────────────────┘
                 │
                 ▼
┌─────────────────────────────────────────┐
│              App                        │
│  - Application state context            │
│  - Window management                    │
│  - Global state access                  │
│  - Async task spawning                  │
└─────────────────────────────────────────┘
                 │
                 ▼
┌─────────────────────────────────────────┐
│            Window                       │
│  - Window-specific state                │
│  - Focus management                     │
│  - Event handling                       │
└─────────────────────────────────────────┘
                 │
                 ▼
┌─────────────────────────────────────────┐
│         Context<T>                      │
│  - Provides services                    │
│  - Observes entities                    │
│  - Dispatches actions                   │
└─────────────────────────────────────────┘
                 │
                 ▼
┌─────────────────────────────────────────┐
│          Views (Render)                 │
│  - Implement Render trait               │
│  - Return element trees                 │
└─────────────────────────────────────────┘
                 │
                 ▼
┌─────────────────────────────────────────┐
│          Elements                       │
│  - div(), list(), text()                │
│  - Styled via method chaining           │
└─────────────────────────────────────────┘
```

### Three Registers Pattern

1. **State Management (`Entity`)**: Managed objects in the application
2. **Declarative UI (`Render` trait)**: Views that define what to render
3. **Imperative UI (`Element`)**: Low-level building blocks

---

## Required UI Elements

Based on HelioVault's functionality (see TODO.md), we need the following UI components:

### 1. Main Application Window
- **Purpose**: Container for all views
- **Features**: Menu bar, status bar, navigation

### 2. Wallet Selection/Management Screen
- **Purpose**: Create, import, or select wallets
- **Components**:
  - List of existing wallets
  - "Create New Wallet" button
  - "Import Wallet" button
  - Wallet details (name, address, balance preview)

### 3. Wallet Dashboard
- **Purpose**: Main view after selecting a wallet
- **Components**:
  - Current wallet info (address, network)
  - SOL balance display (large, prominent)
  - Token list (scrollable)
  - Action buttons (Send, Receive, Add Token)
  - Transaction history preview

### 4. Transaction Sending Form
- **Purpose**: Send SOL or SPL tokens
- **Components**:
  - Recipient address input (with validation)
  - Amount input (with max button)
  - Token/SOL selector dropdown
  - Fee estimation display
  - Confirmation button
  - Transaction preview modal

### 5. Transaction History Viewer
- **Purpose**: View past transactions
- **Components**:
  - Scrollable list of transactions
  - Transaction cards (date, type, amount, status)
  - Filtering controls (date range, type)
  - Pagination controls
  - Detail modal for individual transactions

### 6. Token Account Manager
- **Purpose**: View and manage SPL token accounts
- **Components**:
  - Token list with balances
  - Token metadata (symbol, mint address)
  - Add/import token functionality
  - Token detail view

### 7. Settings Panel
- **Purpose**: Configure wallet settings
- **Components**:
  - Network selector (mainnet-beta, devnet, testnet)
  - RPC endpoint configuration
  - Default wallet selection
  - Theme settings (future)
  - Security settings

### 8. Wallet Creation Wizard
- **Purpose**: Guide users through wallet creation
- **Components**:
  - Step indicator (1/2/3)
  - Password input (with strength indicator)
  - Mnemonic phrase display (with copy/backup warning)
  - Confirmation checkbox
  - Navigation buttons (Back, Next, Finish)

### 9. Wallet Import Form
- **Purpose**: Import existing wallets
- **Components**:
  - Import method selector (mnemonic, private key, JSON)
  - Text area for input
  - Password input (for encryption)
  - Validation feedback
  - Import button

### 10. Modal Dialogs
- **Purpose**: Confirmations, alerts, and focused actions
- **Types**:
  - Confirmation dialogs (transaction approval)
  - Alert dialogs (errors, warnings)
  - Loading dialogs (network operations)

### 11. Reusable Components
- **Button**: Primary, secondary, danger variants
- **Input Field**: Text, password, numeric with validation
- **Label**: Text labels with optional tooltips
- **Card**: Container for grouped information
- **List Item**: Reusable list entry with icon
- **Badge**: Status indicators (confirmed, pending, failed)
- **Copy Button**: One-click copy for addresses/keys
- **Loading Spinner**: Activity indicator
- **Toast Notifications**: Non-blocking feedback messages

---

## Setting Up GPUI

### 1. Add Dependency

Update `Cargo.toml`:

```toml
[dependencies]
gpui = "0.2"  # Check for latest version
```

### 2. Basic Application Structure

Create `src/gui/mod.rs`:

```rust
use gpui::*;

pub mod app;
pub mod views;
pub mod components;
pub mod state;

pub fn run_gui() -> Result<()> {
    Application::new().run(|app: &mut App| {
        app.open_window(WindowOptions::default(), |window, app| {
            // Initialize main window
        });
    });

    Ok(())
}
```

### 3. Update main.rs

```rust
mod gui;

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Gui => {
            // Launch GUI mode
            gui::run_gui()?;
        }
        // ... existing CLI commands
    }

    Ok(())
}
```

---

## Core Concepts

### 1. The Render Trait

The `Render` trait is how you define views in GPUI:

```rust
pub trait Render: 'static + Sized {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut Context<'_, Self>
    ) -> impl IntoElement;
}
```

**Key Points:**
- Called when the view needs to be drawn
- Must return something that implements `IntoElement`
- Has access to `Window` and `Context`
- Re-renders when state changes

### 2. Elements

Elements are the building blocks of UI:

- `div()`: Container element (like HTML div)
- `text()`: Text rendering
- `list()`: Scrollable lists
- `uniform_list()`: Optimized for uniform-height items

### 3. Entities

Entities are managed objects that hold state:

```rust
struct MyState {
    counter: usize,
}

// In app initialization:
let entity = app.new_entity(|_| MyState { counter: 0 });
```

### 4. Context

The `Context<T>` provides:
- Access to app services
- Entity observation (`observe()`)
- Action dispatch (`dispatch_action()`)
- Async task spawning (`spawn()`)
- Global state access (`global()`)

---

## Building UI Components

### Basic Component Pattern

```rust
use gpui::*;

pub struct MyComponent {
    label: SharedString,
    value: usize,
}

impl MyComponent {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            value: 0,
        }
    }
}

impl Render for MyComponent {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_2()
            .p_4()
            .bg(rgb(0x2d2d2d))
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(0xcccccc))
                    .child(self.label.clone())
            )
            .child(
                div()
                    .text_2xl()
                    .font_weight(FontWeight::BOLD)
                    .child(format!("{}", self.value))
            )
    }
}
```

---

## State Management

### 1. Local Component State

Use struct fields for component-local state:

```rust
struct Counter {
    count: usize,
}

impl Render for Counter {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let count = self.count;

        div()
            .on_click(move |_event, cx| {
                // Update state (requires entity management)
            })
            .child(format!("Count: {}", count))
    }
}
```

### 2. Global State

Use `App::global()` for app-wide state:

```rust
struct AppState {
    current_wallet: Option<Pubkey>,
    network: Network,
}

// Access in render:
let state = cx.global::<AppState>();
```

### 3. Entity Observation

Observe changes to entities:

```rust
cx.observe(&entity, |this, entity, cx| {
    // Called when entity changes
    cx.notify(); // Trigger re-render
});
```

---

## Styling System

### Flexbox Layout

GPUI uses Taffy for web-like flexbox:

```rust
div()
    .flex()              // Enable flex container
    .flex_col()          // Column direction (default is row)
    .items_center()      // Align items on cross axis
    .justify_between()   // Distribute on main axis
    .gap_4()             // Gap between children
```

### Spacing

```rust
div()
    .p_4()          // Padding: 4 units all sides
    .px_2()         // Padding: 2 units horizontal
    .py_1()         // Padding: 1 unit vertical
    .m_2()          // Margin: 2 units all sides
    .mx_auto()      // Margin: auto horizontal (centering)
```

### Sizing

```rust
div()
    .w(px(400.0))       // Width: 400 pixels
    .h(px(300.0))       // Height: 300 pixels
    .min_w(px(200.0))   // Min width
    .max_w(px(600.0))   // Max width
    .size(px(50.0))     // Both width and height
```

### Colors

```rust
div()
    .bg(rgb(0x2d2d2d))          // Background: dark gray
    .text_color(rgb(0xffffff))  // Text: white
    .border_color(rgb(0x444444))// Border: medium gray
```

Use `hsla()` for colors with alpha:

```rust
.bg(hsla(0.6, 0.8, 0.5, 0.9))  // Hue, Sat, Light, Alpha
```

### Borders

```rust
div()
    .border_1()         // 1px border all sides
    .border_t_2()       // 2px border top
    .rounded_md()       // Medium border radius
```

### Positioning

```rust
div()
    .absolute()         // Absolute positioning
    .top(px(10.0))      // 10px from top
    .left(px(10.0))     // 10px from left
    .right(px(10.0))    // 10px from right
```

### Text Styling

```rust
div()
    .text_sm()                      // Small text size
    .text_2xl()                     // Extra large
    .font_weight(FontWeight::BOLD)  // Bold text
    .italic()                       // Italic style
    .line_through()                 // Strikethrough
```

---

## Implementation Patterns

### Pattern 1: Button Component

```rust
use gpui::*;

pub struct Button {
    label: SharedString,
    variant: ButtonVariant,
    on_click: Option<Box<dyn Fn() + 'static>>,
}

pub enum ButtonVariant {
    Primary,
    Secondary,
    Danger,
}

impl Button {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            variant: ButtonVariant::Primary,
            on_click: None,
        }
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn on_click(mut self, handler: impl Fn() + 'static) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }

    fn bg_color(&self) -> Hsla {
        match self.variant {
            ButtonVariant::Primary => rgb(0x0066cc),
            ButtonVariant::Secondary => rgb(0x666666),
            ButtonVariant::Danger => rgb(0xcc3333),
        }
    }
}

impl Render for Button {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let bg_color = self.bg_color();

        div()
            .px_4()
            .py_2()
            .bg(bg_color)
            .rounded_md()
            .cursor_pointer()
            .hover(|style| style.bg(bg_color.lighten(0.1)))
            .active(|style| style.bg(bg_color.darken(0.1)))
            .on_click(move |_event, _cx| {
                if let Some(handler) = &self.on_click {
                    handler();
                }
            })
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(0xffffff))
                    .child(self.label.clone())
            )
    }
}
```

### Pattern 2: Input Field

```rust
use gpui::*;

pub struct InputField {
    label: SharedString,
    value: SharedString,
    placeholder: SharedString,
    is_password: bool,
    error: Option<SharedString>,
}

impl InputField {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            value: SharedString::default(),
            placeholder: SharedString::default(),
            is_password: false,
            error: None,
        }
    }

    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.placeholder = text.into();
        self
    }

    pub fn password(mut self) -> Self {
        self.is_password = true;
        self
    }

    pub fn error(mut self, message: impl Into<SharedString>) -> Self {
        self.error = Some(message.into());
        self
    }
}

impl Render for InputField {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_1()
            .w_full()
            .child(
                // Label
                div()
                    .text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(0xcccccc))
                    .child(self.label.clone())
            )
            .child(
                // Input box
                div()
                    .px_3()
                    .py_2()
                    .bg(rgb(0x1a1a1a))
                    .border_1()
                    .border_color(if self.error.is_some() {
                        rgb(0xcc3333)
                    } else {
                        rgb(0x444444)
                    })
                    .rounded_md()
                    .focus(|style| style.border_color(rgb(0x0066cc)))
                    // Note: Actual text input handling requires InputHandler trait
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(0xffffff))
                            .child(if self.value.is_empty() {
                                self.placeholder.clone()
                            } else {
                                self.value.clone()
                            })
                    )
            )
            .when_some(self.error.clone(), |this, error| {
                this.child(
                    div()
                        .text_xs()
                        .text_color(rgb(0xcc3333))
                        .child(error)
                )
            })
    }
}
```

### Pattern 3: Scrollable List

```rust
use gpui::*;

pub struct TransactionList {
    transactions: Vec<TransactionItem>,
    scroll_handle: ListScrollHandle,
}

#[derive(Clone)]
pub struct TransactionItem {
    signature: String,
    amount: f64,
    date: String,
    status: TransactionStatus,
}

#[derive(Clone)]
pub enum TransactionStatus {
    Confirmed,
    Pending,
    Failed,
}

impl TransactionList {
    pub fn new(transactions: Vec<TransactionItem>) -> Self {
        Self {
            transactions,
            scroll_handle: ListScrollHandle::default(),
        }
    }
}

impl Render for TransactionList {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let items = self.transactions.clone();

        div()
            .flex()
            .flex_col()
            .w_full()
            .h_full()
            .bg(rgb(0x1a1a1a))
            .child(
                list()
                    .scroll_handle(self.scroll_handle.clone())
                    .children(items.iter().map(|item| {
                        self.render_transaction_item(item)
                    }))
            )
    }
}

impl TransactionList {
    fn render_transaction_item(&self, item: &TransactionItem) -> impl IntoElement {
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .p_3()
            .border_b_1()
            .border_color(rgb(0x2d2d2d))
            .hover(|style| style.bg(rgb(0x252525)))
            .child(
                // Left side: status and info
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::MEDIUM)
                            .child(format!("{}...", &item.signature[..8]))
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(0x999999))
                            .child(item.date.clone())
                    )
            )
            .child(
                // Right side: amount and status
                div()
                    .flex()
                    .flex_col()
                    .items_end()
                    .gap_1()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(0xffffff))
                            .child(format!("{} SOL", item.amount))
                    )
                    .child(
                        self.render_status_badge(&item.status)
                    )
            )
    }

    fn render_status_badge(&self, status: &TransactionStatus) -> impl IntoElement {
        let (text, color) = match status {
            TransactionStatus::Confirmed => ("Confirmed", rgb(0x22c55e)),
            TransactionStatus::Pending => ("Pending", rgb(0xeab308)),
            TransactionStatus::Failed => ("Failed", rgb(0xef4444)),
        };

        div()
            .px_2()
            .py_px()
            .bg(color.opacity(0.2))
            .border_1()
            .border_color(color)
            .rounded_sm()
            .child(
                div()
                    .text_xs()
                    .text_color(color)
                    .child(text)
            )
    }
}
```

### Pattern 4: Modal Dialog

```rust
use gpui::*;

pub struct Modal {
    title: SharedString,
    content: Box<dyn Fn() -> AnyElement>,
    is_open: bool,
}

impl Modal {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            content: Box::new(|| div().into_any()),
            is_open: false,
        }
    }

    pub fn content<F>(mut self, builder: F) -> Self
    where
        F: Fn() -> AnyElement + 'static,
    {
        self.content = Box::new(builder);
        self
    }

    pub fn open(&mut self) {
        self.is_open = true;
    }

    pub fn close(&mut self) {
        self.is_open = false;
    }
}

impl Render for Modal {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        if !self.is_open {
            return div().into_any();
        }

        div()
            .absolute()
            .top(px(0.0))
            .left(px(0.0))
            .w_full()
            .h_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(hsla(0.0, 0.0, 0.0, 0.7))
            .child(
                div()
                    .w(px(500.0))
                    .bg(rgb(0x2d2d2d))
                    .rounded_lg()
                    .p_6()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(
                        // Header
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_lg()
                                    .font_weight(FontWeight::BOLD)
                                    .child(self.title.clone())
                            )
                            .child(
                                // Close button
                                div()
                                    .w(px(24.0))
                                    .h(px(24.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .hover(|style| style.bg(rgb(0x404040)))
                                    .rounded_sm()
                                    .on_click(move |_event, cx| {
                                        // Close modal
                                    })
                                    .child("×")
                            )
                    )
                    .child(
                        // Content
                        (self.content)()
                    )
            )
            .into_any()
    }
}
```

---

## Example Implementations

### Example 1: Wallet Dashboard View

```rust
use gpui::*;
use solana_sdk::pubkey::Pubkey;

pub struct WalletDashboard {
    wallet_address: Pubkey,
    sol_balance: f64,
    token_accounts: Vec<TokenAccount>,
    recent_transactions: Vec<TransactionItem>,
}

#[derive(Clone)]
pub struct TokenAccount {
    mint: String,
    symbol: String,
    balance: f64,
    decimals: u8,
}

impl WalletDashboard {
    pub fn new(wallet_address: Pubkey) -> Self {
        Self {
            wallet_address,
            sol_balance: 0.0,
            token_accounts: Vec::new(),
            recent_transactions: Vec::new(),
        }
    }
}

impl Render for WalletDashboard {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .w_full()
            .h_full()
            .bg(rgb(0x1a1a1a))
            .child(
                // Header with wallet info
                self.render_header()
            )
            .child(
                // Main content area
                div()
                    .flex()
                    .flex_row()
                    .gap_4()
                    .p_6()
                    .child(
                        // Left column: Balances
                        div()
                            .flex()
                            .flex_col()
                            .gap_4()
                            .w(px(400.0))
                            .child(self.render_sol_balance())
                            .child(self.render_token_list())
                    )
                    .child(
                        // Right column: Transactions
                        div()
                            .flex_1()
                            .child(self.render_transaction_history())
                    )
            )
    }
}

impl WalletDashboard {
    fn render_header(&self) -> impl IntoElement {
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .p_4()
            .bg(rgb(0x2d2d2d))
            .border_b_1()
            .border_color(rgb(0x404040))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(0x999999))
                            .child("Wallet Address")
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .text_sm()
                                    .font_family("monospace")
                                    .child(self.wallet_address.to_string())
                            )
                            .child(
                                // Copy button
                                div()
                                    .px_2()
                                    .py_1()
                                    .bg(rgb(0x404040))
                                    .rounded_sm()
                                    .cursor_pointer()
                                    .hover(|style| style.bg(rgb(0x505050)))
                                    .child("Copy")
                            )
                    )
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap_2()
                    .child(
                        // Send button
                        Button::new("Send")
                            .variant(ButtonVariant::Primary)
                            .on_click(|| {
                                // Open send modal
                            })
                    )
                    .child(
                        // Receive button
                        Button::new("Receive")
                            .variant(ButtonVariant::Secondary)
                            .on_click(|| {
                                // Open receive modal
                            })
                    )
            )
    }

    fn render_sol_balance(&self) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_2()
            .p_6()
            .bg(rgb(0x2d2d2d))
            .rounded_lg()
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(0x999999))
                    .child("SOL Balance")
            )
            .child(
                div()
                    .text_4xl()
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(0xffffff))
                    .child(format!("{:.4}", self.sol_balance))
            )
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(0x999999))
                    .child("≈ $0.00 USD")  // Future: add price conversion
            )
    }

    fn render_token_list(&self) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_2()
            .p_4()
            .bg(rgb(0x2d2d2d))
            .rounded_lg()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .mb_2()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::MEDIUM)
                            .child("Token Accounts")
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(0x0066cc))
                            .cursor_pointer()
                            .child("+ Add Token")
                    )
            )
            .child(
                list()
                    .children(self.token_accounts.iter().map(|token| {
                        self.render_token_item(token)
                    }))
            )
    }

    fn render_token_item(&self, token: &TokenAccount) -> impl IntoElement {
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .p_2()
            .rounded_md()
            .hover(|style| style.bg(rgb(0x353535)))
            .cursor_pointer()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(
                        // Token icon placeholder
                        div()
                            .w(px(32.0))
                            .h(px(32.0))
                            .bg(rgb(0x444444))
                            .rounded_full()
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(token.symbol.clone())
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(0x999999))
                                    .child(format!("{}...", &token.mint[..8]))
                            )
                    )
            )
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .child(format!("{:.4}", token.balance))
            )
    }

    fn render_transaction_history(&self) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_2()
            .p_4()
            .bg(rgb(0x2d2d2d))
            .rounded_lg()
            .h_full()
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .mb_2()
                    .child("Recent Transactions")
            )
            .child(
                TransactionList::new(self.recent_transactions.clone())
            )
    }
}
```

### Example 2: Send Transaction Form

```rust
use gpui::*;

pub struct SendForm {
    recipient: String,
    amount: String,
    token_type: TokenType,
    fee_estimate: Option<f64>,
    error: Option<String>,
    is_confirming: bool,
}

#[derive(Clone)]
pub enum TokenType {
    Sol,
    Token { mint: String, symbol: String },
}

impl SendForm {
    pub fn new() -> Self {
        Self {
            recipient: String::new(),
            amount: String::new(),
            token_type: TokenType::Sol,
            fee_estimate: None,
            error: None,
            is_confirming: false,
        }
    }

    fn validate(&self) -> Result<(), String> {
        if self.recipient.is_empty() {
            return Err("Recipient address is required".to_string());
        }

        if self.amount.is_empty() {
            return Err("Amount is required".to_string());
        }

        // Add more validation...
        Ok(())
    }
}

impl Render for SendForm {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_4()
            .w(px(500.0))
            .p_6()
            .bg(rgb(0x2d2d2d))
            .rounded_lg()
            .child(
                div()
                    .text_lg()
                    .font_weight(FontWeight::BOLD)
                    .child("Send Transaction")
            )
            .child(
                // Recipient input
                InputField::new("Recipient Address")
                    .placeholder("Enter Solana address")
            )
            .child(
                // Amount input
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        InputField::new("Amount")
                            .placeholder("0.00")
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .justify_end()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(0x0066cc))
                                    .cursor_pointer()
                                    .child("Max")
                            )
                    )
            )
            .child(
                // Token selector
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(0xcccccc))
                            .child("Asset")
                    )
                    .child(
                        // Dropdown would go here
                        div()
                            .px_3()
                            .py_2()
                            .bg(rgb(0x1a1a1a))
                            .border_1()
                            .border_color(rgb(0x444444))
                            .rounded_md()
                            .cursor_pointer()
                            .child("SOL")
                    )
            )
            .when_some(self.fee_estimate, |this, fee| {
                this.child(
                    div()
                        .flex()
                        .flex_row()
                        .justify_between()
                        .p_3()
                        .bg(rgb(0x1a1a1a))
                        .rounded_md()
                        .child(
                            div()
                                .text_sm()
                                .text_color(rgb(0x999999))
                                .child("Estimated Fee")
                        )
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::MEDIUM)
                                .child(format!("{} SOL", fee))
                        )
                )
            })
            .when_some(self.error.clone(), |this, error| {
                this.child(
                    div()
                        .p_3()
                        .bg(hsla(0.0, 0.7, 0.5, 0.2))
                        .border_1()
                        .border_color(rgb(0xef4444))
                        .rounded_md()
                        .child(
                            div()
                                .text_sm()
                                .text_color(rgb(0xef4444))
                                .child(error)
                        )
                )
            })
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap_2()
                    .justify_end()
                    .child(
                        Button::new("Cancel")
                            .variant(ButtonVariant::Secondary)
                            .on_click(|| {
                                // Close form
                            })
                    )
                    .child(
                        Button::new("Send")
                            .variant(ButtonVariant::Primary)
                            .on_click(|| {
                                // Validate and send
                            })
                    )
            )
    }
}
```

---

## Best Practices

### 1. Component Organization

```
src/gui/
├── mod.rs              # Main GUI module
├── app.rs              # Application setup
├── views/              # Full-screen views
│   ├── dashboard.rs
│   ├── send.rs
│   ├── settings.rs
│   └── wallet_select.rs
├── components/         # Reusable components
│   ├── button.rs
│   ├── input.rs
│   ├── modal.rs
│   └── list_item.rs
└── state/              # State management
    ├── wallet_state.rs
    └── app_state.rs
```

### 2. Styling Consistency

Create a `theme.rs` file for consistent colors:

```rust
pub struct Theme {
    pub bg_primary: Hsla,
    pub bg_secondary: Hsla,
    pub text_primary: Hsla,
    pub text_secondary: Hsla,
    pub accent: Hsla,
    pub danger: Hsla,
    pub success: Hsla,
}

impl Theme {
    pub fn dark() -> Self {
        Self {
            bg_primary: rgb(0x1a1a1a),
            bg_secondary: rgb(0x2d2d2d),
            text_primary: rgb(0xffffff),
            text_secondary: rgb(0x999999),
            accent: rgb(0x0066cc),
            danger: rgb(0xef4444),
            success: rgb(0x22c55e),
        }
    }
}
```

### 3. Error Handling

Always handle async operations and RPC calls gracefully:

```rust
cx.spawn(|this, mut cx| async move {
    match fetch_balance(&address).await {
        Ok(balance) => {
            cx.update(|cx| {
                // Update state with balance
            });
        }
        Err(e) => {
            cx.update(|cx| {
                // Show error to user
            });
        }
    }
});
```

### 4. Performance

- Use `uniform_list()` for long lists with uniform items
- Avoid unnecessary re-renders by minimizing state changes
- Use `cx.observe()` selectively
- Lazy load data when possible

### 5. Accessibility

- Provide keyboard navigation
- Use semantic colors (not just decoration)
- Include focus indicators
- Test with keyboard-only navigation

---

## Next Steps

1. **Set up GPUI dependency** in Cargo.toml
2. **Create GUI module structure** (`src/gui/`)
3. **Implement basic components** (Button, Input, etc.)
4. **Build main window** with navigation
5. **Implement wallet dashboard view**
6. **Add state management** for wallet data
7. **Connect to existing CLI logic** (reuse RPC, transaction modules)
8. **Add error handling and loading states**
9. **Implement remaining views** (send, receive, settings)
10. **Polish and test** the UI

---

## Resources

- **GPUI Documentation**: https://docs.rs/gpui/
- **GPUI Website**: https://www.gpui.rs/
- **Zed Source Code**: https://github.com/zed-industries/zed (reference implementation)
- **Taffy Layout**: https://github.com/DioxusLabs/taffy (layout engine used by GPUI)
- **Solana Documentation**: https://docs.solana.com/

---

## Troubleshooting

### Common Issues

**Problem**: Elements not appearing
- **Solution**: Check that `Render::render()` returns a valid element tree
- Ensure parent containers have explicit sizing (`w_full()`, `h_full()`)

**Problem**: Styling not working
- **Solution**: Verify method chaining order
- Some styles require parent layout context (flex items need flex parent)

**Problem**: State not updating
- **Solution**: Call `cx.notify()` after state changes
- Ensure entity observation is set up correctly

**Problem**: Events not firing
- **Solution**: Check that `.on_click()` is on an interactive element
- Add `.cursor_pointer()` to indicate interactivity

---

## Conclusion

This guide provides a comprehensive foundation for building HelioVault's GUI with GPUI. The framework's performance, Rust-native integration, and declarative API make it ideal for a desktop wallet application.

Start with basic components, build up to complex views, and leverage the existing CLI logic for blockchain operations. GPUI's GPU acceleration ensures smooth, responsive UI even with frequent balance updates and transaction monitoring.

For questions and support, refer to the Zed Discord community and GPUI documentation. Happy coding!
