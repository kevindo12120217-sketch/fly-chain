//! Minimal custom-token ledger prototype for FLY CHAIN.
//!
//! This is an in-memory prototype only. It has no transaction signatures,
//! persistent storage, block execution, smart contracts, or consensus.
//! Do not use it for real assets.

use std::collections::BTreeMap;

pub type TokenAmount = u128;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TokenDefinition {
    pub token_id: String,
    pub name: String,
    pub symbol: String,
    pub decimals: u8,
    pub owner: String,
    pub max_supply: TokenAmount,
    pub total_supply: TokenAmount,
    pub balances: BTreeMap<String, TokenAmount>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TokenError {
    InvalidField,
    InvalidDecimals,
    DuplicateToken,
    UnknownToken,
    Unauthorized,
    ZeroAmount,
    SupplyCapExceeded,
    InsufficientBalance,
    ArithmeticOverflow,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TokenRegistry {
    pub tokens: BTreeMap<String, TokenDefinition>,
}

impl TokenRegistry {
    /// Register a token with a fixed maximum supply and owner-controlled mint authority.
    /// Creation starts with zero supply; minting is a separate explicit operation.
    pub fn create_token(
        &mut self,
        token_id: String,
        name: String,
        symbol: String,
        decimals: u8,
        owner: String,
        max_supply: TokenAmount,
    ) -> Result<(), TokenError> {
        if token_id.trim().is_empty()
            || name.trim().is_empty()
            || symbol.trim().is_empty()
            || owner.trim().is_empty()
            || max_supply == 0
        {
            return Err(TokenError::InvalidField);
        }
        if decimals > 18 {
            return Err(TokenError::InvalidDecimals);
        }
        if self.tokens.contains_key(&token_id) {
            return Err(TokenError::DuplicateToken);
        }
        let definition = TokenDefinition {
            token_id: token_id.clone(),
            name,
            symbol,
            decimals,
            owner,
            max_supply,
            total_supply: 0,
            balances: BTreeMap::new(),
        };
        self.tokens.insert(token_id, definition);
        Ok(())
    }

    /// Mint tokens. In a real chain, caller identity must come from verified transaction auth.
    pub fn mint(
        &mut self,
        token_id: &str,
        caller: &str,
        recipient: &str,
        amount: TokenAmount,
    ) -> Result<(), TokenError> {
        if recipient.trim().is_empty() {
            return Err(TokenError::InvalidField);
        }
        if amount == 0 {
            return Err(TokenError::ZeroAmount);
        }
        let token = self.tokens.get(token_id).ok_or(TokenError::UnknownToken)?;
        if token.owner != caller {
            return Err(TokenError::Unauthorized);
        }
        let new_supply = token
            .total_supply
            .checked_add(amount)
            .ok_or(TokenError::ArithmeticOverflow)?;
        if new_supply > token.max_supply {
            return Err(TokenError::SupplyCapExceeded);
        }
        let old_balance = token.balances.get(recipient).copied().unwrap_or(0);
        let new_balance = old_balance
            .checked_add(amount)
            .ok_or(TokenError::ArithmeticOverflow)?;
        let token = self
            .tokens
            .get_mut(token_id)
            .ok_or(TokenError::UnknownToken)?;
        token.total_supply = new_supply;
        token.balances.insert(recipient.to_string(), new_balance);
        Ok(())
    }

    pub fn transfer(
        &mut self,
        token_id: &str,
        sender: &str,
        recipient: &str,
        amount: TokenAmount,
    ) -> Result<(), TokenError> {
        if sender.trim().is_empty() || recipient.trim().is_empty() {
            return Err(TokenError::InvalidField);
        }
        if amount == 0 {
            return Err(TokenError::ZeroAmount);
        }
        let token = self.tokens.get(token_id).ok_or(TokenError::UnknownToken)?;
        let sender_balance = token.balances.get(sender).copied().unwrap_or(0);
        if sender_balance < amount {
            return Err(TokenError::InsufficientBalance);
        }
        if sender == recipient {
            return Ok(());
        }
        let recipient_balance = token.balances.get(recipient).copied().unwrap_or(0);
        let new_recipient_balance = recipient_balance
            .checked_add(amount)
            .ok_or(TokenError::ArithmeticOverflow)?;
        let token = self
            .tokens
            .get_mut(token_id)
            .ok_or(TokenError::UnknownToken)?;
        token
            .balances
            .insert(sender.to_string(), sender_balance - amount);
        token
            .balances
            .insert(recipient.to_string(), new_recipient_balance);
        Ok(())
    }

    pub fn burn(
        &mut self,
        token_id: &str,
        holder: &str,
        amount: TokenAmount,
    ) -> Result<(), TokenError> {
        if amount == 0 {
            return Err(TokenError::ZeroAmount);
        }
        let token = self.tokens.get(token_id).ok_or(TokenError::UnknownToken)?;
        let balance = token.balances.get(holder).copied().unwrap_or(0);
        if balance < amount {
            return Err(TokenError::InsufficientBalance);
        }
        let new_supply = token
            .total_supply
            .checked_sub(amount)
            .ok_or(TokenError::ArithmeticOverflow)?;
        let token = self
            .tokens
            .get_mut(token_id)
            .ok_or(TokenError::UnknownToken)?;
        token.balances.insert(holder.to_string(), balance - amount);
        token.total_supply = new_supply;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn registry() -> TokenRegistry {
        let mut r = TokenRegistry::default();
        r.create_token(
            "token-1".into(),
            "Example Token".into(),
            "EXT".into(),
            6,
            "alice".into(),
            1_000_000,
        )
        .unwrap();
        r
    }
    #[test]
    fn creates_and_mints_within_cap() {
        let mut r = registry();
        r.mint("token-1", "alice", "alice", 500).unwrap();
        assert_eq!(r.tokens["token-1"].total_supply, 500);
        assert_eq!(r.tokens["token-1"].balances["alice"], 500);
    }
    #[test]
    fn only_owner_can_mint() {
        let mut r = registry();
        assert_eq!(
            r.mint("token-1", "mallory", "mallory", 1),
            Err(TokenError::Unauthorized)
        );
    }
    #[test]
    fn supply_cap_is_enforced() {
        let mut r = registry();
        assert_eq!(
            r.mint("token-1", "alice", "alice", 1_000_001),
            Err(TokenError::SupplyCapExceeded)
        );
        assert_eq!(r.tokens["token-1"].total_supply, 0);
    }
    #[test]
    fn transfer_moves_balances() {
        let mut r = registry();
        r.mint("token-1", "alice", "alice", 100).unwrap();
        r.transfer("token-1", "alice", "bob", 40).unwrap();
        assert_eq!(r.tokens["token-1"].balances["alice"], 60);
        assert_eq!(r.tokens["token-1"].balances["bob"], 40);
    }
    #[test]
    fn transfer_cannot_spend_more_than_balance() {
        let mut r = registry();
        assert_eq!(
            r.transfer("token-1", "alice", "bob", 1),
            Err(TokenError::InsufficientBalance)
        );
    }
    #[test]
    fn burn_reduces_balance_and_supply() {
        let mut r = registry();
        r.mint("token-1", "alice", "alice", 100).unwrap();
        r.burn("token-1", "alice", 25).unwrap();
        assert_eq!(r.tokens["token-1"].total_supply, 75);
        assert_eq!(r.tokens["token-1"].balances["alice"], 75);
    }
    #[test]
    fn decimals_above_limit_rejected() {
        let mut r = TokenRegistry::default();
        assert_eq!(
            r.create_token("x".into(), "X".into(), "X".into(), 19, "alice".into(), 100),
            Err(TokenError::InvalidDecimals)
        );
    }
}
