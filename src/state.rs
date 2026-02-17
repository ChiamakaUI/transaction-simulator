use dashmap::{DashMap, DashSet};
use std::sync::Arc;
use rayon::prelude::*;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Token {
    USDC,
    USDT,
    SOL,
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

impl AccountDb {
    pub fn new() -> Self {
        Self {
            accounts: Arc::new(DashMap::new()),
        }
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
    queue: Vec<Box<dyn Transaction>>,
}

impl TransactionProcessor {
    fn process_batch(&self, state:&AccountDb ) {
        let manager = ConflictManager::new();

        self.queue.par_iter().for_each(|tx| {
            let keys = tx.required_keys();

            if manager.try_lock(&keys) {
                if tx.validate(state).is_ok() {
                    let _ = tx.execute(&state);
                }

                manager.unlock(&keys);

            } else {

            }
        });
    }

    fn distribute_rewards(&self) {}
}

// struct TransactionScheduler {
//     queue: Vec<Box<dyn Transaction>>,
// }

// impl TransactionScheduler {
//     // group/sort transactions
//     fn process(&mut self, state: &mut AccountDb) {
//         // higher priority first
//         self.queue.sort_by_key(|tx| std::cmp::Reverse(tx.priority()));

//         for tx in self.queue.drain(..) {
//             if let Err(e) = tx.validate(state) {
//                 println!("Validation failed: {:?}", e);
//                 continue;
//             }

//             if let Err(e) = tx.execute(state) {
//                 println!("Execution failed: {:?}", e);
//             }
//         }
//     }
// }

// --- The Scheduler/Processor ---

// struct TransactionProcessor {
//     state: Arc<DashMap<Uuid, Account>>,
// }

// impl TransactionProcessor {
//     pub fn new() -> Self {
//         Self { state: Arc::new(DashMap::new()) }
//     }

//     pub fn process_batch(&self, txs: Vec<Box<dyn Transaction>>) {
//         // 1. Parallel validation and execution using Rayon
//         // In a real blockchain, we'd group non-conflicting TXs together
//         txs.into_par_iter().for_each(|tx| {
//             // Check for locks/conflicts (Simplified: DashMap handles low-level entry locking)
//             match tx.validate(&self.state) {
//                 Ok(_) => {
//                     if let Err(e) = tx.execute(&self.state) {
//                         println!("Execution failed: {}", e);
//                     } else {
//                         println!("Transaction processed successfully!");
//                     }
//                 }
//                 Err(e) => println!("Validation failed: {}", e),
//             }
//         });
//     }

//     pub fn distribute_rewards(&self) {
//         println!("--- Distributing Rewards ---");

//         self.state.iter().for_each(|entry| {
//             let account = entry.value();

//             // Chain: Iterate through staked tokens, calculate 5% reward, and add it
//             account.staked_balances.iter_mut().for_each(|mut pair| {
//                 let (token, staked_amount) = pair.pair_mut();
//                 let reward = (*staked_amount as f64 * 0.05) as u64;

//                 if reward > 0 {
//                     *staked_amount += reward;
//                     println!("Account {:?} earned {} {:?} in rewards", account.id, reward, token);
//                 }
//             });
//         });
//     }
// }
