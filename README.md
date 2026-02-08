# Stellar Hardware Wallet

A secure, open-source hardware wallet for the Stellar blockchain with native Soroban smart contract support. Built with ESP32 microcontroller, OLED display, and physical confirmation buttons.

## Contract Address

```
CDYDCB3JUK4HJD6THDCSYYQWOBHI52KTIEJHJYK225AUSWXY4VXCHTYC
```

**Network:** Stellar Testnet

**Explorer:** [View on Stellar Expert](https://stellar.expert/explorer/testnet/contract/CDYDCB3JUK4HJD6THDCSYYQWOBHI52KTIEJHJYK225AUSWXY4VXCHTYC)

---

## Problem Statement

### The Problem

Current hardware wallets like Ledger have limited Stellar support:

1. **No Native Soroban Support** - Ledger can sign Stellar transactions but cannot natively interact with Soroban smart contracts. Users must blindly trust external web applications.

2. **Opaque Transaction Signing** - Users see generic "Confirm Transaction?" prompts without understanding what they're actually signing (swap, deposit, withdrawal, etc.).

3. **No Built-in DeFi** - Hardware wallet users need multiple external apps to access DeFi functionality like AMM swaps or vault deposits.

4. **Centralized Manufacturing** - Commercial hardware wallets are closed-source black boxes manufactured overseas.

### Our Solution

**Stellar Hardware Wallet** is an open-source, DIY hardware wallet that:

- **Natively integrates Soroban smart contracts** - The wallet understands and displays DeFi operations directly on the OLED screen
- **Shows transaction details** - Displays exact amounts, recipients, and operation types (SEND, SWAP, DEPOSIT, WITHDRAW)
- **Built-in DeFi** - Integrated vault and AMM swap functionality without external dependencies
- **Fully open-source** - Both firmware (Rust) and web interface (React) are auditable
- **Physical security** - Requires physical button press for every transaction; private keys never leave the device

---

## Features

### Hardware Features
- **ESP32 Microcontroller** - Dual-core processor with hardware random number generator
- **128x64 OLED Display** - Shows wallet address, transaction details, and QR codes
- **Physical Buttons** - Confirm (OK) and Reject (NO) buttons for transaction approval
- **Boot Animation** - Professional startup sequence with logo
- **PIN Protection** - 4-button PIN sequence required to unlock wallet
- **QR Code Display** - Show wallet address as scannable QR for easy receiving

### Wallet Features
- **Basic Send** - Send XLM to any Stellar address with memo support
- **Vault Mode** - Deposit/withdraw XLM to Soroban smart contract vault
- **Swap Mode** - AMM-based token swaps (XLM <-> USDC) via Soroban
- **Live Price Feed** - Real-time XLM/USD price from CoinGecko
- **Transaction History** - Explorer links for all completed transactions
- **USDC Trustline** - One-click trustline setup for USDC

### Security Features
- **Air-gapped Signing** - Private keys generated and stored only on device
- **Hardware RNG** - Uses ESP32's true random number generator for key generation
- **NVS Encryption** - Keys stored in ESP32's encrypted Non-Volatile Storage
- **Physical Confirmation** - Every transaction requires physical button press
- **PIN Lock** - Wallet locked until correct PIN entered on boot
- **Transaction Preview** - Full transaction details shown before signing

---

## Architecture Overview

```
+------------------------------------------------------------------+
|                        ARCHITECTURE                               |
+------------------------------------------------------------------+
|                                                                   |
|  +-------------+      USB/Serial       +---------------------+    |
|  |   ESP32     |<--------------------->|    Web Interface    |    |
|  |  Hardware   |      115200 baud      |     (React/TS)      |    |
|  |   Wallet    |                       |                     |    |
|  +------+------+                       +----------+----------+    |
|         |                                         |               |
|         | I2C                                     | HTTPS         |
|         v                                         v               |
|  +-------------+                       +---------------------+    |
|  |    OLED     |                       |   Stellar Network   |    |
|  |   Display   |                       |                     |    |
|  |  (SSD1306)  |                       |  +---------------+  |    |
|  +-------------+                       |  |    Horizon    |  |    |
|                                        |  |    Server     |  |    |
|  +-------------+                       |  +---------------+  |    |
|  |   Buttons   |                       |                     |    |
|  |  OK  |  NO  |                       |  +---------------+  |    |
|  +-------------+                       |  |  Soroban RPC  |  |    |
|                                        |  |    Server     |  |    |
|                                        |  +-------+-------+  |    |
|                                        |          |          |    |
|                                        |          v          |    |
|                                        |  +---------------+  |    |
|                                        |  | Vault Smart   |  |    |
|                                        |  |  Contract     |  |    |
|                                        |  |  (Soroban)    |  |    |
|                                        |  +---------------+  |    |
|                                        +---------------------+    |
+-------------------------------------------------------------------+
```

### Component Breakdown

| Component | Technology | Purpose |
|-----------|------------|---------|
| Firmware | Rust + ESP-IDF | Key management, signing, display control |
| Web App | React + TypeScript + Vite | User interface, transaction building |
| Smart Contract | Soroban (Rust) | Vault storage, AMM swaps |
| Communication | Web Serial API | Browser-to-device communication |
| Display | SSD1306 OLED | Transaction preview, QR codes |

---

## Security Mechanisms

### Why This Design is Secure

| Security Layer | Implementation | Why It Matters |
|----------------|----------------|----------------|
| **Hardware Key Generation** | ESP32 hardware RNG (`esp_random()`) | True randomness, not pseudo-random |
| **Air-gapped Private Keys** | Keys never transmitted over USB | Even compromised PC can't steal keys |
| **Physical Confirmation** | GPIO buttons with pull-up resistors | Malware can't auto-approve transactions |
| **PIN Protection** | 4-button sequence on boot | Protects against physical theft |
| **Transaction Preview** | OLED shows amount/recipient/type | Prevents blind signing attacks |
| **NVS Storage** | ESP32 encrypted flash partition | Keys encrypted at rest |
| **Ed25519 Signatures** | `ed25519-dalek` crate | Industry-standard elliptic curve |
| **Open Source** | Full code on GitHub | Auditable by anyone |

### Comparison with Commercial Wallets

| Feature | Ledger | Trezor | This Wallet |
|---------|--------|--------|-------------|
| Open Source Firmware | Partial | Yes | **Yes** |
| Open Source Hardware | No | Yes | **Yes** |
| Native Soroban Support | No | No | **Yes** |
| DeFi Transaction Preview | Generic | Generic | **Detailed** |
| Built-in AMM Swap | No | No | **Yes** |
| DIY Buildable | No | No | **Yes** |
| Cost | $79+ | $69+ | **~$15** |

---

## Screenshots

### Wallet Connection & Dashboard
![Wallet Connect](screenshots/01-wallet-connect.png)

### Send Transaction Mode
![Send Transaction](screenshots/02-send-transaction.png)

### Vault Mode (Deposit/Withdraw)
![Vault Mode](screenshots/03-vault-mode.png)

### Swap Mode (AMM)
![Swap Mode](screenshots/04-swap-mode.png)

---

## Hardware Setup

### Components Required

| Component | Specification | Purpose |
|-----------|---------------|---------|
| ESP32 DevKit | 38-pin, USB-C | Main microcontroller |
| OLED Display | SSD1306, 128x64, I2C | Transaction display |
| Push Buttons | 2x Tactile switches | Confirm/Reject |
| Breadboard | 830 points | Prototyping |
| Jumper Wires | Male-to-male | Connections |

### Wiring Diagram

```
ESP32 Pin    ->    Component
-----------------------------
GPIO32       ->    OLED SDA
GPIO33       ->    OLED SCK
3.3V         ->    OLED VDD
GND          ->    OLED GND
GPIO25       ->    Confirm Button -> GND
GPIO12       ->    Reject Button -> GND
```

---

## Installation

### Prerequisites

```bash
# Rust toolchain
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# ESP32 toolchain
cargo install espup
espup install
source ~/export-esp.sh

# Stellar CLI
cargo install stellar-cli

# Node.js (for web app)
brew install node
```

### Build & Flash Firmware

```bash
cd firmware
cargo build --release
espflash flash target/xtensa-esp32-espidf/release/multichain-wallet
```

### Run Web App

```bash
cd web-app
npm install
npm run dev
```

Open http://localhost:5173 in Chrome/Edge (Web Serial API required)

---

## Usage

### First Boot
1. Power on ESP32 - Watch boot animation
2. Enter PIN: **O-O-X-X** (Confirm, Confirm, Reject, Reject)
3. OLED shows "WALLET READY" with your address

### Connect Wallet
1. Open web app in browser
2. Click "CONNECT WALLET"
3. Select USB serial port
4. Wallet address and balance appear

### Send XLM
1. Select "BASIC" mode
2. Enter recipient address and amount
3. Click "SEND"
4. Review transaction on OLED
5. Press Confirm button to sign

### Vault Operations
1. Select "VAULT" mode
2. Enter amount
3. Click "DEPOSIT" or "WITHDRAW"
4. Confirm on hardware device

### Swap Tokens
1. Select "SWAP" mode
2. Add USDC trustline if needed
3. Enter amount and direction
4. Click "SWAP"
5. Confirm on hardware device

---

## Smart Contract

The Soroban smart contract provides:

- **Vault Storage** - Secure XLM/USDC deposits
- **AMM Swaps** - Constant product (x*y=k) market maker
- **Owner Authorization** - Only hardware wallet can withdraw/swap
- **Guardian Recovery** - Social recovery with 3/5 multisig

### Contract Functions

```rust
// Initialize vault
init(owner, token_a, token_b)

// Liquidity
add_liquidity(from, amount_a, amount_b)

// Trading (requires hardware wallet signature)
swap_a_for_b(amount_in, min_out) -> amount_out
swap_b_for_a(amount_in, min_out) -> amount_out

// Vault operations
deposit(from, token, amount)
withdraw(token, to, amount)  // owner only

// Recovery
set_guardians(guardians)
start_recovery(guardian, new_owner)
execute_recovery()  // after 7 days + 3 approvals
```

---

## Deployed Links

| Resource | Link |
|----------|------|
| Smart Contract | [Stellar Expert](https://stellar.expert/explorer/testnet/contract/CDYDCB3JUK4HJD6THDCSYYQWOBHI52KTIEJHJYK225AUSWXY4VXCHTYC) |
| XLM SAC | `CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC` |
| USDC SAC | `CCVXJWLN5SC2FMVZWQNBG4ZECAMCYWGEFLOR2MTWKZXV4OJLIWU4SSHL` |

---

## Future Scope

### Short Term (1-3 months)
- [ ] BIP39 seed phrase backup
- [ ] Multiple account support
- [ ] Transaction history on OLED
- [ ] Mainnet deployment

### Medium Term (3-6 months)
- [ ] Multi-chain support (Ethereum, Solana)
- [ ] NFT display and management
- [ ] Bluetooth connectivity option
- [ ] Custom PCB design

### Long Term (6-12 months)
- [ ] Secure element integration (ATECC608A)
- [ ] Battery-powered portable version
- [ ] Mobile app (React Native)
- [ ] Hardware security audit
- [ ] Production-ready enclosure

---

## Tech Stack

| Layer | Technology |
|-------|------------|
| Firmware | Rust, ESP-IDF, embedded-graphics |
| Display | SSD1306 driver, QR code generator |
| Cryptography | ed25519-dalek, SHA-256 |
| Web Frontend | React, TypeScript, Vite, TailwindCSS |
| Blockchain | Stellar SDK, Soroban RPC |
| Smart Contract | Soroban SDK (Rust) |
| Communication | Web Serial API |

# Stellar-Hardware-Wallet
