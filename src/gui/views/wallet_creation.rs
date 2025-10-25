use gpui::*;
use crate::gui::components::button::{button, ButtonVariant};
use crate::gui::components::text_input::TextInput;
use crate::wallet::Wallet;
use crate::keystore::Keystore;
use crate::gui::app::HelioVaultApp;
use solana_sdk::signature::Keypair;

#[derive(Clone, Copy, PartialEq, Debug)]
enum CreationStep {
    Welcome,
    SetPassword,
    ShowMnemonic,
    ConfirmBackup,
    Complete,
}

pub struct WalletCreationView {
    current_step: CreationStep,
    wallet_name_input: Entity<TextInput>,
    password_input: Entity<TextInput>,
    mnemonic: Option<String>,
    keypair: Option<Keypair>,
    address: Option<String>,
    backup_confirmed: bool,
    app: Option<Entity<HelioVaultApp>>,
}

impl WalletCreationView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        log::info!("Creating WalletCreationView");
        log::debug!("Wallet creation initialized at Welcome step");

        // Create text input entities
        let wallet_name_input = cx.new(|cx| TextInput::new(cx, "My Wallet"));
        let password_input = cx.new(|cx| TextInput::new(cx, "Enter password").password());

        Self {
            current_step: CreationStep::Welcome,
            wallet_name_input,
            password_input,
            mnemonic: None,
            keypair: None,
            address: None,
            backup_confirmed: false,
            app: None,
        }
    }

    pub fn set_app(&mut self, app: Entity<HelioVaultApp>) {
        self.app = Some(app);
    }

    pub fn next_step(&mut self, cx: &mut Context<Self>) {
        let previous_step = self.current_step;
        self.current_step = match self.current_step {
            CreationStep::Welcome => {
                log::info!("User started wallet creation flow");
                CreationStep::SetPassword
            }
            CreationStep::SetPassword => {
                log::info!("User completed password setup, generating wallet");
                // Generate wallet and mnemonic here
                self.generate_wallet();
                CreationStep::ShowMnemonic
            }
            CreationStep::ShowMnemonic => {
                log::info!("User viewed mnemonic, moving to backup confirmation");
                CreationStep::ConfirmBackup
            }
            CreationStep::ConfirmBackup => {
                log::info!("User confirmed backup, saving wallet and completing creation");
                // Save the wallet to keystore
                if let Err(e) = self.save_wallet(cx) {
                    log::error!("Error saving wallet: {}", e);
                    // Still proceed to Complete even if save fails, so user doesn't lose their mnemonic
                    // The mnemonic is already displayed to them
                }
                CreationStep::Complete
            }
            CreationStep::Complete => CreationStep::Complete,
        };
        log::debug!("Wallet creation step changed: {:?} -> {:?}", previous_step, self.current_step);
        cx.notify();
    }

    pub fn previous_step(&mut self, cx: &mut Context<Self>) {
        let previous_step = self.current_step;
        self.current_step = match self.current_step {
            CreationStep::Welcome => CreationStep::Welcome,
            CreationStep::SetPassword => {
                log::info!("User navigated back to welcome screen");
                CreationStep::Welcome
            }
            CreationStep::ShowMnemonic => {
                log::info!("User navigated back to password setup");
                CreationStep::SetPassword
            }
            CreationStep::ConfirmBackup => {
                log::info!("User navigated back to mnemonic display");
                CreationStep::ShowMnemonic
            }
            CreationStep::Complete => CreationStep::ConfirmBackup,
        };
        log::debug!("Wallet creation step changed (back): {:?} -> {:?}", previous_step, self.current_step);
        cx.notify();
    }

    fn generate_wallet(&mut self) {
        log::info!("Generating new wallet keypair and mnemonic");

        match Wallet::generate() {
            Ok(wallet) => {
                self.mnemonic = wallet.mnemonic_phrase();
                self.address = Some(wallet.address());
                self.keypair = Some(wallet.keypair);

                log::info!("Wallet generated successfully");
                log::debug!("Wallet address: {}", self.address.as_ref().unwrap());
                log::debug!("Mnemonic has {} words",
                    self.mnemonic.as_ref().map(|m| m.split_whitespace().count()).unwrap_or(0));
            }
            Err(e) => {
                log::error!("Failed to generate wallet: {}", e);
                // In case of error, set a fallback to prevent crashes
                self.mnemonic = Some("Error: Failed to generate wallet".to_string());
            }
        }
    }

    fn save_wallet(&self, cx: &App) -> Result<(), String> {
        log::info!("Saving wallet to keystore");

        // Get the keypair - if it's None, wallet wasn't generated properly
        let keypair = self.keypair.as_ref()
            .ok_or_else(|| "No keypair available to save".to_string())?;

        // Get wallet name from input
        let wallet_name = self.wallet_name_input.read(cx).content().to_string();
        let wallet_name = if wallet_name.is_empty() {
            "My Wallet".to_string()
        } else {
            wallet_name
        };

        // Get password from input
        let password = self.password_input.read(cx).content().to_string();
        let password = if password.is_empty() {
            "temporary_password".to_string()
        } else {
            password
        };

        // Create keystore and save
        match Keystore::new() {
            Ok(keystore) => {
                match keystore.save_keypair(&wallet_name, keypair, &password) {
                    Ok(path) => {
                        log::info!("Wallet saved successfully to: {}", path.display());
                        Ok(())
                    }
                    Err(e) => {
                        log::error!("Failed to save wallet: {}", e);
                        Err(format!("Failed to save wallet: {}", e))
                    }
                }
            }
            Err(e) => {
                log::error!("Failed to create keystore: {}", e);
                Err(format!("Failed to create keystore: {}", e))
            }
        }
    }

    fn render_step_indicator(&self, step: usize, label: String, is_active: bool) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(40.0))
                    .h(px(40.0))
                    .rounded_full()
                    .bg(if is_active { rgb(0x0066cc) } else { rgb(0x444444) })
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(0xffffff))
                            .child(format!("{}", step)),
                    ),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(if is_active { rgb(0xffffff) } else { rgb(0x999999) })
                    .child(label),
            )
    }

    fn render_welcome(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity().clone();

        div()
            .flex()
            .flex_col()
            .items_center()
            .gap_6()
            .child(
                div()
                    .text_3xl()
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(0xffffff))
                    .child("Create New Wallet"),
            )
            .child(
                div()
                    .text_base()
                    .text_color(rgb(0xcccccc))
                    .text_center()
                    .max_w(px(400.0))
                    .child("You're about to create a new Solana wallet. We'll guide you through the process and help you secure your funds."),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .w(px(400.0))
                    .p_4()
                    .bg(rgb(0x2d2d2d))
                    .rounded_lg()
                    .border_1()
                    .border_color(rgb(0x404040))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(0xffffff))
                            .child("What you'll need:"),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(0xcccccc))
                            .child("• A strong password to encrypt your wallet"),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(0xcccccc))
                            .child("• A safe place to store your recovery phrase"),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(0xcccccc))
                            .child("• 2-3 minutes of your time"),
                    ),
            )
            .child({
                let entity_next = entity.clone();
                div()
                    .flex()
                    .flex_row()
                    .gap_3()
                    .child(
                        button(
                            "Cancel",
                            ButtonVariant::Secondary,
                            |_window, _cx| {
                                // TODO: Handle cancel - navigate back
                            },
                        )
                    )
                    .child(
                        button(
                            "Get Started",
                            ButtonVariant::Primary,
                            move |_window, cx| {
                                entity_next.update(cx, |view, cx| {
                                    view.next_step(cx);
                                });
                            },
                        )
                    )
            })
    }

    fn render_password_step(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity().clone();

        div()
            .flex()
            .flex_col()
            .gap_6()
            .child(
                div()
                    .text_2xl()
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(0xffffff))
                    .child("Secure Your Wallet"),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(0xcccccc))
                    .max_w(px(400.0))
                    .child("Create a strong password to encrypt your wallet. You'll need this password every time you access your wallet."),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .w(px(400.0))
                    .child(
                        // Wallet name input
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(0xcccccc))
                                    .child("Wallet Name"),
                            )
                            .child(self.wallet_name_input.clone()),
                    )
                    .child(
                        // Password input
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(0xcccccc))
                                    .child("Password"),
                            )
                            .child(self.password_input.clone()),
                    ),
            )
            .child({
                let entity_back = entity.clone();
                let entity_next = entity.clone();
                div()
                    .flex()
                    .flex_row()
                    .gap_3()
                    .child(
                        button(
                            "Back",
                            ButtonVariant::Secondary,
                            move |_window, cx| {
                                entity_back.update(cx, |view, cx| {
                                    view.previous_step(cx);
                                });
                            },
                        )
                    )
                    .child(
                        button(
                            "Continue",
                            ButtonVariant::Primary,
                            move |_window, cx| {
                                entity_next.update(cx, |view, cx| {
                                    view.next_step(cx);
                                });
                            },
                        )
                    )
            })
    }

    fn render_mnemonic_step(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mnemonic = self.mnemonic.clone().unwrap_or_default();
        let words: Vec<&str> = mnemonic.split_whitespace().collect();

        div()
            .flex()
            .flex_col()
            .gap_6()
            .child(
                div()
                    .text_2xl()
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(0xffffff))
                    .child("Your Recovery Phrase"),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(0xcccccc))
                            .max_w(px(500.0))
                            .child("Write down these 12 words in order and store them safely. This is the ONLY way to recover your wallet if you lose access."),
                    )
                    .child(
                        div()
                            .p_3()
                            .bg(hsla(0.1, 0.8, 0.5, 0.2))
                            .border_1()
                            .border_color(rgb(0xeab308))
                            .rounded_md()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(0xeab308))
                                    .child("⚠️  Never share your recovery phrase with anyone. HelioVault will never ask for it."),
                            ),
                    ),
            )
            .child(
                // Mnemonic grid
                div()
                    .flex()
                    .flex_wrap()
                    .gap_3()
                    .w(px(500.0))
                    .p_6()
                    .bg(rgb(0x2d2d2d))
                    .rounded_lg()
                    .border_1()
                    .border_color(rgb(0x404040))
                    .children(words.iter().enumerate().map(|(idx, word)| {
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .px_3()
                            .py_2()
                            .bg(rgb(0x1a1a1a))
                            .rounded_md()
                            .min_w(px(140.0))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(0x666666))
                                    .child(format!("{}.", idx + 1)),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .font_family("monospace")
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(0xffffff))
                                    .child(word.to_string()),
                            )
                    })),
            )
            .child({
                let entity_back = cx.entity().clone();
                let entity_next = cx.entity().clone();
                div()
                    .flex()
                    .flex_row()
                    .gap_3()
                    .child(
                        button(
                            "Back",
                            ButtonVariant::Secondary,
                            move |_window, cx| {
                                entity_back.update(cx, |view, cx| {
                                    view.previous_step(cx);
                                });
                            },
                        )
                    )
                    .child(
                        button(
                            "I've Written It Down",
                            ButtonVariant::Primary,
                            move |_window, cx| {
                                entity_next.update(cx, |view, cx| {
                                    view.next_step(cx);
                                });
                            },
                        )
                    )
            })
    }

    fn render_confirm_backup(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity().clone();

        div()
            .flex()
            .flex_col()
            .gap_6()
            .child(
                div()
                    .text_2xl()
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(0xffffff))
                    .child("Confirm Your Backup"),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(0xcccccc))
                    .max_w(px(400.0))
                    .child("Please confirm that you have safely stored your recovery phrase."),
            )
            .child({
                let entity_checkbox = entity.clone();
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .w(px(400.0))
                    .p_4()
                    .bg(rgb(0x2d2d2d))
                    .rounded_lg()
                    .border_1()
                    .border_color(rgb(0x404040))
                    .child(
                        div()
                            .id("backup-checkbox")
                            .flex()
                            .flex_row()
                            .items_start()
                            .gap_3()
                            .cursor_pointer()
                            .on_mouse_down(MouseButton::Left, move |_event, _window, cx| {
                                entity_checkbox.update(cx, |view, cx| {
                                    view.backup_confirmed = !view.backup_confirmed;
                                    cx.notify();
                                });
                            })
                            .child(
                                div()
                                    .w(px(20.0))
                                    .h(px(20.0))
                                    .border_2()
                                    .border_color(rgb(0x0066cc))
                                    .rounded_sm()
                                    .bg(if self.backup_confirmed { rgb(0x0066cc) } else { rgb(0x1a1a1a) }),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_sm()
                                            .text_color(rgb(0xffffff))
                                            .child("I understand that if I lose my recovery phrase, I will lose access to my wallet and funds."),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(0x999999))
                                            .child("HelioVault cannot recover your wallet without your recovery phrase."),
                                    ),
                            ),
                    )
            })
            .child({
                let entity_back = entity.clone();
                let entity_next = entity.clone();
                div()
                    .flex()
                    .flex_row()
                    .gap_3()
                    .child(
                        button(
                            "Back",
                            ButtonVariant::Secondary,
                            move |_window, cx| {
                                entity_back.update(cx, |view, cx| {
                                    view.previous_step(cx);
                                });
                            },
                        )
                    )
                    .child(
                        button(
                            "Create Wallet",
                            ButtonVariant::Primary,
                            move |_window, cx| {
                                entity_next.update(cx, |view, cx| {
                                    view.next_step(cx);
                                });
                            },
                        )
                    )
            })
    }

    fn render_complete(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let app = self.app.clone();

        div()
            .flex()
            .flex_col()
            .items_center()
            .gap_6()
            .child(
                div()
                    .w(px(80.0))
                    .h(px(80.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(hsla(142.0 / 360.0, 0.71, 0.45, 0.2))
                    .rounded_full()
                    .child(
                        div()
                            .text_2xl()
                            .child("✓"),
                    ),
            )
            .child(
                div()
                    .text_3xl()
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(0xffffff))
                    .child("Wallet Created!"),
            )
            .child(
                div()
                    .text_base()
                    .text_color(rgb(0xcccccc))
                    .text_center()
                    .max_w(px(400.0))
                    .child("Your wallet has been successfully created. You can now start using it to send and receive SOL and SPL tokens."),
            )
            .child(
                button(
                    "Go to My Wallets",
                    ButtonVariant::Primary,
                    move |_window, cx| {
                        if let Some(app) = app.as_ref() {
                            app.update(cx, |app, cx| {
                                app.navigate_to_wallet_list(cx);
                            });
                        }
                    },
                )
            )
    }
}

impl Render for WalletCreationView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        log::trace!("Rendering WalletCreationView at step: {:?}", self.current_step);

        div()
            .flex()
            .flex_col()
            .w_full()
            .h_full()
            .bg(rgb(0x1a1a1a))
            .child(
                // Main content area
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .w_full()
                    .h_full()
                    .p_6()
                    .child(
                        // Progress indicator
                        if self.current_step != CreationStep::Welcome && self.current_step != CreationStep::Complete {
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap_4()
                                .mb_8()
                                .child(self.render_step_indicator(1, "Password".to_string(), self.current_step == CreationStep::SetPassword))
                                .child(div().w(px(40.0)).h(px(2.0)).bg(rgb(0x444444)))
                                .child(self.render_step_indicator(2, "Recovery".to_string(), self.current_step == CreationStep::ShowMnemonic))
                                .child(div().w(px(40.0)).h(px(2.0)).bg(rgb(0x444444)))
                                .child(self.render_step_indicator(3, "Confirm".to_string(), self.current_step == CreationStep::ConfirmBackup))
                                .into_any_element()
                        } else {
                            div().into_any_element()
                        }
                    )
                    .child(
                        // Step content
                        match self.current_step {
                            CreationStep::Welcome => self.render_welcome(cx).into_any_element(),
                            CreationStep::SetPassword => self.render_password_step(cx).into_any_element(),
                            CreationStep::ShowMnemonic => self.render_mnemonic_step(cx).into_any_element(),
                            CreationStep::ConfirmBackup => self.render_confirm_backup(cx).into_any_element(),
                            CreationStep::Complete => self.render_complete(cx).into_any_element(),
                        }
                    )
            )
    }
}
