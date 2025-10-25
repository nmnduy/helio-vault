use gpui::*;
use crate::gui::views::wallet_list::WalletListView;
use crate::gui::views::wallet_creation::WalletCreationView;
use crate::gui::views::wallet_detail::WalletDetailView;
use crate::rpc::ClusterType;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum AppView {
    WalletList,
    WalletCreation,
    WalletDetail,
}

pub struct HelioVaultApp {
    current_view: AppView,
    current_network: ClusterType,
    wallet_list_view: Option<Entity<WalletListView>>,
    wallet_creation_view: Option<Entity<WalletCreationView>>,
    wallet_detail_view: Option<Entity<WalletDetailView>>,
}

impl HelioVaultApp {
    pub fn new(cx: &mut Context<Self>) -> Self {
        log::info!("Initializing HelioVault application");

        // Create initial wallet list view
        log::debug!("Creating wallet list view");
        let wallet_list_view = cx.new(|cx| WalletListView::new(cx));

        // Get a reference to self to pass to the view
        let app_entity = cx.entity().clone();
        wallet_list_view.update(cx, |view, _cx| {
            view.set_app(app_entity);
        });

        log::info!("Application initialized successfully with WalletList view");
        Self {
            current_view: AppView::WalletList,
            current_network: ClusterType::Devnet, // Default to Devnet
            wallet_list_view: Some(wallet_list_view),
            wallet_creation_view: None,
            wallet_detail_view: None,
        }
    }

    pub fn navigate_to_wallet_creation(&mut self, cx: &mut Context<Self>) {
        log::info!("Navigating to wallet creation view");

        // Create wallet creation view if it doesn't exist
        if self.wallet_creation_view.is_none() {
            log::debug!("Creating new wallet creation view instance");
            let wallet_creation_view = cx.new(|cx| WalletCreationView::new(cx));

            // Set the app reference
            let app_entity = cx.entity().clone();
            wallet_creation_view.update(cx, |view, _cx| {
                view.set_app(app_entity);
            });

            self.wallet_creation_view = Some(wallet_creation_view);
        } else {
            log::debug!("Reusing existing wallet creation view");
        }

        self.current_view = AppView::WalletCreation;
        cx.notify();
        log::debug!("Navigation to wallet creation completed");
    }

    pub fn navigate_to_wallet_list(&mut self, cx: &mut Context<Self>) {
        log::info!("Navigating to wallet list view");

        // Reload the wallet list to show any newly created wallets
        if let Some(wallet_list_view) = &self.wallet_list_view {
            wallet_list_view.update(cx, |view, cx| {
                view.reload(cx);
            });
        }

        self.current_view = AppView::WalletList;
        cx.notify();
        log::debug!("Navigation to wallet list completed");
    }

    pub fn navigate_to_wallet_detail(
        &mut self,
        wallet_name: String,
        wallet_address: String,
        sol_balance: f64,
        cx: &mut Context<Self>,
    ) {
        log::info!("📍 navigate_to_wallet_detail called for: {}", wallet_name);
        log::debug!("  Wallet address: {}", wallet_address);
        log::debug!("  SOL balance: {}", sol_balance);
        log::debug!("  Current network: {:?}", self.current_network);
        log::debug!("  Current view before navigation: {:?}", self.current_view);

        // Create wallet detail view
        log::debug!("Creating new WalletDetailView entity...");
        let wallet_detail_view = cx.new(|cx| {
            log::debug!("Inside cx.new closure for WalletDetailView");
            WalletDetailView::new(
                wallet_name.clone(),
                wallet_address.clone(),
                sol_balance,
                self.current_network,
                cx,
            )
        });
        log::debug!("✓ WalletDetailView entity created");

        // Set the app reference
        log::debug!("Setting app reference on WalletDetailView...");
        let app_entity = cx.entity().clone();
        wallet_detail_view.update(cx, |view, _cx| {
            view.set_app(app_entity);
        });
        log::debug!("✓ App reference set");

        log::debug!("Updating current_view to WalletDetail...");
        self.wallet_detail_view = Some(wallet_detail_view);
        self.current_view = AppView::WalletDetail;
        log::debug!("  Current view after navigation: {:?}", self.current_view);

        log::debug!("Calling cx.notify() to trigger re-render...");
        cx.notify();
        log::info!("✅ Navigation to wallet detail completed successfully!");
    }

    /// Get the current network
    pub fn current_network(&self) -> ClusterType {
        self.current_network
    }

    /// Change the network and reload wallet balances
    pub fn change_network(&mut self, network: ClusterType, cx: &mut Context<Self>) {
        log::info!("Changing network from {:?} to {:?}", self.current_network, network);

        if self.current_network == network {
            log::debug!("Network unchanged, skipping reload");
            return;
        }

        self.current_network = network;

        // Reload wallet balances with the new network
        if let Some(wallet_list_view) = &self.wallet_list_view {
            wallet_list_view.update(cx, |view, cx| {
                view.set_network(network);
                view.reload(cx);
            });
        }

        cx.notify();
        log::info!("Network changed to {:?}", network);
    }

}

impl Render for HelioVaultApp {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        log::trace!("🖼️  HelioVaultApp::render - Current view: {:?}", self.current_view);

        div()
            .flex()
            .w_full()
            .h_full()
            .bg(rgb(0x1a1a1a))
            .child(match self.current_view {
                AppView::WalletList => {
                    log::trace!("  Rendering WalletList view");
                    if let Some(view) = &self.wallet_list_view {
                        log::trace!("  ✓ WalletList view exists");
                        view.clone().into_any_element()
                    } else {
                        log::warn!("  ❌ WalletList view is None!");
                        div().into_any_element()
                    }
                }
                AppView::WalletCreation => {
                    log::trace!("  Rendering WalletCreation view");
                    if let Some(view) = &self.wallet_creation_view {
                        log::trace!("  ✓ WalletCreation view exists");
                        view.clone().into_any_element()
                    } else {
                        log::warn!("  ❌ WalletCreation view is None!");
                        div().into_any_element()
                    }
                }
                AppView::WalletDetail => {
                    log::trace!("  Rendering WalletDetail view");
                    if let Some(view) = &self.wallet_detail_view {
                        log::trace!("  ✓ WalletDetail view exists, rendering it now");
                        view.clone().into_any_element()
                    } else {
                        log::error!("  ❌ WalletDetail view is None! This should not happen!");
                        div()
                            .child("ERROR: Wallet detail view not initialized")
                            .into_any_element()
                    }
                }
            })
    }
}
