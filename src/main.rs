mod state;
use state::{AccountDb, Token, Transaction, TransactionProcessor};

mod instructions;
use instructions::{Stake, Swap, Transfer};

fn main() {
    let accounts_db = AccountDb::new();

    // Setup mock accounts
    let user_a = accounts_db.create_account();
    let user_b = accounts_db.create_account();

    let _ = accounts_db.add_balance(user_a, Token::SOL, 100);
    let _ = accounts_db.add_balance(user_b, Token::USDT, 100);

    // Create a batch of transactions
    let tx_list: Vec<Box<dyn Transaction>> = vec![
        Box::new(Transfer {
            from_account: user_a,
            to_account: user_b,
            token: Token::SOL,
            amount: 10,
            fee: 2
        }),
        Box::new(Swap {
            account: user_b,
            from_token: Token::SOL,
            to_token: Token::USDC,
            amount_in: 5,
            rate: 100,
            fee: 3,
        }),
        Box::new(Stake {
            account: user_a,
            token: Token::SOL,
            amount: 50,
            fee: 5,
        }),
    ];
    let mut processor = TransactionProcessor { queue: tx_list };

    processor.process_batch(&accounts_db);
    processor.distribute_rewards(&accounts_db);
}