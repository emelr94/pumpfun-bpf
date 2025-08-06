# Solana BPF Wrapper for Pump.fun

Solana-based BPF (Berkeley Packet Filter) program that acts as a wrapper for the Pump.fun protocol. It provides dynamic whitelist management and admin controls, enabling secure and flexible interactions with the Pump.fun ecosystem.

## Features

- **Dynamic Whitelist Management**: Add or remove users from the whitelist dynamically using admin-controlled instructions.
- **Admin Controls**: Secure admin authority for managing the whitelist and ensuring only authorized users can interact with the program.
- **CPI Integration**: Leverages Cross-Program Invocation (CPI) to interact with the Pump.fun protocol for buying and selling tokens.
- **Error Handling**: Comprehensive error messages for invalid instructions, unauthorized access, and other edge cases.

## Instructions

The program supports the following instructions:

1. **Buy Tokens**
   - Tag: `0`
   - Data: `[tag, amount: u64, slippage: u64]`
   - Accounts: 13 accounts including whitelist PDA, global state PDA, and CPI accounts.

2. **Sell Tokens**
   - Tag: `1`
   - Data: `[tag, amount: u64, slippage: u64]`
   - Accounts: 13 accounts including whitelist PDA, global state PDA, and CPI accounts.

3. **Add User to Whitelist**
   - Tag: `2`
   - Data: `[2 || Pubkey(32)]`
   - Accounts: 3 accounts including admin, whitelist PDA, and system program.

4. **Remove User from Whitelist**
   - Tag: `3`
   - Data: `[3 || Pubkey(32)]`
   - Accounts: 2 accounts including admin and whitelist PDA.

## Key Constants

- **Pump.fun Program ID**: `6EF8rrecthR5Dkzon8Nwu78hRvfCKubJ14M5uBEwF6P`
- **Admin Authority Pubkey**: ``
- **Whitelist PDA Seed Prefix**: `"whitelist"`

## How It Works

1. **Whitelist Check**: Ensures that only whitelisted users can perform buy or sell operations.
2. **Admin Authority**: Only the admin can add or remove users from the whitelist.
3. **CPI Calls**: Executes buy or sell operations by invoking the Pump.fun program with the appropriate accounts and data.

## Error Handling

- **Invalid Instruction Data**: Returned when the instruction data is malformed or incomplete.
- **Unauthorized Access**: Ensures only the admin can manage the whitelist.
- **Whitelist Validation**: Verifies that users are whitelisted before allowing operations.

## Getting Started

1. Clone the repository:
   ```bash
   git clone <repository-url>
   ```
2. Build the program:
   ```bash
   cargo build-bpf
   ```
3. Deploy the program to Solana:
   ```bash
   solana program deploy <path-to-program>
   ```

## License

This project is licensed under the MIT License. See the LICENSE file for details.
