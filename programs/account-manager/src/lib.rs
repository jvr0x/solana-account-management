use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};

declare_id!("HfjmTATQxNHmoaYa1Y4VNyXV47V77ms7oSE8fQTZvcLH");

#[program]
pub mod account_manager {
    use super::*;

    /// Creates a new user profile using PDA
    pub fn create_profile(
        ctx: Context<CreateProfile>,
        name: String,
        age: u8,
    ) -> Result<()> {
        require!(name.len() <= 50, ErrorCode::NameTooLong);
        require!(age > 0 && age < 150, ErrorCode::InvalidAge);

        let profile = &mut ctx.accounts.profile;
        profile.owner = ctx.accounts.user.key();
        profile.name = name;
        profile.age = age;
        profile.created_at = Clock::get()?.unix_timestamp;

        msg!("Profile created for user: {}", profile.owner);
        Ok(())
    }

    /// Updates an existing user profile
    pub fn update_profile(ctx: Context<UpdateProfile>, name: String, age: u8) -> Result<()> {
        require!(name.len() <= 50, ErrorCode::NameTooLong);
        require!(age > 0 && age < 150, ErrorCode::InvalidAge);
        
        let profile = &mut ctx.accounts.profile;
        profile.name = name;
        profile.age = age;
        
        msg!("Profile updated for user: {}", profile.owner);
        Ok(())
    }
    
    /// Creates a token vault PDA for a specific user and mint
    pub fn create_vault(ctx: Context<CreateVault>) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        vault.owner = ctx.accounts.user.key();
        vault.mint = ctx.accounts.mint.key();
        vault.amount = 0;
        vault.created_at = Clock::get()?.unix_timestamp;

        msg!("Vault created for user: {} and mint: {}", vault.owner, vault.mint);
        Ok(())
    }
    
    /// Transfers tokens from one account to another
    pub fn transfer_tokens(ctx: Context<TransferTokens>, amount: u64) -> Result<()> {       
        let cpi_accounts = Transfer {
            from: ctx.accounts.from_token_account.to_account_info(),
            to: ctx.accounts.to_token_account.to_account_info(),
            authority: ctx.accounts.authority.to_account_info(),
        };
        let cpi_program = ctx.accounts.token_program.to_account_info();
        let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);
        
        token::transfer(cpi_ctx, amount)?;
        
        msg!("Transferred {} tokens", amount);
        Ok(())
    }

}

#[derive(Accounts)]
pub struct CreateProfile<'info> {
    #[account(
        init,
        payer = user,
        space = 8 + UserProfile::INIT_SPACE,
        seeds = [b"user", user.key().as_ref()],
        bump
    )]
    pub profile: Account<'info, UserProfile>,

    #[account(mut)]
    pub user: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdateProfile<'info> {
    #[account(
        mut,
        seeds = [b"user", owner.key().as_ref()],
        bump,
        has_one = owner @ ErrorCode::UnauthorizedUpdate
    )]
    pub profile: Account<'info, UserProfile>,

    /// The user who owns and is updating the profile
    pub owner: Signer<'info>,
}

#[derive(Accounts)]
pub struct CreateVault<'info> {
    #[account(
        init,
        payer = user,
        space = 8 + TokenVault::INIT_SPACE,
        seeds = [b"vault", user.key().as_ref(), mint.key().as_ref()],
        bump
    )]
    pub vault: Account<'info, TokenVault>,

    #[account(mut)]
    pub user: Signer<'info>,
    /// CHECK: This is safe because we only use it as a seed
    pub mint: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct TransferTokens<'info> {
    #[account(
        mut,
        constraint = from_token_account.owner == authority.key() @ ErrorCode::UnauthorizedAccess
    )]
    pub from_token_account: Account<'info, TokenAccount>,

    #[account(mut)]
    pub to_token_account: Account<'info, TokenAccount>,

    pub authority: Signer<'info>,
    pub token_program: Program<'info, Token>,
}

#[account]
#[derive(InitSpace)]
pub struct UserProfile {
    pub owner: Pubkey,
     #[max_len(50)]
    pub name: String,    
    pub age: u8,
    pub created_at: i64,
}

#[account]
#[derive(InitSpace)]
pub struct TokenVault {
    pub owner: Pubkey,
    pub mint: Pubkey,
    pub amount: u64,
    pub created_at: i64,
}

#[error_code]
pub enum ErrorCode {
    #[msg("Name too long, maximum 50 characters")]
    NameTooLong,
    #[msg("Invalid age, must be between 1 and 149")]
    InvalidAge,
    #[msg("Unauthorized: only the profile owner can update")]
    UnauthorizedUpdate,
    #[msg("Unauthorized: only the vault owner can access")]
    UnauthorizedVaultAccess,
    #[msg("Unauthorized: you don't own this token account")]
    UnauthorizedAccess,
}
