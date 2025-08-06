// Wrapper program for Pump.fun with dynamic whitelist and admin controls
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint,
    entrypoint::ProgramResult,
    msg,
    program::{invoke, invoke_signed},
    program_error::ProgramError,
    pubkey::Pubkey,
    instruction::{AccountMeta, Instruction},
    system_instruction,
    sysvar::{rent::Rent, Sysvar},
};
use std::str::FromStr;

entrypoint!(process_instruction);

// Pump.fun program ID
const PUMP_FUN_PROGRAM_ID: &str = "YourPumpFunProgramIDHere";
// Admin authority pubkey (replace with your own)
const ADMIN_PUBKEY: &str = "";
// PDA seed prefix for whitelist markers
const WL_SEED: &[u8] = b"whitelist";

// Wrapper instruction tags
const BUY_DISCRIMINATOR: u8 = 0;
const SELL_DISCRIMINATOR: u8 = 1;
const ADD_USER_DISCRIMINATOR: u8 = 2;
const REMOVE_USER_DISCRIMINATOR: u8 = 3;
// Pump.fun CPI discriminators
const PUMP_FUN_BUY_DISCRIMINATOR: [u8; 8] = [102, 6, 61, 18, 1, 218, 235, 234];
const PUMP_FUN_SELL_DISCRIMINATOR: [u8; 8] = [51, 230, 133, 164, 1, 127, 131, 173];

pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    let pump_fun_program_id = Pubkey::from_str(PUMP_FUN_PROGRAM_ID).unwrap();
    let admin_pubkey = Pubkey::from_str(ADMIN_PUBKEY).unwrap();

    if instruction_data.is_empty() {
        msg!("No instruction data");
        return Err(ProgramError::InvalidInstructionData);
    }
    let tag = instruction_data[0];

    match tag {
        BUY_DISCRIMINATOR | SELL_DISCRIMINATOR => {
            // Expect 17 bytes: [tag, amount: u64, slippage: u64]
            if instruction_data.len() != 17 {
                msg!("Invalid buy/sell data length");
                return Err(ProgramError::InvalidInstructionData);
            }
            let amount = u64::from_le_bytes(instruction_data[1..9].try_into().unwrap());
            let slippage = u64::from_le_bytes(instruction_data[9..17].try_into().unwrap());

            // 14 accounts: WL PDA + global state PDA + 12 CPI accounts
            if accounts.len() != 13 {
                msg!("Expected 13 accounts (incl. global state), got {}", accounts.len());
                return Err(ProgramError::NotEnoughAccountKeys);
            }
            let mut iter = accounts.iter();
            let wl_pda_info = next_account_info(&mut iter)?;
            // global state account for Pump.fun
            let global_info = next_account_info(&mut iter)?; 
            let fee_recipient_info = next_account_info(&mut iter)?;
            let mint_info = next_account_info(&mut iter)?;
            let bonding_curve_info = next_account_info(&mut iter)?;
            let associated_bc_info = next_account_info(&mut iter)?;
            let associated_user_info = next_account_info(&mut iter)?;
            let payer_info = next_account_info(&mut iter)?;
            let system_program_info = next_account_info(&mut iter)?; 
            let token_program_info = next_account_info(&mut iter)?;
            let creator_vault_info = next_account_info(&mut iter)?;
            let event_authority_info = next_account_info(&mut iter)?;
            let pump_fun_program_info = next_account_info(&mut iter)?;

            // Whitelist PDA check
            let (expected_pda, _bump) = Pubkey::find_program_address(
                &[WL_SEED, payer_info.key.as_ref()],
                program_id,
            );
            if wl_pda_info.key != &expected_pda || wl_pda_info.owner != program_id {
                msg!("User not whitelisted (PDA check failed)");
                return Err(ProgramError::MissingRequiredSignature);
            }
            let wl_data = wl_pda_info.data.borrow();
            if wl_data.first().copied().unwrap_or(0) != 1 {
                msg!("User not whitelisted (flag cleared)");
                return Err(ProgramError::MissingRequiredSignature);
            }
            if !payer_info.is_signer {
                msg!("User must sign");
                return Err(ProgramError::MissingRequiredSignature);
            }
            if pump_fun_program_info.key != &pump_fun_program_id {
                msg!("Incorrect Pump.fun program ID");
                return Err(ProgramError::IncorrectProgramId);
            } 

            let (mut cpi_data, label)  = if tag == BUY_DISCRIMINATOR {
                let mut data = PUMP_FUN_BUY_DISCRIMINATOR.to_vec();
                data.extend_from_slice(&amount.to_le_bytes());       // amount of tokens to buy
                data.extend_from_slice(&slippage.to_le_bytes());     // max SOL cost (lamports)
                (data, "buy")
            } else {
                let mut data = PUMP_FUN_SELL_DISCRIMINATOR.to_vec();
                data.extend_from_slice(&amount.to_le_bytes());       // amount of tokens to sell
                data.extend_from_slice(&slippage.to_le_bytes());     // min SOL output (lamports)
                (data, "sell")
            };  

            let cpi_accounts = if tag == BUY_DISCRIMINATOR {
                vec![
                    AccountMeta::new_readonly(*global_info.key, false),
                    AccountMeta::new(*fee_recipient_info.key, false),
                    AccountMeta::new_readonly(*mint_info.key, false),
                    AccountMeta::new(*bonding_curve_info.key, false),
                    AccountMeta::new(*associated_bc_info.key, false),
                    AccountMeta::new(*associated_user_info.key, false),
                    AccountMeta::new(*payer_info.key, true),
                    AccountMeta::new_readonly(*system_program_info.key, false),
                    AccountMeta::new_readonly(*token_program_info.key, false),
                    AccountMeta::new(*creator_vault_info.key, false),
                    AccountMeta::new_readonly(*event_authority_info.key, false),
                    AccountMeta::new_readonly(*pump_fun_program_info.key, false),
                ]
            } else {
                vec![
                    AccountMeta::new_readonly(*global_info.key, false),
                    AccountMeta::new(*fee_recipient_info.key, false),
                    AccountMeta::new_readonly(*mint_info.key, false),
                    AccountMeta::new(*bonding_curve_info.key, false),
                    AccountMeta::new(*associated_bc_info.key, false),
                    AccountMeta::new(*associated_user_info.key, false),
                    AccountMeta::new(*payer_info.key, true),
                    AccountMeta::new_readonly(*system_program_info.key, false),
                    AccountMeta::new(*creator_vault_info.key, false),
                    AccountMeta::new_readonly(*token_program_info.key, false),
                    AccountMeta::new_readonly(*event_authority_info.key, false),
                    AccountMeta::new_readonly(*pump_fun_program_info.key, false),
                ]
            };
            let ix = Instruction {
                program_id: pump_fun_program_id,
                accounts: cpi_accounts,
                data: cpi_data,
            };
            msg!("Calling Pump.fun CPI: {}", label);
            let cpi_account_infos = vec![
                global_info.clone(), fee_recipient_info.clone(), mint_info.clone(),
                bonding_curve_info.clone(), associated_bc_info.clone(), associated_user_info.clone(),
                payer_info.clone(), system_program_info.clone(), token_program_info.clone(), creator_vault_info.clone(),
                 event_authority_info.clone(), pump_fun_program_info.clone(),
            ];
            invoke(&ix, &cpi_account_infos)?;
            Ok(())
        }

        ADD_USER_DISCRIMINATOR => {
            // AddUser: [2 || Pubkey(32)]
            if instruction_data.len() != 33 {
                msg!("Invalid AddUser data length");
                return Err(ProgramError::InvalidInstructionData);
            }
            if accounts.len() != 3 {
                msg!("Expected 3 accounts for AddUser");
                return Err(ProgramError::NotEnoughAccountKeys);
            }
            let mut iter = accounts.iter();
            let admin_info = next_account_info(&mut iter)?;
            let wl_pda_info = next_account_info(&mut iter)?;
            let sys_prog_info = next_account_info(&mut iter)?;
            if !admin_info.is_signer {
                msg!("Admin must sign");
                return Err(ProgramError::MissingRequiredSignature);
            }
            if admin_info.key != &admin_pubkey {
                msg!("Unauthorized admin");
                return Err(ProgramError::MissingRequiredSignature);
            }
            let new_user = Pubkey::new(&instruction_data[1..33]);
            let (expected_pda, bump) = Pubkey::find_program_address(&[WL_SEED, new_user.as_ref()], program_id);
            if wl_pda_info.key != &expected_pda {
                msg!("PDA mismatch");
                return Err(ProgramError::InvalidArgument);
            }
            if wl_pda_info.owner != program_id {
                let rent = Rent::get()?;
                let lamports = rent.minimum_balance(1);
                let ix = system_instruction::create_account(
                    admin_info.key,
                    wl_pda_info.key,
                    lamports,
                    1,
                    program_id,
                );
                // create the PDA with seeds
                invoke_signed(
                    &ix,
                    &[admin_info.clone(), wl_pda_info.clone(), sys_prog_info.clone()],
                    &[&[WL_SEED, new_user.as_ref(), &[bump]]],
                )?;
            }
            wl_pda_info.data.borrow_mut()[0] = 1;
            Ok(())
        }

        REMOVE_USER_DISCRIMINATOR => {
            // RemoveUser: [3 || Pubkey(32)]
            if instruction_data.len() != 33 {
                msg!("Invalid RemoveUser data length");
                return Err(ProgramError::InvalidInstructionData);
            }
            if accounts.len() != 2 {
                msg!("Expected 2 accounts for RemoveUser");
                return Err(ProgramError::NotEnoughAccountKeys);
            }
            let mut iter = accounts.iter();
            let admin_info = next_account_info(&mut iter)?;
            let wl_pda_info = next_account_info(&mut iter)?;
            if !admin_info.is_signer {
                msg!("Admin must sign");
                return Err(ProgramError::MissingRequiredSignature);
            }
            if admin_info.key != &admin_pubkey {
                msg!("Unauthorized admin");
                return Err(ProgramError::MissingRequiredSignature);
            }
            let user_key = Pubkey::new(&instruction_data[1..33]);
            let (expected_pda, _bump) = Pubkey::find_program_address(&[WL_SEED, user_key.as_ref()], program_id);
            if wl_pda_info.key != &expected_pda || wl_pda_info.owner != program_id {
                msg!("User not whitelisted");
                return Err(ProgramError::InvalidArgument);
            }
            wl_pda_info.data.borrow_mut()[0] = 0;
            Ok(())
        }

        _ => {
            msg!("Unknown instruction tag");
            Err(ProgramError::InvalidInstructionData)
        }
    }
}