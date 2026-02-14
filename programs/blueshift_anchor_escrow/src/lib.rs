/* 程序结构
//由于程序相当复杂，我们将其拆分为小型、专注的模块，而不是将所有内容都塞入 lib.rs 中:

src
├── instructions
│       ├── make.rs
│       ├── mod.rs
│       ├── refund.rs
│       └── take.rs
├── errors.rs
├── lib.rs
└── state.rs
*/

/* 基本程序模板
//下面是一个基本的 Anchor 程序模板。它包含程序 ID 声明、程序模块和一个初始化处理程序。

use anchor_lang::prelude::*;

declare_id!("AXaPQ9bxeknufa6wHeuQhDfYdMjbKtrJXYcdtryRdS6u");

#[program]
pub mod blueshift_anchor_escrow {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}

*/

#![allow(unexpected_cfgs)]
use anchor_lang::prelude::*;


pub mod state;
pub mod errors;
pub mod instructions;

use instructions::*; // 引入 Refund, Take, Make 等

declare_id!("22222222222222222222222222222222222222222222"); 


// Entrypoint
// 我们已经在不同的指令中创建了所有函数，可以将我们创建的所有函数填充到 lib.rs 中

#[program]
pub mod blueshift_anchor_escrow {
    use super::*;

    #[instruction(discriminator = 0)]
    pub fn make(ctx: Context<Make>, seed: u64, receive: u64, amount: u64) -> Result<()> {
        instructions::make::handler(ctx, seed, receive, amount)
    }

    #[instruction(discriminator = 1)]
    pub fn take(ctx: Context<Take>) -> Result<()> {
        instructions::take::handler(ctx)
    }

     #[instruction(discriminator = 2)]
    pub fn refund(ctx: Context<Refund>) -> Result<()> {
        instructions::refund::handler(ctx)
    }
}







