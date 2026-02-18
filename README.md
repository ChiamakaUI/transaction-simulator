# Transaction Simulator
A concurrent transaction execution engine written in Rust.

## Overview

This project simulates a simplified blockchain transaction processor featuring:

- Trait-based transaction abstraction
- Concurrent execution using rayon
- Optimistic conflict resolution
- Account state management with DashMap
- Staking and reward distribution
- Priority-based transaction ordering

## Architecture
### Account Model
Each account contains:
- liquid_balance
- staked_balance
  
Balances are stored per token.

### Supported Transactions

Transfer — move tokens between accounts

Swap — exchange one token for another

Stake — lock tokens to earn rewards

All transactions implement the Transaction trait:
```
pub trait Transaction: Send + Sync {
    fn execute(&self, state: &AccountDb) -> Result<(), TransactionError>;
    fn validate(&self, state: &AccountDb) -> Result<(), TransactionError>;
    fn priority(&self) -> u64;
    fn required_keys(&self) -> Vec<Uuid>;
}
```
### Concurrency Model

Transactions are processed in parallel using rayon.

A `ConflictManager` prevents concurrent modification of the same accounts using optimistic locking.

### Reward System

Staked balances earn rewards at a fixed rate:
```
reward = staked_balance / 20  // 5%
```
Rewards are added to the liquid balance.

### Priority Handling

Transactions are sorted by `priority()` before execution.

Higher priority transactions execute first.

This simulates fee-based or stake-based transaction ordering.

### Future Improvements

- Mempool simulation
- Deterministic block execution
- Slashing mechanism for staking
- Persistent state storage
