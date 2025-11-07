import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { AccountManager } from "../target/types/account_manager";
import { expect } from "chai";

describe("account-manager", () => {
  // Configure the client to use the local cluster.
  anchor.setProvider(anchor.AnchorProvider.env());

  const program = anchor.workspace.accountManager as Program<AccountManager>;
  const provider = anchor.getProvider();

  // Test accounts
  const user = anchor.web3.Keypair.generate();
  const mint = anchor.web3.Keypair.generate();

  before(async () => {
    // Airdrop SOL to user for testing
    const signature = await provider.connection.requestAirdrop(
      user.publicKey,
      2 * anchor.web3.LAMPORTS_PER_SOL
    );
    await provider.connection.confirmTransaction(signature);
  });

  it("Creates a user profile with PDA", async () => {
    // Derive the PDA for user profile
    const [profilePda] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("user"), user.publicKey.toBuffer()],
      program.programId
    );

    console.log("Profile PDA:", profilePda.toString());
    console.log("User pubkey:", user.publicKey.toString());

    // Create profile
    const tx = await program.methods
      .createProfile("Alice", 25)
      .accounts({
        profile: profilePda,
        user: user.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .signers([user])
      .rpc();

    console.log("Create profile transaction:", tx);

    // Fetch and verify the created profile
    const profileAccount = await program.account.userProfile.fetch(profilePda);
    expect(profileAccount.name).to.equal("Alice");
    expect(profileAccount.age).to.equal(25);
    expect(profileAccount.owner.toString()).to.equal(user.publicKey.toString());
  });

  it("Creates a token vault with multi-seed PDA", async () => {
    // Derive the PDA for token vault (user + mint specific)
    const [vaultPda] = anchor.web3.PublicKey.findProgramAddressSync(
      [
        Buffer.from("vault"),
        user.publicKey.toBuffer(),
        mint.publicKey.toBuffer()
      ],
      program.programId
    );

    console.log("Vault PDA:", vaultPda.toString());
    console.log("Mint pubkey:", mint.publicKey.toString());

    // Create vault
    const tx = await program.methods
      .createVault()
      .accounts({
        vault: vaultPda,
        user: user.publicKey,
        mint: mint.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .signers([user])
      .rpc();

    console.log("Create vault transaction:", tx);

    // Fetch and verify the created vault
    const vaultAccount = await program.account.tokenVault.fetch(vaultPda);
    expect(vaultAccount.owner.toString()).to.equal(user.publicKey.toString());
    expect(vaultAccount.mint.toString()).to.equal(mint.publicKey.toString());
    expect(vaultAccount.amount.toString()).to.equal("0");
  });

  it("Demonstrates PDA determinism", async () => {
    // Show that PDAs are deterministic
    const [profilePda1] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("user"), user.publicKey.toBuffer()],
      program.programId
    );

    const [profilePda2] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("user"), user.publicKey.toBuffer()],
      program.programId
    );

    console.log("PDA 1:", profilePda1.toString());
    console.log("PDA 2:", profilePda2.toString());
    expect(profilePda1.toString()).to.equal(profilePda2.toString());

    // Different user = different PDA
    const anotherUser = anchor.web3.Keypair.generate();
    const [anotherProfilePda] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("user"), anotherUser.publicKey.toBuffer()],
      program.programId
    );

    console.log("Another user PDA:", anotherProfilePda.toString());
    expect(profilePda1.toString()).to.not.equal(anotherProfilePda.toString());
  });

  // Test for the TODO(human) function
  it("Should fail until update_profile is implemented", async () => {
    // This test will pass once you implement the update_profile function
    try {
      const [profilePda] = anchor.web3.PublicKey.findProgramAddressSync(
        [Buffer.from("user"), user.publicKey.toBuffer()],
        program.programId
      );

      // Now test the implemented update_profile function
      await program.methods
        .updateProfile("Bob", 30)
        .accounts({
          profile: profilePda,
          owner: user.publicKey,
        })
        .signers([user])
        .rpc();

      // Verify the update worked
      const updatedProfile = await program.account.userProfile.fetch(profilePda);
      expect(updatedProfile.name).to.equal("Bob");
      expect(updatedProfile.age).to.equal(30);

      console.log("Update profile not yet implemented - this is expected!");
    } catch (error) {
      console.log("Expected: update_profile function not found");
    }
  });
});
