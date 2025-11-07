# Account Manager - Solana Program

A demonstration Solana program built with the Anchor framework that showcases account management patterns using Program Derived Addresses (PDAs). This program provides a foundation for user profile management and token vault creation in a secure and deterministic manner.

## Overview

The Account Manager program demonstrates key Solana development concepts:

- **Program Derived Addresses (PDAs)**: Deterministic account addresses derived from seeds
- **User Profile Management**: Create and update user profiles with validation
- **Token Vault Creation**: Multi-seed PDA vaults for specific user-mint combinations
- **Token Transfers**: Secure token transfer functionality with proper authorization
- **Access Control**: Owner-based permissions and validation

## Features

### Core Functionality

1. **User Profiles**
   - Create user profiles with name and age
   - Update existing profiles (owner-only)
   - PDA-based storage for deterministic addresses
   - Input validation for name length (≤50 chars) and age (1-149)

2. **Token Vaults**
   - Create token vaults for specific user-mint combinations
   - Multi-seed PDA derivation (user + mint)
   - Track token amounts and creation timestamps

3. **Token Operations**
   - Transfer tokens between accounts
   - Authority validation for secure transfers
   - Integration with SPL Token program

### Security Features

- **PDA-based Account Management**: Eliminates key management overhead
- **Owner Validation**: Ensures only authorized users can modify their data
- **Input Validation**: Prevents invalid data from being stored
- **Checked Constraints**: Uses Anchor's constraint system for security

## Program Structure

```
programs/account-manager/src/
├── lib.rs              # Main program logic and instruction handlers
└── ...
```

### Key Components

#### Instructions
- `create_profile`: Creates a new user profile using PDA
- `update_profile`: Updates an existing user profile (owner-only)
- `create_vault`: Creates a token vault for user-mint combination
- `transfer_tokens`: Transfers tokens with proper authorization

#### Account Structures
- `UserProfile`: Stores user information (name, age, timestamps)
- `TokenVault`: Tracks token vault data (owner, mint, amount)

#### PDA Seeds
- User Profile: `["user", user_pubkey]`
- Token Vault: `["vault", user_pubkey, mint_pubkey]`

## Prerequisites

- [Rust](https://rustup.rs/) (1.70.0+)
- [Solana CLI](https://docs.solana.com/cli/install-solana-cli-tools) (1.16.0+)
- [Anchor Framework](https://www.anchor-lang.com/docs/installation) (0.29.0+)
- [Node.js](https://nodejs.org/) (16.0+) for testing
- [Yarn](https://yarnpkg.com/) package manager

## Installation & Setup

1. **Clone the repository**
   ```bash
   git clone <repository-url>
   cd account-manager
   ```

2. **Install dependencies**
   ```bash
   yarn install
   ```

3. **Build the program**
   ```bash
   anchor build
   ```

4. **Configure Solana for local development**
   ```bash
   solana config set --url localhost
   solana-keygen new --outfile ~/.config/solana/id.json
   ```

5. **Start local validator (in separate terminal)**
   ```bash
   solana-test-validator
   ```

6. **Deploy the program**
   ```bash
   anchor deploy
   ```

## Usage

### Running Tests

The program includes comprehensive tests demonstrating all functionality:

```bash
anchor test
```

Test coverage includes:
- User profile creation with PDA validation
- Token vault creation with multi-seed PDAs
- PDA determinism demonstration
- Profile update functionality
- Error handling and edge cases

### Integration Examples

#### Creating a User Profile

```typescript
const [profilePda] = PublicKey.findProgramAddressSync(
  [Buffer.from("user"), user.publicKey.toBuffer()],
  programId
);

await program.methods
  .createProfile("Alice", 25)
  .accounts({
    profile: profilePda,
    user: user.publicKey,
    systemProgram: SystemProgram.programId,
  })
  .signers([user])
  .rpc();
```

#### Creating a Token Vault

```typescript
const [vaultPda] = PublicKey.findProgramAddressSync(
  [
    Buffer.from("vault"),
    user.publicKey.toBuffer(),
    mint.publicKey.toBuffer()
  ],
  programId
);

await program.methods
  .createVault()
  .accounts({
    vault: vaultPda,
    user: user.publicKey,
    mint: mint.publicKey,
    systemProgram: SystemProgram.programId,
  })
  .signers([user])
  .rpc();
```

## Development

### Code Style & Standards

- **Rust formatting**: `cargo fmt`
- **TOML formatting**: `taplo fmt`
- **Linting**: `cargo clippy -- -D warnings`
- **Security**: Overflow checks enabled in release mode

### Testing Strategy

Tests are organized in `/tests` directory with coverage for:
- ✅ Expected use cases
- ✅ Edge cases (PDA determinism, different users)
- ✅ Error conditions (unauthorized access, invalid inputs)

## Architecture Decisions

### Why PDAs?

Program Derived Addresses provide several advantages:
- **Deterministic**: Same inputs always generate the same address
- **No Key Management**: No need to store or manage keypairs
- **Program Authority**: Only the program can sign for PDA accounts
- **Gas Efficiency**: Reduces transaction complexity

### Security Considerations

- **Input Validation**: All user inputs are validated before storage
- **Owner Checks**: Profile updates restricted to owners only
- **Constraint Usage**: Leverages Anchor's constraint system for safety
- **Overflow Protection**: Enabled in release builds

## Error Codes

| Code | Error | Description |
|------|-------|-------------|
| 6000 | NameTooLong | Name exceeds 50 character limit |
| 6001 | InvalidAge | Age must be between 1-149 |
| 6002 | UnauthorizedUpdate | Only profile owner can update |
| 6003 | UnauthorizedVaultAccess | Only vault owner can access |
| 6004 | UnauthorizedAccess | Token account ownership validation |

## Program ID

- **Localnet**: `HfjmTATQxNHmoaYa1Y4VNyXV47V77ms7oSE8fQTZvcLH`

## Contributing

1. Follow the existing code style and patterns
2. Add tests for new functionality
3. Ensure all tests pass: `anchor test`
4. Run formatting: `cargo fmt && taplo fmt`
5. Check for warnings: `cargo clippy -- -D warnings`

## License

This project is for educational and demonstration purposes.

## Learn More

- [Anchor Framework Documentation](https://www.anchor-lang.com/)
- [Solana Program Library](https://spl.solana.com/)
- [Solana Cookbook](https://solanacookbook.com/)
- [Program Derived Addresses](https://docs.solana.com/developing/programming-model/calling-between-programs#program-derived-addresses)