use gpui::*;
use crate::gui::views::wallet_list::WalletListView;
use crate::gui::views::wallet_creation::WalletCreationView;
use crate::rpc::ClusterType;

#[derive(Clone, Copy, PartialEq)]
pub enum AppView {
    WalletList,
    WalletCreation,
}

pub struct HelioVaultApp {
    current_view: AppView,
    current_network: ClusterType,
    wallet_list_view: Option<Entity<WalletListView>>,
    wallet_creation_view: Option<Entity<WalletCreationView>>,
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
        div()
            .flex()
            .w_full()
            .h_full()
            .bg(rgb(0x1a1a1a))
            .child(match self.current_view {
                AppView::WalletList => {
                    if let Some(view) = &self.wallet_list_view {
                        view.clone().into_any_element()
                    } else {
                        div().into_any_element()
                    }
                }
                AppView::WalletCreation => {
                    if let Some(view) = &self.wallet_creation_view {
                        view.clone().into_any_element()
                    } else {
                        div().into_any_element()
                    }
                }
            })
    }
}
