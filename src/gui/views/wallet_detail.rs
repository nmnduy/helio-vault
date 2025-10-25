use gpui::*;
use gpui::prelude::FluentBuilder;
use crate::gui::components::button::{button, ButtonVariant};
use crate::gui::app::HelioVaultApp;
use crate::token_config::{TokenConfiguration, TokenInfo};
use crate::rpc::{HelioRpcClient, RpcConfig, ClusterType};
use crate::token::TokenHelper;
use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;

pub struct WalletDetailView {
    wallet_name: String,
    wallet_address: String,
    sol_balance: f64,
    tokens: Vec<TokenDisplay>,
    is_loading: bool,
    app: Option<Entity<HelioVaultApp>>,
    current_network: ClusterType,
    show_token_config: bool,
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

#[derive(Clone, Debug)]
pub struct TokenDisplay {
    pub token_info: TokenInfo,
    pub balance: f64,
    pub raw_amount: u64,
    pub is_loading: bool,
}

impl WalletDetailView {
    pub fn new(
        wallet_name: String,
        wallet_address: String,
        sol_balance: f64,
        network: ClusterType,
        cx: &mut Context<Self>,
    ) -> Self {
        log::info!("🏗️  WalletDetailView::new called");
        log::debug!("  Creating WalletDetailView for wallet: {}", wallet_name);
        log::debug!("  Wallet address: {}", wallet_address);
        log::debug!("  SOL balance: {}", sol_balance);
        log::debug!("  Network: {:?}", network);

        let mut view = Self {
            wallet_name: wallet_name.clone(),
            wallet_address: wallet_address.clone(),
            sol_balance,
            tokens: Vec::new(),
            is_loading: false,
            app: None,
            current_network: network,
            show_token_config: false,
            notification: None,
        };

        log::debug!("✓ WalletDetailView struct initialized");

        // Load token configuration and balances
        log::debug!("Starting token loading...");
        view.load_tokens(cx);

        log::info!("✅ WalletDetailView::new completed for '{}'", wallet_name);
        view
    }

    pub fn set_app(&mut self, app: Entity<HelioVaultApp>) {
        self.app = Some(app);
    }

    /// Load configured tokens and their balances
    fn load_tokens(&mut self, cx: &mut Context<Self>) {
        log::info!("Loading tokens for wallet: {}", self.wallet_address);
        self.is_loading = true;
        cx.notify();

        let wallet_address = self.wallet_address.clone();
        let network = self.current_network;

        cx.spawn(async move |this, cx| {
            // Load token configuration
            let token_config = match TokenConfiguration::load() {
                Ok(config) => config,
                Err(e) => {
                    log::error!("Failed to load token configuration: {}", e);
                    TokenConfiguration::new()
                }
            };

            // Get configured tokens for this wallet
            let configured_tokens = token_config.get_wallet_tokens(&wallet_address);

            log::debug!(
                "Found {} configured tokens for wallet",
                configured_tokens.len()
            );

            // If no tokens configured, use defaults
            let tokens_to_display = if configured_tokens.is_empty() {
                log::debug!("No configured tokens, using defaults");
                vec![
                    token_config
                        .get_token_metadata("EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v")
                        .cloned(),
                    token_config
                        .get_token_metadata("Es9vMFrzaCERmJfrF4H2FYD4KCoNkY11McCe8BenwNYB")
                        .cloned(),
                ]
                .into_iter()
                .flatten()
                .collect()
            } else {
                configured_tokens
            };

            // Create RPC client
            let rpc_client = HelioRpcClient::new(RpcConfig::new(network));

            // Parse wallet address
            let wallet_pubkey = match Pubkey::from_str(&wallet_address) {
                Ok(pk) => pk,
                Err(e) => {
                    log::error!("Invalid wallet address: {}", e);
                    return anyhow::Ok(());
                }
            };

            // Fetch token balances
            let mut token_displays = Vec::new();

            for token_info in tokens_to_display {
                log::debug!("Fetching balance for token: {}", token_info.symbol);

                // Parse token mint
                let mint_pubkey = match Pubkey::from_str(&token_info.mint) {
                    Ok(pk) => pk,
                    Err(e) => {
                        log::warn!("Invalid token mint {}: {}", token_info.symbol, e);
                        continue;
                    }
                };

                // Get associated token account
                let token_account = TokenHelper::get_associated_token_address(&wallet_pubkey, &mint_pubkey);

                // Check if account exists and get balance
                let (balance, raw_amount) = match TokenHelper::get_token_balance(rpc_client.client(), &token_account) {
                    Ok(account_info) => {
                        let balance = account_info.balance();
                        let raw = account_info.amount;
                        log::debug!("Token {} balance: {}", token_info.symbol, balance);
                        (balance, raw)
                    }
                    Err(e) => {
                        log::debug!("Token account not found or error for {}: {}", token_info.symbol, e);
                        (0.0, 0)
                    }
                };

                token_displays.push(TokenDisplay {
                    token_info,
                    balance,
                    raw_amount,
                    is_loading: false,
                });
            }

            // Update the view with loaded tokens
            this.update(cx, |view, cx| {
                view.tokens = token_displays;
                view.is_loading = false;
                log::info!("Tokens loaded successfully: {} tokens", view.tokens.len());
                cx.notify();
            })?;

            anyhow::Ok(())
        })
        .detach();
    }

    /// Reload token balances
    pub fn reload(&mut self, cx: &mut Context<Self>) {
        log::info!("Reloading wallet detail view");
        self.load_tokens(cx);
    }

    /// Toggle token configuration panel
    fn toggle_token_config(&mut self, cx: &mut Context<Self>) {
        self.show_token_config = !self.show_token_config;
        cx.notify();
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

    /// Request airdrop from Solana faucet (only works on Devnet/Testnet)
    pub fn request_airdrop(&mut self, cx: &mut Context<Self>) {
        log::info!("Requesting airdrop for wallet: {}", self.wallet_address);

        let wallet_address = self.wallet_address.clone();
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

                            // Reload balances and show success
                            this.update(cx, |view, cx| {
                                log::info!("✓ Successfully airdropped 1 SOL! Refreshing balances...");
                                view.set_notification(
                                    "✓ Successfully airdropped 1 SOL!".to_string(),
                                    NotificationType::Success,
                                    cx
                                );
                                // Update SOL balance
                                if let Ok(balance) = rpc_client.client().get_balance(&pubkey) {
                                    view.sol_balance = balance as f64 / 1_000_000_000.0;
                                }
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

    fn render_header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let app = self.app.clone();
        let view_entity = cx.entity().downgrade();

        div()
            .flex()
            .flex_col()
            .w_full()
            .bg(rgb(0x2d2d2d))
            .border_b_1()
            .border_color(rgb(0x404040))
            .child(
                // Top bar with back button
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .p_4()
                    .child(
                        button("← Back to Wallets", ButtonVariant::Secondary, move |_window, cx| {
                            if let Some(app) = app.as_ref() {
                                app.update(cx, |app, cx| {
                                    app.navigate_to_wallet_list(cx);
                                });
                            }
                        })
                    )
            )
            .child(
                // Wallet info section
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_6()
                    .child(
                        div()
                            .text_3xl()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(0xffffff))
                            .child(self.wallet_name.clone())
                    )
                    .child(
                        div()
                            .text_sm()
                            .font_family("monospace")
                            .text_color(rgb(0x999999))
                            .child(self.wallet_address.clone())
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_baseline()
                            .gap_2()
                            .mt_4()
                            .child(
                                div()
                                    .text_3xl()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(0xffffff))
                                    .child(format!("{:.4}", self.sol_balance))
                            )
                            .child(
                                div()
                                    .text_xl()
                                    .text_color(rgb(0x999999))
                                    .child("SOL")
                            )
                    )
                    .when(
                        // Only show faucet button on Devnet/Testnet (not Mainnet)
                        self.current_network == ClusterType::Devnet || self.current_network == ClusterType::Testnet,
                        |parent| {
                            parent.child(
                                div()
                                    .mt_4()
                                    .child(
                                        button(
                                            "💧 Request Airdrop (1 SOL)",
                                            ButtonVariant::Primary,
                                            move |_window, cx| {
                                                if let Some(view) = view_entity.upgrade() {
                                                    view.update(cx, |view, cx| {
                                                        view.request_airdrop(cx);
                                                    });
                                                }
                                            },
                                        )
                                    )
                            )
                        }
                    )
            )
    }

    fn render_token_list_header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let view_entity = cx.entity().downgrade();

        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .px_6()
            .py_4()
            .bg(rgb(0x1a1a1a))
            .border_b_1()
            .border_color(rgb(0x404040))
            .child(
                div()
                    .text_xl()
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(0xffffff))
                    .child("Tokens")
            )
            .child(
                button("⚙ Configure Tokens", ButtonVariant::Secondary, move |_window, cx| {
                    if let Some(view) = view_entity.upgrade() {
                        view.update(cx, |view, cx| {
                            view.toggle_token_config(cx);
                        });
                    }
                })
            )
    }

    fn render_token_item(&self, token: &TokenDisplay, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .px_6()
            .py_4()
            .bg(rgb(0x2d2d2d))
            .border_b_1()
            .border_color(rgb(0x404040))
            .hover(|style| style.bg(rgb(0x353535)))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_3()
                    .child(
                        // Token icon placeholder
                        div()
                            .w(px(40.0))
                            .h(px(40.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .bg(rgb(0x444444))
                            .rounded_full()
                            .child(
                                div()
                                    .text_lg()
                                    .text_color(rgb(0xffffff))
                                    .child(token.token_info.symbol.chars().next().unwrap_or('T').to_string())
                            )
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
                                    .child(token.token_info.symbol.clone())
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(rgb(0x999999))
                                    .child(token.token_info.name.clone())
                            )
                    )
            )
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
                            .child(format!("{:.4}", token.balance))
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(0x999999))
                            .child(format!("{} {}", token.token_info.symbol, token.token_info.symbol))
                    )
            )
    }

    fn render_empty_token_list(&self, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_4()
            .py_12()
            .child(
                div()
                    .text_3xl()
                    .child("🪙")
            )
            .child(
                div()
                    .text_xl()
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(0xffffff))
                    .child("No Tokens Configured")
            )
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(0x999999))
                    .child("Click 'Configure Tokens' to add tokens to display")
            )
    }

    fn render_loading(&self, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_4()
            .py_12()
            .child(
                div()
                    .text_lg()
                    .text_color(rgb(0x999999))
                    .child("Loading tokens...")
            )
    }
}

impl Render for WalletDetailView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        log::trace!("🎨 WalletDetailView::render called for wallet: {}", self.wallet_name);
        log::trace!("  SOL balance: {}, Tokens: {}, Loading: {}",
            self.sol_balance, self.tokens.len(), self.is_loading);

        div()
            .flex()
            .flex_col()
            .w_full()
            .h_full()
            .bg(rgb(0x1a1a1a))
            .when_some(self.render_notification(cx), |parent, notification| {
                parent.child(notification)
            })
            .child(self.render_header(cx))
            .child(self.render_token_list_header(cx))
            .child(
                div()
                    .id("token-list-scroll")
                    .flex()
                    .flex_col()
                    .w_full()
                    .overflow_scroll()
                    .child(
                        if self.is_loading {
                            self.render_loading(cx).into_any_element()
                        } else if self.tokens.is_empty() {
                            self.render_empty_token_list(cx).into_any_element()
                        } else {
                            div()
                                .flex()
                                .flex_col()
                                .children(self.tokens.iter().map(|token| {
                                    self.render_token_item(token, cx)
                                }))
                                .into_any_element()
                        }
                    )
            )
    }
}
