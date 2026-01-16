use anchor_lang::prelude::*;

declare_id!("8eEz2eesf3PeGZe54TebKq4xqeMMVX9kfffmtcHCYVka");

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
