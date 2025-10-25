use anyhow::{Context, Result};
use clap::{Parser, Subcommand};

mod wallet;
mod keystore;
mod rpc;
mod transaction;
mod token;
mod token_config;
mod gui;
mod logging;

#[derive(Parser)]
#[command(name = "heliovault")]
#[command(about = "A truly open source Solana wallet", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Launch the GUI wallet application
    Gui,
    /// Generate a new wallet keypair
    Generate,
    /// Display wallet balance
    Balance { address: String },
    /// Send SOL to another address
    Send {
        /// Recipient's public key address
        to: String,
        /// Amount of SOL to send
        amount: f64,
        /// Sender's private key (base58 encoded)
        #[arg(long)]
        from_key: String,
    },
    /// List all token accounts for a wallet
    TokenAccounts {
        /// Wallet address to query
        address: String
    },
    /// Get balance of a specific token account
    TokenBalance {
        /// Token account address
        token_account: String
    },
    /// Send SPL tokens to another address
    TokenSend {
        /// Token mint address
        mint: String,
        /// Recipient's public key address
        to: String,
        /// Amount of tokens to send
        amount: f64,
        /// Sender's private key (base58 encoded)
        #[arg(long)]
        from_key: String,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Gui => {
            println!("Launching HelioVault GUI...\n");
            gui::run_gui()?;
        }
        Commands::Generate => {
            println!("Generating new wallet keypair...\n");

            // Generate wallet with secure random seed
            let wallet = wallet::Wallet::generate()?;

            println!("✓ Wallet generated successfully!\n");
            println!("{}", wallet);
            println!("⚠️  WARNING: Store your mnemonic phrase and private key in a secure location.");
            println!("⚠️  Anyone with access to either can access your funds.");
            println!("⚠️  Never share them with anyone or store them online.");
        }
        Commands::Balance { address } => {
            println!("Fetching balance for: {}\n", address);

            // Parse the address
            use solana_sdk::pubkey::Pubkey;
            use std::str::FromStr;

            let pubkey = Pubkey::from_str(&address)
                .context("Invalid address format. Expected a base58 encoded Solana public key.")?;

            // Create RPC client (using devnet by default)
            println!("Connecting to Solana devnet...");
            let rpc_client = rpc::HelioRpcClient::new_devnet();

            // Get balance in lamports
            let balance_lamports = rpc_client.client()
                .get_balance(&pubkey)
                .context("Failed to fetch balance from RPC")?;

            // Convert lamports to SOL (1 SOL = 1_000_000_000 lamports)
            let balance_sol = balance_lamports as f64 / 1_000_000_000.0;

            println!("\n✓ Balance retrieved successfully!");
            println!("  Address: {}", address);
            println!("  Balance: {} SOL ({} lamports)", balance_sol, balance_lamports);
        }
        Commands::Send { to, amount, from_key } => {
            use solana_sdk::pubkey::Pubkey;
            use solana_sdk::signature::{Keypair, Signer};
            use std::str::FromStr;

            println!("Preparing to send {} SOL\n", amount);

            // Validate amount
            if amount <= 0.0 {
                anyhow::bail!("Amount must be greater than 0");
            }

            // Parse and validate recipient address
            let recipient_pubkey = Pubkey::from_str(&to)
                .context("Invalid recipient address format. Expected a base58 encoded Solana public key.")?;

            println!("✓ Recipient address validated: {}", to);

            // Parse sender's private key
            let sender_keypair = Keypair::from_base58_string(&from_key);
            if sender_keypair.pubkey() == Pubkey::default() {
                anyhow::bail!("Invalid private key format. Expected base58 encoded private key.");
            }

            let sender_pubkey = sender_keypair.pubkey();
            println!("✓ Sender address: {}", sender_pubkey);

            // Create RPC client (using devnet by default)
            println!("\nConnecting to Solana devnet...");
            let rpc_client = rpc::HelioRpcClient::new_devnet();

            // Check sender balance
            let sender_balance = rpc_client.client()
                .get_balance(&sender_pubkey)
                .context("Failed to fetch sender balance")?;

            let sender_balance_sol = sender_balance as f64 / 1_000_000_000.0;
            println!("✓ Sender balance: {} SOL ({} lamports)", sender_balance_sol, sender_balance);

            // Convert SOL to lamports
            let lamports_to_send = (amount * 1_000_000_000.0) as u64;

            // Fetch latest blockhash
            println!("\nFetching latest blockhash...");
            let recent_blockhash = transaction::TransactionHelper::fetch_latest_blockhash(rpc_client.client())
                .context("Failed to fetch recent blockhash")?;
            println!("✓ Blockhash: {}", recent_blockhash);

            // Create transfer instruction
            let transfer_instruction = transaction::TransactionHelper::create_transfer_instruction(
                &sender_pubkey,
                &recipient_pubkey,
                lamports_to_send,
            );

            // Build transaction for fee estimation
            let message = solana_sdk::message::Message::new(&[transfer_instruction.clone()], Some(&sender_pubkey));
            let estimated_fee = transaction::TransactionHelper::estimate_fee(rpc_client.client(), &message)
                .context("Failed to estimate transaction fee")?;

            let estimated_fee_sol = estimated_fee as f64 / 1_000_000_000.0;
            println!("\n✓ Estimated fee: {} SOL ({} lamports)", estimated_fee_sol, estimated_fee);

            // Check if sender has enough balance
            let total_required = lamports_to_send + estimated_fee;
            if sender_balance < total_required {
                anyhow::bail!(
                    "Insufficient balance. Required: {} SOL (amount + fee), Available: {} SOL",
                    total_required as f64 / 1_000_000_000.0,
                    sender_balance_sol
                );
            }

            // Display transaction summary
            println!("\n=== Transaction Summary ===");
            println!("  From:      {}", sender_pubkey);
            println!("  To:        {}", recipient_pubkey);
            println!("  Amount:    {} SOL ({} lamports)", amount, lamports_to_send);
            println!("  Fee:       {} SOL ({} lamports)", estimated_fee_sol, estimated_fee);
            println!("  Total:     {} SOL ({} lamports)",
                (total_required as f64) / 1_000_000_000.0, total_required);
            println!("==========================\n");

            // Confirmation prompt
            print!("Do you want to proceed? (yes/no): ");
            use std::io::{self, Write};
            io::stdout().flush()?;

            let mut input = String::new();
            io::stdin().read_line(&mut input)?;
            let input = input.trim().to_lowercase();

            if input != "yes" && input != "y" {
                println!("\n✗ Transaction cancelled");
                return Ok(());
            }

            // Build and sign transaction
            println!("\nBuilding and signing transaction...");
            let transaction_result = transaction::TransactionBuilder::new()
                .add_instruction(transfer_instruction)
                .set_payer(sender_pubkey)
                .set_recent_blockhash(recent_blockhash)
                .build_and_sign(&[&sender_keypair]);

            let signed_transaction = match transaction_result {
                Ok(tx) => tx,
                Err(e) => {
                    anyhow::bail!("Failed to build and sign transaction: {}", e);
                }
            };

            println!("✓ Transaction signed");

            // Simulate transaction
            println!("\nSimulating transaction...");
            let simulation_result = transaction::TransactionHelper::simulate_transaction(
                rpc_client.client(),
                &signed_transaction,
            )?;

            println!("{}", simulation_result);

            if !simulation_result.success {
                anyhow::bail!("Transaction simulation failed. Aborting send.");
            }

            // Send and confirm transaction
            println!("Sending transaction to the network...");
            let signature = transaction::TransactionHelper::send_and_confirm_transaction(
                rpc_client.client(),
                &signed_transaction,
            )?;

            println!("\n✓ Transaction successful!");
            println!("  Signature: {}", signature);
            println!("  View on explorer: https://explorer.solana.com/tx/{}?cluster=devnet", signature);
        }
        Commands::TokenAccounts { address } => {
            use solana_sdk::pubkey::Pubkey;
            use std::str::FromStr;

            println!("Fetching token accounts for: {}\n", address);

            // Parse the address
            let pubkey = Pubkey::from_str(&address)
                .context("Invalid address format. Expected a base58 encoded Solana public key.")?;

            // Create RPC client (using devnet by default)
            println!("Connecting to Solana devnet...");
            let rpc_client = rpc::HelioRpcClient::new_devnet();

            // Get token accounts
            let token_accounts = token::TokenHelper::list_token_accounts(rpc_client.client(), &pubkey)
                .context("Failed to fetch token accounts")?;

            if token_accounts.is_empty() {
                println!("\n✓ No token accounts found for this wallet");
            } else {
                println!("\n✓ Found {} token account(s):\n", token_accounts.len());

                for (idx, account) in token_accounts.iter().enumerate() {
                    println!("Token Account #{}:", idx + 1);
                    println!("  Account Address: {}", account.address);
                    println!("  Token Mint:      {}", account.mint);
                    println!("  Balance:         {} tokens ({} raw)", account.balance(), account.amount);
                    println!("  Decimals:        {}", account.decimals);
                    println!();
                }
            }
        }
        Commands::TokenBalance { token_account } => {
            use solana_sdk::pubkey::Pubkey;
            use std::str::FromStr;

            println!("Fetching token balance for: {}\n", token_account);

            // Parse the token account address
            let token_account_pubkey = Pubkey::from_str(&token_account)
                .context("Invalid token account address format.")?;

            // Create RPC client (using devnet by default)
            println!("Connecting to Solana devnet...");
            let rpc_client = rpc::HelioRpcClient::new_devnet();

            // Get token balance
            let account_info = token::TokenHelper::get_token_balance(rpc_client.client(), &token_account_pubkey)
                .context("Failed to fetch token balance")?;

            println!("\n✓ Token Account Information:");
            println!("  Account Address: {}", account_info.address);
            println!("  Token Mint:      {}", account_info.mint);
            println!("  Owner:           {}", account_info.owner);
            println!("  Balance:         {} tokens ({} raw)", account_info.balance(), account_info.amount);
            println!("  Decimals:        {}", account_info.decimals);
        }
        Commands::TokenSend { mint, to, amount, from_key } => {
            use solana_sdk::pubkey::Pubkey;
            use solana_sdk::signature::{Keypair, Signer};
            use std::str::FromStr;

            println!("Preparing to send {} tokens\n", amount);

            // Validate amount
            if amount <= 0.0 {
                anyhow::bail!("Amount must be greater than 0");
            }

            // Parse mint address
            let mint_pubkey = Pubkey::from_str(&mint)
                .context("Invalid mint address format.")?;

            // Parse recipient address
            let recipient_pubkey = Pubkey::from_str(&to)
                .context("Invalid recipient address format.")?;

            println!("✓ Token mint: {}", mint);
            println!("✓ Recipient address validated: {}", to);

            // Parse sender's private key
            let sender_keypair = Keypair::from_base58_string(&from_key);
            if sender_keypair.pubkey() == Pubkey::default() {
                anyhow::bail!("Invalid private key format. Expected base58 encoded private key.");
            }

            let sender_pubkey = sender_keypair.pubkey();
            println!("✓ Sender address: {}", sender_pubkey);

            // Create RPC client (using devnet by default)
            println!("\nConnecting to Solana devnet...");
            let rpc_client = rpc::HelioRpcClient::new_devnet();

            // Get token metadata
            println!("Fetching token metadata...");
            let token_metadata = token::TokenHelper::get_token_metadata(rpc_client.client(), &mint_pubkey)
                .context("Failed to fetch token metadata")?;

            println!("✓ Token decimals: {}", token_metadata.decimals);

            // Get sender's token account
            let sender_ata = token::TokenHelper::get_associated_token_address(&sender_pubkey, &mint_pubkey);
            println!("✓ Sender token account: {}", sender_ata);

            // Check sender's token balance
            let sender_token_balance = token::TokenHelper::get_token_balance(rpc_client.client(), &sender_ata)
                .context("Failed to fetch sender's token balance. Make sure you have a token account for this mint.")?;

            println!("✓ Sender token balance: {} tokens ({} raw)",
                sender_token_balance.balance(), sender_token_balance.amount);

            // Convert amount to raw token units
            let raw_amount = (amount * 10_f64.powi(token_metadata.decimals as i32)) as u64;

            // Check if sender has enough balance
            if sender_token_balance.amount < raw_amount {
                anyhow::bail!(
                    "Insufficient token balance. Required: {} tokens, Available: {} tokens",
                    amount,
                    sender_token_balance.balance()
                );
            }

            // Get recipient's token account
            let recipient_ata = token::TokenHelper::get_associated_token_address(&recipient_pubkey, &mint_pubkey);
            let recipient_ata_exists = token::TokenHelper::check_token_account_exists(rpc_client.client(), &recipient_ata)?;

            if !recipient_ata_exists {
                println!("\n⚠️  Recipient does not have a token account for this mint.");
                println!("   Associated token account will be created: {}", recipient_ata);
                println!("   (The creation will be paid by the sender)\n");
            } else {
                println!("✓ Recipient token account: {}", recipient_ata);
            }

            // Display transaction summary
            println!("\n=== Transaction Summary ===");
            println!("  Token Mint:    {}", mint_pubkey);
            println!("  From:          {}", sender_pubkey);
            println!("  From Account:  {}", sender_ata);
            println!("  To:            {}", recipient_pubkey);
            println!("  To Account:    {}", recipient_ata);
            println!("  Amount:        {} tokens ({} raw)", amount, raw_amount);
            if !recipient_ata_exists {
                println!("  Note:          Will create recipient's associated token account");
            }
            println!("==========================\n");

            // Confirmation prompt
            print!("Do you want to proceed? (yes/no): ");
            use std::io::{self, Write};
            io::stdout().flush()?;

            let mut input = String::new();
            io::stdin().read_line(&mut input)?;
            let input = input.trim().to_lowercase();

            if input != "yes" && input != "y" {
                println!("\n✗ Transaction cancelled");
                return Ok(());
            }

            // Transfer tokens (with automatic ATA creation if needed)
            println!("\nSending token transfer transaction...");
            let signature = token::TokenHelper::transfer_tokens_with_ata(
                rpc_client.client(),
                &sender_keypair,
                &mint_pubkey,
                &recipient_pubkey,
                raw_amount,
            )?;

            println!("\n✓ Transaction successful!");
            println!("  Signature: {}", signature);
            println!("  View on explorer: https://explorer.solana.com/tx/{}?cluster=devnet", signature);
        }
    }

    Ok(())
}
