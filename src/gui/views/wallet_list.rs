use gpui::*;
use gpui::prelude::FluentBuilder;
use crate::gui::components::button::{button, ButtonVariant};
use crate::gui::components::network_selector::network_selector;
use crate::gui::app::HelioVaultApp;
use crate::keystore::Keystore;
use crate::rpc::{HelioRpcClient, RpcConfig, ClusterType};
use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;

pub struct WalletListView {
    wallets: Vec<WalletItem>,
    app: Option<Entity<HelioVaultApp>>,
    is_loading: bool,
    current_network: ClusterType,
    notification: Option<Notification>,
}

#[derive(Clone)]
pub struct Notification {
    pub message: String,
    pub notification_type: NotificationType,
}

#[derive(Clone, PartialEq)]
pub enum NotificationType {
    Success,
    Error,
    Warning,
    Info,
}

#[derive(Clone)]
pub struct WalletItem {
    pub name: String,
    pub address: String,
    pub balance: f64,
}

impl WalletListView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        log::info!("Creating WalletListView");
        log::debug!("Wallet list initialized with 0 wallets");

        let mut view = Self {
            // Start with empty wallet list
            wallets: Vec::new(),
            app: None,
            is_loading: false,
            current_network: ClusterType::Devnet, // Default to Devnet
            notification: None,
        };

        // Load wallets asynchronously
        view.load_wallets(cx);

        view
    }

    pub fn set_app(&mut self, app: Entity<HelioVaultApp>) {
        log::debug!("WalletListView: Setting app reference");
        self.app = Some(app);
        log::debug!("WalletListView: App reference set successfully");
    }

    /// Set the network to use for RPC calls
    pub fn set_network(&mut self, network: ClusterType) {
        log::info!("WalletListView: Setting network to {:?}", network);
        self.current_network = network;
    }

    /// Set a notification message
    fn set_notification(&mut self, message: String, notification_type: NotificationType, cx: &mut Context<Self>) {
        self.notification = Some(Notification {
            message,
            notification_type,
        });
        cx.notify();
    }

    /// Clear the current notification
    pub fn clear_notification(&mut self, cx: &mut Context<Self>) {
        self.notification = None;
        cx.notify();
    }

    /// Load wallets from keystore and fetch their balances
    pub fn load_wallets(&mut self, cx: &mut Context<Self>) {
        log::info!("Loading wallets from keystore");
        self.is_loading = true;
        cx.notify();

        let network = self.current_network;

        // Spawn async task to load wallets
        cx.spawn(async move |this, cx| {
            // Load wallet names from keystore
            let keystore = match Keystore::new() {
                Ok(ks) => ks,
                Err(e) => {
                    log::error!("Failed to create keystore: {}", e);
                    return anyhow::Ok(());
                }
            };

            let wallet_names = match keystore.list_wallets() {
                Ok(names) => names,
                Err(e) => {
                    log::error!("Failed to list wallets: {}", e);
                    return anyhow::Ok(());
                }
            };

            log::debug!("Found {} wallet(s) in keystore", wallet_names.len());

            // Create RPC client for balance fetching with the selected network
            log::debug!("Creating RPC client for network: {:?}", network);
            let rpc_client = HelioRpcClient::new(RpcConfig::new(network));

            // Load wallet info and balances
            let mut wallet_items = Vec::new();

            for name in wallet_names {
                log::debug!("Loading wallet: {}", name);

                // Get wallet metadata
                let wallet_info = match keystore.get_wallet_info(&name) {
                    Ok(info) => info,
                    Err(e) => {
                        log::warn!("Failed to load wallet info for '{}': {}", name, e);
                        continue;
                    }
                };

                // Fetch balance
                let balance = match Pubkey::from_str(&wallet_info.public_key) {
                    Ok(pubkey) => {
                        match rpc_client.client().get_balance(&pubkey) {
                            Ok(lamports) => {
                                // Convert lamports to SOL (1 SOL = 1,000,000,000 lamports)
                                lamports as f64 / 1_000_000_000.0
                            },
                            Err(e) => {
                                log::warn!("Failed to fetch balance for '{}': {}", name, e);
                                0.0
                            }
                        }
                    },
                    Err(e) => {
                        log::error!("Invalid public key for '{}': {}", name, e);
                        0.0
                    }
                };

                log::debug!("Loaded wallet '{}' with balance: {} SOL", name, balance);

                wallet_items.push(WalletItem {
                    name: wallet_info.name,
                    address: wallet_info.public_key,
                    balance,
                });
            }

            // Update the view with loaded wallets
            this.update(cx, |view, cx| {
                view.wallets = wallet_items;
                view.is_loading = false;
                log::info!("Wallet list loaded successfully with {} wallet(s)", view.wallets.len());
                cx.notify();
            })?;

            anyhow::Ok(())
        }).detach();
    }

    /// Reload wallets - public method that can be called externally
    pub fn reload(&mut self, cx: &mut Context<Self>) {
        log::info!("Reloading wallet list");
        self.load_wallets(cx);
    }

    /// Request airdrop from Solana faucet (only works on Devnet/Testnet)
    pub fn request_airdrop(&mut self, wallet_address: String, cx: &mut Context<Self>) {
        log::info!("Requesting airdrop for wallet: {}", wallet_address);

        let network = self.current_network;

        // Spawn async task to request airdrop
        cx.spawn(async move |this, cx| {
            // Parse the wallet address
            let pubkey = match Pubkey::from_str(&wallet_address) {
                Ok(pk) => pk,
                Err(e) => {
                    log::error!("Invalid wallet address: {}", e);
                    return anyhow::Ok(());
                }
            };

            log::debug!("Requesting 1 SOL airdrop to: {} on network: {:?}", pubkey, network);

            // Create RPC client with the selected network
            let rpc_client = HelioRpcClient::new(RpcConfig::new(network));

            // Request airdrop (1 SOL = 1,000,000,000 lamports)
            let airdrop_amount = 1_000_000_000; // 1 SOL

            match rpc_client.client().request_airdrop(&pubkey, airdrop_amount) {
                Ok(signature) => {
                    log::info!("Airdrop requested successfully! Signature: {}", signature);
                    log::info!("Waiting for confirmation...");

                    // Show pending notification
                    this.update(cx, |view, cx| {
                        view.set_notification(
                            "Requesting airdrop... This may take a few seconds".to_string(),
                            NotificationType::Info,
                            cx
                        );
                    })?;

                    // Wait for confirmation (this can take a few seconds)
                    match rpc_client.client().confirm_transaction(&signature) {
                        Ok(_) => {
                            log::info!("✓ Airdrop confirmed! Transaction signature: {}", signature);

                            // Add a small delay to allow the balance to propagate on the RPC node
                            std::thread::sleep(std::time::Duration::from_millis(1500));

                            log::info!("Reloading wallet balances...");

                            // Reload the entire wallet list to get fresh balance data
                            this.update(cx, |view, cx| {
                                log::info!("✓ Successfully airdropped 1 SOL! Refreshing all wallet balances...");
                                view.set_notification(
                                    "✓ Successfully airdropped 1 SOL!".to_string(),
                                    NotificationType::Success,
                                    cx
                                );
                                view.reload(cx);
                            })?;
                        },
                        Err(e) => {
                            log::error!("Failed to confirm airdrop transaction: {}", e);
                            log::warn!("Note: The airdrop may still succeed, but confirmation timed out");

                            this.update(cx, |view, cx| {
                                view.set_notification(
                                    "Airdrop requested but confirmation timed out. Check your balance in a moment.".to_string(),
                                    NotificationType::Warning,
                                    cx
                                );
                            })?;
                        }
                    }
                },
                Err(e) => {
                    let error_msg = e.to_string().to_lowercase();

                    this.update(cx, |view, cx| {
                        if error_msg.contains("rate limit") || error_msg.contains("too many requests") {
                            log::warn!("⚠ Airdrop rate limit reached. Please wait a few minutes and try again.");
                            log::info!("Tip: Devnet faucet has a rate limit of ~5 SOL per hour per address");
                            view.set_notification(
                                "⚠ Rate limit reached. Please wait a few minutes before requesting another airdrop.".to_string(),
                                NotificationType::Warning,
                                cx
                            );
                        } else if error_msg.contains("insufficient funds") {
                            log::error!("Faucet has insufficient funds. Try again later or use a different faucet.");
                            view.set_notification(
                                "Faucet has insufficient funds. Try again later.".to_string(),
                                NotificationType::Error,
                                cx
                            );
                        } else {
                            log::error!("Failed to request airdrop: {}", e);
                            log::info!("You can also use the Solana CLI: solana airdrop 1 {}", pubkey);
                            view.set_notification(
                                format!("Failed to request airdrop: {}", e),
                                NotificationType::Error,
                                cx
                            );
                        }
                    })?;
                }
            }

            anyhow::Ok(())
        }).detach();
    }

    fn render_notification(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        self.notification.as_ref().map(|notification| {
            let (bg_color, border_color, text_color) = match notification.notification_type {
                NotificationType::Success => (rgb(0x1a4d2e), rgb(0x2d7a4f), rgb(0x7cff9e)),
                NotificationType::Error => (rgb(0x4d1a1a), rgb(0x7a2d2d), rgb(0xff7c7c)),
                NotificationType::Warning => (rgb(0x4d3d1a), rgb(0x7a6b2d), rgb(0xffc77c)),
                NotificationType::Info => (rgb(0x1a3d4d), rgb(0x2d5a7a), rgb(0x7cc7ff)),
            };

            let view_entity = cx.entity().downgrade();

            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .px_6()
                .py_4()
                .bg(bg_color)
                .border_b_1()
                .border_color(border_color)
                .child(
                    div()
                        .text_sm()
                        .text_color(text_color)
                        .child(notification.message.clone())
                )
                .child(
                    // Close button
                    div()
                        .id("notification-close")
                        .px_2()
                        .py_1()
                        .text_sm()
                        .text_color(text_color)
                        .cursor_pointer()
                        .hover(|style| style.opacity(0.7))
                        .child("✕")
                        .on_mouse_down(MouseButton::Left, move |_, _window, cx| {
                            if let Some(view) = view_entity.upgrade() {
                                view.update(cx, |view, cx| {
                                    view.clear_notification(cx);
                                });
                            }
                        })
                )
        })
    }

    fn render_empty_state(&self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let app = self.app.clone();

        div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_6()
            .w_full()
            .h_full()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_3()
                    .child(
                        // Large icon placeholder
                        div()
                            .w(px(80.0))
                            .h(px(80.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .bg(rgb(0x2d2d2d))
                            .rounded(px(16.0))
                            .child(
                                div()
                                    .text_2xl()
                                    .text_color(rgb(0x666666))
                                    .child("💼"),
                            ),
                    )
                    .child(
                        div()
                            .text_2xl()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(0xffffff))
                            .child("No Wallets Yet"),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(0x999999))
                            .child("Create or import your first wallet to get started"),
                    ),
            )
            .child(
                button(
                    "Create New Wallet",
                    ButtonVariant::Primary,
                    move |_window, cx| {
                        if let Some(app) = app.as_ref() {
                            app.update(cx, |app, cx| {
                                app.navigate_to_wallet_creation(cx);
                            });
                        }
                    },
                )
            )
    }

    fn render_wallet_list(&self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let app = self.app.clone();
        let app_for_network = self.app.clone();

        div()
            .flex()
            .flex_col()
            .w_full()
            .h_full()
            .child(
                // Header with title and add button
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .p_6()
                    .bg(rgb(0x2d2d2d))
                    .border_b_1()
                    .border_color(rgb(0x404040))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_3()
                            .child(
                                // Network selector
                                network_selector(self.current_network, move |network, _window, cx| {
                                    if let Some(app) = app_for_network.as_ref() {
                                        app.update(cx, |app, cx| {
                                            app.change_network(network, cx);
                                        });
                                    }
                                })
                            )
                            .child(
                                button(
                                    "New Wallet",
                                    ButtonVariant::Primary,
                                    move |_window, cx| {
                                        if let Some(app) = app.as_ref() {
                                            app.update(cx, |app, cx| {
                                                app.navigate_to_wallet_creation(cx);
                                            });
                                        }
                                    },
                                )
                            )
                    ),
            )
            .child(
                // Wallet list
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_6()
                    .children(self.wallets.iter().map(|wallet| {
                        self.render_wallet_item(wallet, cx)
                    })),
            )
    }

    fn render_wallet_item(&self, wallet: &WalletItem, cx: &mut Context<Self>) -> impl IntoElement {
        let wallet_address = wallet.address.clone();
        let wallet_address_for_airdrop = wallet.address.clone();
        let wallet_name = wallet.name.clone();
        let wallet_balance = wallet.balance;
        let view_entity = cx.entity().downgrade();
        let app = self.app.clone();
        let app_for_click = self.app.clone();

        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .p_4()
            .bg(rgb(0x2d2d2d))
            .rounded_lg()
            .border_1()
            .border_color(rgb(0x404040))
            .hover(|style| style.bg(rgb(0x353535)).border_color(rgb(0x0066cc)))
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, move |event, _window, cx| {
                log::info!("🖱️  CLICK DETECTED on wallet item!");
                log::debug!("Click event position: {:?}", event.position);
                log::debug!("Wallet name being clicked: {}", wallet_name);

                if let Some(app) = app_for_click.as_ref() {
                    log::debug!("App entity exists, proceeding with navigation");
                    let name = wallet_name.clone();
                    let address = wallet_address.clone();
                    let balance = wallet_balance;

                    log::info!("🚀 Calling navigate_to_wallet_detail for wallet: {}", name);
                    app.update(cx, |app, cx| {
                        log::debug!("Inside app.update closure");
                        app.navigate_to_wallet_detail(name, address, balance, cx);
                    });
                    log::debug!("navigate_to_wallet_detail call completed");
                } else {
                    log::error!("❌ App entity is None! Cannot navigate");
                }
            })
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_3()
                    .child(
                        // Wallet icon
                        div()
                            .w(px(48.0))
                            .h(px(48.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .bg(rgb(0x444444))
                            .rounded_full()
                            .child(
                                div()
                                    .text_xl()
                                    .child("👛"),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_lg()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(0xffffff))
                                    .child(wallet.name.clone()),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .font_family("monospace")
                                    .text_color(rgb(0x999999))
                                    .child(format!("{}...{}",
                                        &wallet.address[..8],
                                        &wallet.address[wallet.address.len()-8..]
                                    )),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_end()
                            .gap_1()
                            .child(
                                div()
                                    .text_lg()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(0xffffff))
                                    .child(format!("{:.4} SOL", wallet.balance)),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(0x999999))
                                    .child("≈ $0.00 USD"),
                            ),
                    )
                    .when(
                        // Only show faucet button on Devnet/Testnet (not Mainnet)
                        self.current_network == ClusterType::Devnet || self.current_network == ClusterType::Testnet,
                        |parent| {
                            parent.child(
                                // Faucet button - child event handlers take precedence in GPUI
                                button(
                                    "💧 Faucet",
                                    ButtonVariant::Secondary,
                                    move |_window, cx| {
                                        log::info!("💧 Faucet button action triggered (not navigating)");
                                        if let Some(view) = view_entity.upgrade() {
                                            view.update(cx, |view, cx| {
                                                view.request_airdrop(wallet_address_for_airdrop.clone(), cx);
                                            });
                                        }
                                    },
                                )
                            )
                        }
                    ),
            )
    }
}

impl Render for WalletListView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        log::trace!("Rendering WalletListView with {} wallets", self.wallets.len());
        div()
            .flex()
            .flex_col()
            .w_full()
            .h_full()
            .bg(rgb(0x1a1a1a))
            .when_some(self.render_notification(cx), |parent, notification| {
                parent.child(notification)
            })
            .child(if self.wallets.is_empty() {
                log::trace!("Rendering empty state");
                self.render_empty_state(window, cx).into_any_element()
            } else {
                log::trace!("Rendering wallet list with {} items", self.wallets.len());
                self.render_wallet_list(window, cx).into_any_element()
            })
    }
}
