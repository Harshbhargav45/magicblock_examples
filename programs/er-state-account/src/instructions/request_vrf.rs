use anchor_lang::prelude::*;
use ephemeral_vrf_sdk::anchor::vrf;
use ephemeral_vrf_sdk::instructions::{create_request_randomness_ix, RequestRandomnessParams};
use ephemeral_vrf_sdk::types::SerializableAccountMeta;

use crate::state::UserAccount;

#[vrf]
#[derive(Accounts)]
pub struct RequestVrfOutside<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(
        mut,
        seeds = [b"user", payer.key().as_ref()],
        bump = user_account.bump,
    )]
    pub user_account: Account<'info, UserAccount>,
    /// CHECK:
    #[account(mut, address = ephemeral_vrf_sdk::consts::DEFAULT_QUEUE)]
    pub oracle_queue: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct CallbackOutside<'info> {
    #[account(address = ephemeral_vrf_sdk::consts::VRF_PROGRAM_IDENTITY)]
    pub vrf_program_identity: Signer<'info>,
    #[account(mut)]
    pub user_account: Account<'info, UserAccount>,
}

impl<'info> RequestVrfOutside<'info> {
    pub fn request_vrf_outside(&mut self, client_seed: u8) -> Result<()> {
        msg!("Requesting randomness outside ER...");
        let ix = create_request_randomness_ix(RequestRandomnessParams {
            payer: self.payer.key(),
            oracle_queue: self.oracle_queue.key(),
            callback_program_id: crate::ID,
            callback_discriminator: crate::instruction::CallbackOutside::DISCRIMINATOR.to_vec(),
            caller_seed: [client_seed; 32],
            accounts_metas: Some(vec![SerializableAccountMeta {
                pubkey: self.user_account.key(),
                is_signer: false,
                is_writable: true,
            }]),
            ..Default::default()
        });
        self.invoke_signed_vrf(&self.payer.to_account_info(), &ix)?;
        Ok(())
    }
}

impl<'info> CallbackOutside<'info> {
    pub fn callback_outside(&mut self, randomness: [u8; 32]) -> Result<()> {
        let mut bytes = [0u8; 8];
        bytes.copy_from_slice(&randomness[0..8]);
        let random_val = u64::from_le_bytes(bytes);
        msg!("Callback outside ER received randomness. Generated value: {}", random_val);
        self.user_account.data = random_val;
        Ok(())
    }
}

#[vrf]
#[derive(Accounts)]
pub struct RequestVrfInside<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(
        mut,
        seeds = [b"user", payer.key().as_ref()],
        bump = user_account.bump,
    )]
    pub user_account: Account<'info, UserAccount>,
    /// CHECK:
    #[account(mut, address = ephemeral_vrf_sdk::consts::DEFAULT_QUEUE)]
    pub oracle_queue: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct CallbackInside<'info> {
    #[account(address = ephemeral_vrf_sdk::consts::VRF_PROGRAM_IDENTITY)]
    pub vrf_program_identity: Signer<'info>,
    #[account(mut)]
    pub user_account: Account<'info, UserAccount>,
}

impl<'info> RequestVrfInside<'info> {
    pub fn request_vrf_inside(&mut self, client_seed: u8) -> Result<()> {
        msg!("Requesting randomness inside ER...");
        let ix = create_request_randomness_ix(RequestRandomnessParams {
            payer: self.payer.key(),
            oracle_queue: self.oracle_queue.key(),
            callback_program_id: crate::ID,
            callback_discriminator: crate::instruction::CallbackInside::DISCRIMINATOR.to_vec(),
            caller_seed: [client_seed; 32],
            accounts_metas: Some(vec![SerializableAccountMeta {
                pubkey: self.user_account.key(),
                is_signer: false,
                is_writable: true,
            }]),
            ..Default::default()
        });
        self.invoke_signed_vrf(&self.payer.to_account_info(), &ix)?;
        Ok(())
    }
}

impl<'info> CallbackInside<'info> {
    pub fn callback_inside(&mut self, randomness: [u8; 32]) -> Result<()> {
        let mut bytes = [0u8; 8];
        bytes.copy_from_slice(&randomness[0..8]);
        let random_val = u64::from_le_bytes(bytes);
        msg!("Callback inside ER received randomness. Generated value: {}", random_val);
        self.user_account.data = random_val;
        Ok(())
    }
}
