use anchor_lang::prelude::*;

declare_id!("8jsZ1R9PJahre1fZECTnqeM36v8Mxhe2awGg1DfKRSq9");

#[program]
pub mod test_helloworld {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
