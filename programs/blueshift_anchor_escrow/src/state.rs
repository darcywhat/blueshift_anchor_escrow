
/*
在我们创建 Escrow 账户时，我们需要存储一些数据以跟踪交换条款。

为此，我们将为其提供一个自定义 discriminator，并将 struct 包装到 #[account] 宏中
*/

/* Escrow 在哪里声明？是的，通常在 state.rs 中定义:

programs/blueshift_anchor_escrow/src/
├── lib.rs           # 程序入口，mod state;
├── state.rs         # ← Escrow 结构体在这里！
│   └── pub struct Escrow { ... }
├── errors.rs        # 错误定义
└── instructions/
    ├── mod.rs
    ├── make.rs      # use crate::state::Escrow;
    ├── take.rs      # use crate::state::Escrow;
    └── refund.rs    # use crate::state::Escrow;

*/


use anchor_lang::prelude::*;

#[derive(InitSpace)]  // ← 自动计算序列化后的字节大小:  u64, 8 字节; Pubkey, 32 字节; u8, 1 字节
// 自动计算：8 + 32 + 32 + 32 + 8 + 1 = 113 字节
// 加上 discriminator (8) + 对齐填充 = InitSpace::INIT_SPACE

#[account(discriminator = 1)]
pub struct Escrow {
    pub seed: u64,  //seed：在种子派生过程中使用的随机数，因此一个创建者可以使用相同的代币对打开多个托管账户存储在链上，以便我们始终可以重新派生 PDA。
    pub maker: Pubkey,  //maker：创建托管账户的钱包；需要用于退款和接收付款。
    pub mint_a: Pubkey,
    pub mint_b: Pubkey, //mint_a 和 mint_b : 交换中“给出”和“获取”两侧的 SPL 铸币地址。
    pub receive: u64, //创建者希望获得的代币 B 的数量。（金库的余额本身显示了存入的代币 A 的数量，因此我们不存储该信息。）
    pub bump: u8,  //缓存的 bump 字节；动态派生它会消耗计算资源，因此我们将其保存一次。
}

