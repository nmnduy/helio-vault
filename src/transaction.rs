use anyhow::{Context, Result};
use solana_sdk::{
    hash::Hash,
    instruction::Instruction,
    message::Message,
    pubkey::Pubkey,
    signature::{Keypair, Signature},
    transaction::Transaction,
};
use solana_client::rpc_client::RpcClient;

/// Transaction builder for creating and signing Solana transactions
pub struct TransactionBuilder {
    instructions: Vec<Instruction>,
    payer: Option<Pubkey>,
    recent_blockhash: Option<Hash>,
}

impl TransactionBuilder {
    /// Create a new transaction builder
    pub fn new() -> Self {
        Self {
            instructions: Vec::new(),
            payer: None,
            recent_blockhash: None,
        }
    }

    /// Add an instruction to the transaction
    pub fn add_instruction(mut self, instruction: Instruction) -> Self {
        self.instructions.push(instruction);
        self
    }

    /// Set the fee payer for the transaction
    pub fn set_payer(mut self, payer: Pubkey) -> Self {
        self.payer = Some(payer);
        self
    }

    /// Set the recent blockhash for the transaction
    pub fn set_recent_blockhash(mut self, blockhash: Hash) -> Self {
        self.recent_blockhash = Some(blockhash);
        self
    }

    /// Build the transaction (requires payer and blockhash to be set)
    pub fn build(self) -> Result<Transaction> {
        let payer = self.payer.context("Fee payer not set")?;
        let _recent_blockhash = self.recent_blockhash.context("Recent blockhash not set")?;

        if self.instructions.is_empty() {
            anyhow::bail!("Transaction has no instructions");
        }

        let message = Message::new(&self.instructions, Some(&payer));
        let transaction = Transaction::new_unsigned(message);

        Ok(Transaction {
            signatures: vec![Signature::default(); transaction.message.header.num_required_signatures as usize],
            message: transaction.message,
        })
    }

    /// Build and sign the transaction with the provided signers
    pub fn build_and_sign(self, signers: &[&Keypair]) -> Result<Transaction> {
        let payer = self.payer.context("Fee payer not set")?;
        let recent_blockhash = self.recent_blockhash.context("Recent blockhash not set")?;

        if self.instructions.is_empty() {
            anyhow::bail!("Transaction has no instructions");
        }

        if signers.is_empty() {
            anyhow::bail!("No signers provided");
        }

        let message = Message::new_with_blockhash(&self.instructions, Some(&payer), &recent_blockhash);
        let mut transaction = Transaction::new_unsigned(message);
        transaction.try_sign(signers, recent_blockhash)
            .context("Failed to sign transaction")?;

        Ok(transaction)
    }
}

impl Default for TransactionBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// Helper functions for transaction operations
pub struct TransactionHelper;

impl TransactionHelper {
    /// Fetch the latest blockhash from the network
    pub fn fetch_latest_blockhash(rpc_client: &RpcClient) -> Result<Hash> {
        rpc_client
            .get_latest_blockhash()
            .context("Failed to fetch latest blockhash")
    }

    /// Sign a transaction with the provided keypairs
    pub fn sign_transaction(
        transaction: &mut Transaction,
        signers: &[&Keypair],
        recent_blockhash: Hash,
    ) -> Result<()> {
        transaction
            .try_sign(signers, recent_blockhash)
            .context("Failed to sign transaction")
    }

    /// Simulate a transaction before sending
    pub fn simulate_transaction(
        rpc_client: &RpcClient,
        transaction: &Transaction,
    ) -> Result<SimulationResult> {
        let result = rpc_client
            .simulate_transaction(transaction)
            .context("Failed to simulate transaction")?;

        Ok(SimulationResult {
            success: result.value.err.is_none(),
            error: result.value.err.map(|e| format!("{:?}", e)),
            logs: result.value.logs.unwrap_or_default(),
            units_consumed: result.value.units_consumed.unwrap_or(0),
        })
    }

    /// Create a simple SOL transfer instruction
    pub fn create_transfer_instruction(
        from: &Pubkey,
        to: &Pubkey,
        lamports: u64,
    ) -> Instruction {
        solana_sdk::system_instruction::transfer(from, to, lamports)
    }

    /// Estimate the transaction fee
    pub fn estimate_fee(rpc_client: &RpcClient, message: &Message) -> Result<u64> {
        rpc_client
            .get_fee_for_message(message)
            .context("Failed to estimate transaction fee")
    }

    /// Send and confirm a transaction
    pub fn send_and_confirm_transaction(
        rpc_client: &RpcClient,
        transaction: &Transaction,
    ) -> Result<Signature> {
        rpc_client
            .send_and_confirm_transaction(transaction)
            .context("Failed to send and confirm transaction")
    }

    /// Send a transaction without waiting for confirmation
    pub fn send_transaction(
        rpc_client: &RpcClient,
        transaction: &Transaction,
    ) -> Result<Signature> {
        rpc_client
            .send_transaction(transaction)
            .context("Failed to send transaction")
    }
}

/// Result of a transaction simulation
#[derive(Debug)]
pub struct SimulationResult {
    pub success: bool,
    pub error: Option<String>,
    pub logs: Vec<String>,
    pub units_consumed: u64,
}

impl std::fmt::Display for SimulationResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.success {
            writeln!(f, "✓ Simulation successful")?;
            writeln!(f, "  Compute units consumed: {}", self.units_consumed)?;
        } else {
            writeln!(f, "✗ Simulation failed")?;
            if let Some(error) = &self.error {
                writeln!(f, "  Error: {}", error)?;
            }
        }

        if !self.logs.is_empty() {
            writeln!(f, "\n  Program logs:")?;
            for log in &self.logs {
                writeln!(f, "    {}", log)?;
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solana_sdk::system_instruction;

    #[test]
    fn test_transaction_builder_empty() {
        let builder = TransactionBuilder::new();
        let result = builder.build();
        assert!(result.is_err());
        // The error should be about fee payer first, since that's checked before instructions
        let error_msg = result.unwrap_err().to_string();
        assert!(error_msg.contains("Fee payer") || error_msg.contains("instructions"));
    }

    #[test]
    fn test_transaction_builder_no_payer() {
        let instruction = system_instruction::transfer(
            &Pubkey::new_unique(),
            &Pubkey::new_unique(),
            1000,
        );

        let builder = TransactionBuilder::new()
            .add_instruction(instruction);

        let result = builder.build();
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Fee payer not set"));
    }

    #[test]
    fn test_transaction_builder_no_blockhash() {
        let payer = Pubkey::new_unique();
        let instruction = system_instruction::transfer(
            &payer,
            &Pubkey::new_unique(),
            1000,
        );

        let builder = TransactionBuilder::new()
            .add_instruction(instruction)
            .set_payer(payer);

        let result = builder.build();
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Recent blockhash not set"));
    }

    #[test]
    fn test_create_transfer_instruction() {
        let from = Pubkey::new_unique();
        let to = Pubkey::new_unique();
        let lamports = 1_000_000;

        let instruction = TransactionHelper::create_transfer_instruction(&from, &to, lamports);

        assert_eq!(instruction.program_id, solana_sdk::system_program::id());
        assert_eq!(instruction.accounts.len(), 2);
        assert_eq!(instruction.accounts[0].pubkey, from);
        assert_eq!(instruction.accounts[1].pubkey, to);
    }
}
