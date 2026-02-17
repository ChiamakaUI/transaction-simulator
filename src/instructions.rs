use uuid::Uuid;

use crate::state::{AccountBalance, AccountDb, Token, Transaction, TransactionError};

pub struct Transfer {
    pub from_account: Uuid,
    pub to_account: Uuid,
    pub token: Token,
    pub amount: u64,
    pub fee: u64,
} 

impl Transaction for Transfer {
    fn validate(&self, state: &AccountDb) -> Result<(), TransactionError> {
        if self.amount == 0 {
            return Err(TransactionError::InvalidAmount);
        }

        let from_account = state
            .accounts
            .get(&self.from_account)
            .ok_or(TransactionError::AccountNotFound)?;

        let balance = from_account
            .balances
            .get(&self.token)
            .ok_or(TransactionError::TokenNotFound)?;

        if balance.liquid_balance < self.amount {
            return Err(TransactionError::InsufficientBalance);
        }

        Ok(())
    }

    fn execute(&self, state: &AccountDb) -> Result<(), TransactionError> {
        let from_account = state
            .accounts
            .get_mut(&self.from_account)
            .ok_or(TransactionError::AccountNotFound)?;

        let to_account = state
            .accounts
            .get_mut(&self.to_account)
            .ok_or(TransactionError::AccountNotFound)?;

        let mut from_balance = from_account
            .balances
            .get_mut(&self.token)
            .ok_or(TransactionError::TokenNotFound)?;

        from_balance.liquid_balance -= self.amount;

        let mut to_balance = to_account
            .balances
            .entry(self.token)
            .or_insert(AccountBalance {
                liquid_balance: 0,
                staked_balance: 0,
            });

        to_balance.liquid_balance += self.amount;

        Ok(())
    }

    fn priority(&self) -> u64 {
        self.fee
    }

    fn required_keys(&self) -> Vec<Uuid> {
        vec![self.from_account, self.to_account]
    }
}

pub struct Swap {
    pub from_token: Token,
    pub to_token: Token,
    pub rate: u64,
    pub amount_in: u64,
    pub account: Uuid,
    pub fee: u64,
}

impl Transaction for Swap {
    fn execute(&self, state: &AccountDb) -> Result<(), TransactionError> {
        let user_account = state
            .accounts
            .get_mut(&self.account)
            .ok_or(TransactionError::AccountNotFound)?;

        let mut from_token_balance = user_account
            .balances
            .get_mut(&self.from_token)
            .ok_or(TransactionError::TokenNotFound)?;
        from_token_balance.liquid_balance -= self.amount_in;

        let swap_amount = self.rate * self.amount_in;
        let mut to_token_balance =
            user_account
                .balances
                .entry(self.to_token)
                .or_insert(AccountBalance {
                    liquid_balance: 0,
                    staked_balance: 0,
                });

        to_token_balance.liquid_balance += swap_amount;

        Ok(())
    }

    fn validate(&self, state: &AccountDb) -> Result<(), TransactionError> {
        if self.amount_in == 0 {
            return Err(TransactionError::InvalidAmount);
        }

        let user_account = state
            .accounts
            .get(&self.account)
            .ok_or(TransactionError::AccountNotFound)?;

        let from_balance = user_account
            .balances
            .get(&self.from_token)
            .ok_or(TransactionError::TokenNotFound)?;

        if from_balance.liquid_balance < self.amount_in {
            return Err(TransactionError::InsufficientBalance);
        }

        Ok(())
    }

    fn priority(&self) -> u64 {
        self.fee
    }

    fn required_keys(&self) -> Vec<Uuid> {
        vec![self.account]
    }
}

pub struct Stake {
    pub amount: u64,
    pub token: Token,
    pub account: Uuid,
    pub fee: u64,
}

impl Transaction for Stake {
    fn execute(&self, state: &AccountDb) -> Result<(), TransactionError> {
        let user_account = state
            .accounts
            .get(&self.account)
            .ok_or(TransactionError::AccountNotFound)?;

        let mut balance = user_account.balances.get_mut(&self.token).unwrap();

        balance.liquid_balance -= self.amount;
        balance.staked_balance += self.amount;

        Ok(())
    }

    fn validate(&self, state: &AccountDb) -> Result<(), TransactionError> {
        if self.amount == 0 {
            return Err(TransactionError::InvalidAmount);
        }

        let user_account = state
            .accounts
            .get(&self.account)
            .ok_or(TransactionError::AccountNotFound)?;

        let token_bal = user_account
            .balances
            .get(&self.token)
            .ok_or(TransactionError::TokenNotFound)?;

        if token_bal.liquid_balance < self.amount {
            return Err(TransactionError::InsufficientBalance);
        }

        Ok(())
    }

    fn priority(&self) -> u64 {
        self.fee
    }

    fn required_keys(&self) -> Vec<Uuid> {
        vec![self.account]
    }
}
