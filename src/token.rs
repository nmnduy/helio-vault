use anyhow::{Context, Result};
use solana_client::rpc_client::RpcClient;
use solana_sdk::{
    pubkey::Pubkey,
    signature::{Keypair, Signer},
    transaction::Transaction,
    instruction::Instruction,
    program_pack::Pack,
};
use spl_token::state::{Account as TokenAccount, Mint};
use spl_associated_token_account::get_associated_token_address;

/// Token account information
#[derive(Debug, Clone)]
pub struct TokenAccountInfo {
    pub address: Pubkey,
    pub mint: Pubkey,
    pub owner: Pubkey,
    pub amount: u64,
    pub decimals: u8,
}

impl TokenAccountInfo {
    /// Get the token balance as a human-readable amount
    pub fn balance(&self) -> f64 {
        self.amount as f64 / 10_f64.powi(self.decimals as i32)
    }
}

/// Token mint metadata
#[derive(Debug, Clone)]
pub struct TokenMetadata {
    pub mint: Pubkey,
    pub decimals: u8,
    pub supply: u64,
    pub freeze_authority: Option<Pubkey>,
    pub mint_authority: Option<Pubkey>,
}

/// Helper struct for SPL token operations
pub struct TokenHelper;

impl TokenHelper {
    /// List all token accounts owned by a wallet
    pub fn list_token_accounts(
        client: &RpcClient,
        owner: &Pubkey,
    ) -> Result<Vec<TokenAccountInfo>> {
        use solana_account_decoder::UiAccountEncoding;
        use solana_client::rpc_config::{RpcAccountInfoConfig, RpcProgramAccountsConfig};
        use solana_client::rpc_filter::{RpcFilterType, Memcmp};

        // Get token accounts owned by the wallet
        let config = RpcProgramAccountsConfig {
            filters: Some(vec![
                RpcFilterType::Memcmp(Memcmp::new_raw_bytes(32, owner.to_bytes().to_vec())),
            ]),
            account_config: RpcAccountInfoConfig {
                encoding: Some(UiAccountEncoding::Base64),
                ..RpcAccountInfoConfig::default()
            },
            ..RpcProgramAccountsConfig::default()
        };

        let accounts = client
            .get_program_accounts_with_config(&spl_token::id(), config)
            .context("Failed to fetch token accounts")?;

        let mut token_accounts = Vec::new();

        for (pubkey, account) in accounts {
            // Deserialize token account data
            let account_data = TokenAccount::unpack(&account.data)
                .context("Failed to deserialize token account")?;

            // Get mint info to get decimals
            let mint_info = Self::get_token_metadata(client, &account_data.mint)?;

            token_accounts.push(TokenAccountInfo {
                address: pubkey,
                mint: account_data.mint,
                owner: account_data.owner,
                amount: account_data.amount,
                decimals: mint_info.decimals,
            });
        }

        Ok(token_accounts)
    }

    /// Get token balance for a specific token account
    pub fn get_token_balance(
        client: &RpcClient,
        token_account: &Pubkey,
    ) -> Result<TokenAccountInfo> {
        let account_data = client
            .get_account(token_account)
            .context("Failed to fetch token account")?;

        let token_account_data = TokenAccount::unpack(&account_data.data)
            .context("Failed to deserialize token account")?;

        // Get mint info to get decimals
        let mint_info = Self::get_token_metadata(client, &token_account_data.mint)?;

        Ok(TokenAccountInfo {
            address: *token_account,
            mint: token_account_data.mint,
            owner: token_account_data.owner,
            amount: token_account_data.amount,
            decimals: mint_info.decimals,
        })
    }

    /// Get token metadata (mint information)
    pub fn get_token_metadata(
        client: &RpcClient,
        mint: &Pubkey,
    ) -> Result<TokenMetadata> {
        let account_data = client
            .get_account(mint)
            .context("Failed to fetch mint account")?;

        let mint_data = Mint::unpack(&account_data.data)
            .context("Failed to deserialize mint account")?;

        Ok(TokenMetadata {
            mint: *mint,
            decimals: mint_data.decimals,
            supply: mint_data.supply,
            freeze_authority: mint_data.freeze_authority.into(),
            mint_authority: mint_data.mint_authority.into(),
        })
    }

    /// Get or create an associated token account
    pub fn get_associated_token_address(
        wallet: &Pubkey,
        mint: &Pubkey,
    ) -> Pubkey {
        get_associated_token_address(wallet, mint)
    }

    /// Create an instruction to create an associated token account
    pub fn create_associated_token_account_instruction(
        payer: &Pubkey,
        wallet: &Pubkey,
        mint: &Pubkey,
    ) -> Instruction {
        spl_associated_token_account::instruction::create_associated_token_account(
            payer,
            wallet,
            mint,
            &spl_token::id(),
        )
    }

    /// Check if an associated token account exists
    pub fn check_token_account_exists(
        client: &RpcClient,
        token_account: &Pubkey,
    ) -> Result<bool> {
        match client.get_account(token_account) {
            Ok(_) => Ok(true),
            Err(_) => Ok(false),
        }
    }

    /// Create a token transfer instruction
    pub fn create_transfer_instruction(
        source: &Pubkey,
        destination: &Pubkey,
        authority: &Pubkey,
        amount: u64,
    ) -> Result<Instruction> {
        let instruction = spl_token::instruction::transfer(
            &spl_token::id(),
            source,
            destination,
            authority,
            &[],
            amount,
        )?;

        Ok(instruction)
    }

    /// Transfer SPL tokens from one account to another
    pub fn transfer_tokens(
        client: &RpcClient,
        from_keypair: &Keypair,
        source_token_account: &Pubkey,
        destination_token_account: &Pubkey,
        amount: u64,
    ) -> Result<String> {
        // Get recent blockhash
        let recent_blockhash = client
            .get_latest_blockhash()
            .context("Failed to fetch recent blockhash")?;

        // Create transfer instruction
        let transfer_ix = Self::create_transfer_instruction(
            source_token_account,
            destination_token_account,
            &from_keypair.pubkey(),
            amount,
        )?;

        // Build and sign transaction
        let mut transaction = Transaction::new_with_payer(
            &[transfer_ix],
            Some(&from_keypair.pubkey()),
        );

        transaction.sign(&[from_keypair], recent_blockhash);

        // Send transaction
        let signature = client
            .send_and_confirm_transaction(&transaction)
            .context("Failed to send transaction")?;

        Ok(signature.to_string())
    }

    /// Transfer tokens with automatic ATA creation if needed
    pub fn transfer_tokens_with_ata(
        client: &RpcClient,
        from_keypair: &Keypair,
        mint: &Pubkey,
        recipient: &Pubkey,
        amount: u64,
    ) -> Result<String> {
        let from_pubkey = from_keypair.pubkey();

        // Get source associated token account
        let source_ata = Self::get_associated_token_address(&from_pubkey, mint);

        // Get destination associated token account
        let dest_ata = Self::get_associated_token_address(recipient, mint);

        // Check if destination ATA exists
        let dest_exists = Self::check_token_account_exists(client, &dest_ata)?;

        let mut instructions = Vec::new();

        // If destination doesn't exist, create it
        if !dest_exists {
            let create_ata_ix = Self::create_associated_token_account_instruction(
                &from_pubkey,
                recipient,
                mint,
            );
            instructions.push(create_ata_ix);
        }

        // Add transfer instruction
        let transfer_ix = Self::create_transfer_instruction(
            &source_ata,
            &dest_ata,
            &from_pubkey,
            amount,
        )?;
        instructions.push(transfer_ix);

        // Get recent blockhash
        let recent_blockhash = client
            .get_latest_blockhash()
            .context("Failed to fetch recent blockhash")?;

        // Build and sign transaction
        let mut transaction = Transaction::new_with_payer(
            &instructions,
            Some(&from_pubkey),
        );

        transaction.sign(&[from_keypair], recent_blockhash);

        // Send transaction
        let signature = client
            .send_and_confirm_transaction(&transaction)
            .context("Failed to send transaction")?;

        Ok(signature.to_string())
    }
}
