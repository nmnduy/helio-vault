# TODO - HelioVault Wallet Implementation

## Core Wallet Operations

### 1. Keypair Generation
- [x] Implement secure random seed generation
- [x] Generate Ed25519 keypair using solana-sdk
- [x] Display public key and private key securely
- [x] Add BIP39 mnemonic phrase generation (12/24 word seed phrases)

### 2. Keypair Storage
- [x] Create secure keystore module
- [x] Implement encryption for private keys (AES-256-GCM or similar)
- [x] Store encrypted keypairs in `~/.heliovault/wallets/`
- [x] Add password-based key derivation (PBKDF2 or Argon2)
- [x] Implement keystore file format (JSON with metadata)

### 3. Wallet Import
- [ ] Import from BIP39 mnemonic seed phrase
- [ ] Import from raw private key (base58)
- [ ] Import from keypair JSON file
- [ ] Validate imported keys before storage

## Blockchain Connectivity

### 4. RPC Client Module
- [ ] Create `src/rpc.rs` for RPC client abstraction
- [ ] Configure connection to Solana clusters (mainnet-beta, devnet, testnet)
- [ ] Implement connection health checks
- [ ] Add retry logic and timeout handling
- [ ] Support custom RPC endpoints

### 5. Network Selection
- [ ] Add CLI flag for network selection (`--network`)
- [ ] Store default network in config file
- [ ] Display current network in CLI output
- [ ] Support environment variable for network override

### 6. Balance Checking
- [x] Implement SOL balance query via RPC
- [x] Display balance in SOL (not lamports)
- [x] Add formatted output with proper decimals
- [ ] Cache balance with TTL for performance

## Transaction Features

### 7. Transaction Creation and Signing
- [x] Create `src/transaction.rs` module
- [x] Build transaction instructions
- [x] Sign transactions with wallet keypair
- [x] Implement recent blockhash fetching
- [x] Add transaction simulation before sending

### 8. SOL Transfers
- [x] Implement `send` command for SOL transfers
- [x] Validate recipient addresses
- [x] Calculate and display transaction fees
- [x] Add confirmation prompt before sending
- [x] Broadcast signed transactions to network
- [x] Display transaction signature upon success

### 9. SPL Token Support
- [x] Add `spl-token` dependency
- [x] List token accounts for a wallet
- [x] Check token balances
- [x] Implement token transfer functionality
- [x] Create associated token accounts if needed
- [x] Support token metadata display (name, symbol, decimals)

### 10. Transaction History
- [ ] Query transaction signatures for an address
- [ ] Fetch and parse transaction details
- [ ] Display formatted transaction history
- [ ] Add filtering by date range
- [ ] Support pagination for large histories
- [ ] Show transaction status (confirmed/finalized)

## Configuration Management

### 11. Config File
- [ ] Create `src/config.rs` module
- [ ] Define config structure (default network, RPC URLs, etc.)
- [ ] Store config in `~/.heliovault/config.toml`
- [ ] Implement config loading and saving
- [ ] Add `config` command to view/edit settings
- [ ] Support multiple wallet profiles

## User Interface

### 12. GUI (Graphical User Interface with GPUI)
- [ ] Add `gpui` dependency to Cargo.toml (https://www.gpui.rs/)
- [ ] Create `src/gui/` module structure
- [ ] Implement main application window with GPUI
- [ ] Design and implement wallet selection screen
- [ ] Create balance dashboard view with real-time updates
- [ ] Implement transaction sending form with validation
- [ ] Add transaction history viewer with filtering
- [ ] Design settings/preferences panel
- [ ] Implement responsive layout system
- [ ] Add loading states and error displays
- [ ] Support keyboard shortcuts and accessibility features

### 13. Error Handling and UX
- [ ] Create custom error types in `src/error.rs`
- [ ] Implement `From` conversions for common errors
- [ ] Add user-friendly error messages
- [ ] Implement logging with `tracing` or `env_logger`
- [ ] Add verbose mode for debugging
- [ ] Show loading indicators for network operations

## Testing

### 14. Unit Tests
- [ ] Test keypair generation and validation
- [ ] Test encryption/decryption of keystores
- [ ] Test transaction building and signing
- [ ] Test config file parsing
- [ ] Test input validation functions
- [ ] Achieve >80% code coverage

### 15. Integration Tests
- [ ] Set up Solana test validator in CI
- [ ] Test full wallet creation flow
- [ ] Test SOL transfers on testnet
- [ ] Test token operations on testnet
- [ ] Test RPC error handling
- [ ] Add end-to-end CLI tests

## Future Enhancements (Nice to Have)

- [ ] Hardware wallet support (Ledger)
- [ ] Multi-signature wallet support
- [ ] Stake account management
- [ ] NFT viewing and transfers
- [ ] Address book for saved contacts
- [ ] QR code generation for addresses
- [ ] Export transactions to CSV
- [ ] Web3.js compatibility mode
- [ ] Theme customization (light/dark modes)
- [ ] Multiple language support (i18n)
- [ ] Notification system for incoming transactions
- [ ] Portfolio tracking and analytics
