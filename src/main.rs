use uuid::Uuid;
mod state;
use state::{Account, Transaction, Token, AccountDb};

mod instructions;
use instructions::{Stake, Swap, Transfer};


fn main() {
    println!("Hello, world!");
    // let processor = TransactionProcessor::new();
    let accounts_db = AccountDb::new();
    
    // Setup mock accounts
    let user_a = Uuid::new_v4();
    let user_b = Uuid::new_v4();
    
    // let mut acc_a = Account { id: user_a, balances: DashMap::new() };
    // acc_a.balances.insert(Token::SOL, 100);
    
    // let acc_b = Account { id: user_b, balances: DashMap::new() };
    
    // processor.state.insert(user_a, acc_a);
    // processor.state.insert(user_b, acc_b);

    // Create a batch of transactions
    let tx_list: Vec<Box<dyn Transaction>> = vec![
        Box::new(Transfer { from_account: user_a, to_account: user_b, token: Token::SOL, amount: 10 }),
        Box::new(Swap { account: user_b, from_token: Token::SOL, to_token: Token::USDC, amount_in: 5, rate: 100 }),
        Box::new(Stake { account: user_a, token: Token::SOL, amount: 50 }),
    ];

    // processor.process_batch(tx_list);
    // processor.distribute_rewards();
}