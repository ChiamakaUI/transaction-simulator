use dashmap::DashMap;
use std::sync::Arc;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Token {
    Usdc,
    Usdt,
    Sol,
}

pub struct AccountBalance {
    pub liquid_balance: u64,
    pub staked_balance: u64,
}

pub struct Account {
    pub balances: DashMap<Token, AccountBalance>,
}

pub struct AccountDb {
   pub accounts: Arc<DashMap<Uuid, Account>>,
}

pub enum TransactionError {
    AccountNotFound,
    TokenNotFound,
    InsufficientBalance,
    InvalidAmount,
}

pub trait Transaction {
    fn execute(&self, state: &mut AccountDb) -> Result<(), TransactionError>;
    fn validate(&self, state: &AccountDb) -> Result<(), TransactionError>;
    fn priority(&self) -> u64;
}



// struct TransactionScheduler {
//     transactions: Vec<Box<dyn Transaction>>,
// }
