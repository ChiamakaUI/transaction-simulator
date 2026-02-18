use dashmap::{DashMap, DashSet};
use rayon::prelude::*;
use std::sync::{Arc, Mutex};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Token {
    USDC,
    USDT,
    SOL,
}

#[derive(Clone, Copy)]
pub struct AccountBalance {
    pub liquid_balance: u64,
    pub staked_balance: u64,
}

#[derive(Clone)]
pub struct Account {
    pub balances: DashMap<Token, AccountBalance>,
}

pub struct AccountDb {
    pub accounts: Arc<DashMap<Uuid, Account>>,
}

impl AccountDb {
    pub fn new() -> Self {
        Self {
            accounts: Arc::new(DashMap::new()),
        }
    }

    pub fn create_account(&self) -> Uuid {
        let user_id = Uuid::new_v4();
        self.accounts.insert(
            user_id,
            Account {
                balances: DashMap::new(),
            },
        );
        user_id
    }

    pub fn add_balance(&self, id: Uuid, token: Token, amount: u64) -> Result<(), TransactionError> {
        if amount == 0 {
            return Err(TransactionError::InvalidAmount);
        }
        let user_account = self
            .accounts
            .get(&id)
            .ok_or(TransactionError::AccountNotFound)?;

        user_account
            .balances
            .entry(token)
            .and_modify(|bal| {
                bal.liquid_balance += amount;
            })
            .or_insert(AccountBalance {
                liquid_balance: amount,
                staked_balance: 0,
            });
        Ok(())
    }
}

#[derive(Debug)]
pub enum TransactionError {
    AccountNotFound,
    TokenNotFound,
    InsufficientBalance,
    InvalidAmount,
}

pub trait Transaction: Send + Sync {
    fn execute(&self, state: &AccountDb) -> Result<(), TransactionError>;
    fn validate(&self, state: &AccountDb) -> Result<(), TransactionError>;
    fn priority(&self) -> u64;
    fn required_keys(&self) -> Vec<Uuid>;
}

pub struct ConflictManager {
    busy_accounts: Arc<DashSet<Uuid>>,
}

impl ConflictManager {
    pub fn new() -> Self {
        Self {
            busy_accounts: Arc::new(DashSet::new()),
        }
    }

    pub fn try_lock(&self, keys: &[Uuid]) -> bool {
        let mut locked_so_far = Vec::new();

        for key in keys {
            if self.busy_accounts.insert(*key) {
                locked_so_far.push(*key);
            } else {
                for locked_key in locked_so_far {
                    self.busy_accounts.remove(&locked_key);
                }
                return false;
            }
        }
        true
    }

    pub fn unlock(&self, keys: &[Uuid]) {
        for key in keys {
            self.busy_accounts.remove(key);
        }
    }
}

pub struct TransactionProcessor {
    pub queue: Vec<Box<dyn Transaction>>,
}

impl TransactionProcessor {
    pub fn process_batch(&mut self, state: &AccountDb) {
        let mut pending: Vec<Box<dyn Transaction>> = std::mem::take(&mut self.queue);
        let mut retries = 0;
        let max_retries = 3;

        while !pending.is_empty() && retries < max_retries {
            pending.sort_by(|a, b| b.priority().cmp(&a.priority()));

            let manager = ConflictManager::new();
            let failed: Arc<Mutex<Vec<Box<dyn Transaction>>>> = Arc::new(Mutex::new(Vec::new()));

            pending.into_par_iter().for_each(|tx| {
                let keys = tx.required_keys();

                if manager.try_lock(&keys) {
                    if tx.validate(state).is_ok() {
                        let _ = tx.execute(&state);
                        println!("Executed Tx touching {:?}", keys);
                    }

                    manager.unlock(&keys);
                } else {
                    failed.lock().unwrap().push(tx);
                }
            });

            let mut guard = failed.lock().unwrap();
            pending = std::mem::take(&mut *guard);
            retries += 1;
        }
    }

    pub fn distribute_rewards(&self, state: &AccountDb) {
        for account_entry in state.accounts.iter() {
            let account = account_entry.value();

            for mut balance_entry in account.balances.iter_mut() {
                let balance = balance_entry.value_mut();

                if balance.staked_balance > 0 {
                    let reward = balance.staked_balance / 20;
                    balance.liquid_balance += reward;
                }
            }
        }
    }
}
