//! FLYUSD reserve-gated issuance state-machine prototype.
//!
//! This module is NOT a production stablecoin, reserve oracle, or proof of USD backing.
//! ReserveAttestation can currently only be constructed inside this crate. A production
//! implementation must connect that boundary to independently verified custodian/bank
//! reports, authenticated multi-party approvals, freshness checks, and audited governance.
//! Never accept a user/API-supplied reserve number as an attestation.

use std::collections::BTreeMap;

pub const FLYUSD_ASSET_ID: &str = "FLYUSD";
pub const FLYUSD_DECIMALS: u8 = 6;
pub const FLYUSD_UNITS_PER_USD: u128 = 1_000_000;
pub const USD_CENTS_TO_FLYUSD_UNITS: u128 = 10_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReserveAttestation {
    sequence: u64,
    eligible_usd_cents: u128,
}

impl ReserveAttestation {
    #[allow(dead_code)] // No authenticated reserve-report adapter exists yet.
    /// Internal trust boundary for a future verified reserve-report adapter.
    /// This does not verify a bank, custodian, account balance, or legal claim.
    pub(crate) fn from_verified_report(sequence: u64, eligible_usd_cents: u128) -> Self {
        Self {
            sequence,
            eligible_usd_cents,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StablecoinError {
    InvalidAuthority,
    Unauthorized,
    InvalidAttestation,
    StaleAttestation,
    AssetPaused,
    ZeroAmount,
    InvalidAddress,
    InsufficientBalance,
    ReserveLimitExceeded,
    ArithmeticOverflow,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlyUsdState {
    issuer: String,
    reserve_guardian: String,
    paused: bool,
    last_reserve_sequence: Option<u64>,
    eligible_reserve_cents: u128,
    total_supply: u128,
    balances: BTreeMap<String, u128>,
}

#[allow(dead_code)] // FLYUSD issuance remains disabled pending independent reserve integration.
impl FlyUsdState {
    pub fn new(
        issuer: impl Into<String>,
        reserve_guardian: impl Into<String>,
    ) -> Result<Self, StablecoinError> {
        let issuer = issuer.into();
        let reserve_guardian = reserve_guardian.into();
        if issuer.trim().is_empty()
            || reserve_guardian.trim().is_empty()
            || issuer == reserve_guardian
        {
            return Err(StablecoinError::InvalidAuthority);
        }
        Ok(Self {
            issuer,
            reserve_guardian,
            // FLYUSD issuance is disabled by default; governance must explicitly unpause.
            paused: true,
            last_reserve_sequence: None,
            eligible_reserve_cents: 0,
            total_supply: 0,
            balances: BTreeMap::new(),
        })
    }

    pub fn total_supply(&self) -> u128 {
        self.total_supply
    }

    pub fn balance_of(&self, address: &str) -> u128 {
        self.balances.get(address).copied().unwrap_or(0)
    }

    pub fn is_paused(&self) -> bool {
        self.paused
    }

    /// Records a strictly increasing reserve report from the trusted internal boundary.
    /// Production must verify the report's signature, source, scope, freshness and approval.
    pub(crate) fn reconcile_reserves(
        &mut self,
        caller: &str,
        attestation: ReserveAttestation,
    ) -> Result<(), StablecoinError> {
        if caller != self.reserve_guardian {
            return Err(StablecoinError::Unauthorized);
        }
        if attestation.eligible_usd_cents == 0 {
            return Err(StablecoinError::InvalidAttestation);
        }
        if let Some(previous) = self.last_reserve_sequence {
            if attestation.sequence <= previous {
                return Err(StablecoinError::StaleAttestation);
            }
        }
        let maximum_units = attestation
            .eligible_usd_cents
            .checked_mul(USD_CENTS_TO_FLYUSD_UNITS)
            .ok_or(StablecoinError::ArithmeticOverflow)?;
        if self.total_supply > maximum_units {
            return Err(StablecoinError::ReserveLimitExceeded);
        }
        self.eligible_reserve_cents = attestation.eligible_usd_cents;
        self.last_reserve_sequence = Some(attestation.sequence);
        Ok(())
    }

    /// Mints only within the latest recorded eligible-reserve ceiling.
    /// The caller identity must be supplied by authenticated consensus execution.
    pub(crate) fn mint(
        &mut self,
        caller: &str,
        recipient: &str,
        amount: u128,
    ) -> Result<(), StablecoinError> {
        if caller != self.issuer {
            return Err(StablecoinError::Unauthorized);
        }
        if self.last_reserve_sequence.is_none() {
            return Err(StablecoinError::InvalidAttestation);
        }
        if self.paused {
            return Err(StablecoinError::AssetPaused);
        }
        if recipient.trim().is_empty() {
            return Err(StablecoinError::InvalidAddress);
        }
        if amount == 0 {
            return Err(StablecoinError::ZeroAmount);
        }
        let next_supply = self
            .total_supply
            .checked_add(amount)
            .ok_or(StablecoinError::ArithmeticOverflow)?;
        let reserve_ceiling = self
            .eligible_reserve_cents
            .checked_mul(USD_CENTS_TO_FLYUSD_UNITS)
            .ok_or(StablecoinError::ArithmeticOverflow)?;
        if next_supply > reserve_ceiling {
            return Err(StablecoinError::ReserveLimitExceeded);
        }
        let next_balance = self
            .balance_of(recipient)
            .checked_add(amount)
            .ok_or(StablecoinError::ArithmeticOverflow)?;
        self.total_supply = next_supply;
        self.balances.insert(recipient.to_string(), next_balance);
        Ok(())
    }

    /// Burns tokens from the authenticated holder's balance.
    pub(crate) fn burn(&mut self, caller: &str, amount: u128) -> Result<(), StablecoinError> {
        if self.paused {
            return Err(StablecoinError::AssetPaused);
        }
        if caller.trim().is_empty() {
            return Err(StablecoinError::InvalidAddress);
        }
        if amount == 0 {
            return Err(StablecoinError::ZeroAmount);
        }
        let balance = self.balance_of(caller);
        if balance < amount {
            return Err(StablecoinError::InsufficientBalance);
        }
        let next_supply = self
            .total_supply
            .checked_sub(amount)
            .ok_or(StablecoinError::ArithmeticOverflow)?;
        self.balances.insert(caller.to_string(), balance - amount);
        self.total_supply = next_supply;
        Ok(())
    }

    /// Emergency pause authority is separate from issuance and reserve reconciliation.
    pub(crate) fn set_paused(&mut self, caller: &str, paused: bool) -> Result<(), StablecoinError> {
        if caller != self.reserve_guardian {
            return Err(StablecoinError::Unauthorized);
        }
        if !paused && (self.last_reserve_sequence.is_none() || self.eligible_reserve_cents == 0) {
            return Err(StablecoinError::InvalidAttestation);
        }
        self.paused = paused;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> FlyUsdState {
        FlyUsdState::new("issuer", "guardian").unwrap()
    }

    fn enable_test_issuance(state: &mut FlyUsdState) {
        state.set_paused("guardian", false).unwrap();
    }

    fn reserve(sequence: u64, cents: u128) -> ReserveAttestation {
        ReserveAttestation::from_verified_report(sequence, cents)
    }

    #[test]
    fn asset_identity_and_precision_are_explicit() {
        assert_eq!(FLYUSD_ASSET_ID, "FLYUSD");
        assert_eq!(FLYUSD_DECIMALS, 6);
        assert_eq!(FLYUSD_UNITS_PER_USD, 1_000_000);
    }

    #[test]
    fn issuance_starts_disabled_even_after_a_reserve_report() {
        let mut s = state();
        assert!(s.is_paused());
        s.reconcile_reserves("guardian", reserve(1, 100)).unwrap();
        assert_eq!(
            s.mint("issuer", "alice", 1),
            Err(StablecoinError::AssetPaused)
        );
        assert_eq!(s.total_supply(), 0);
    }

    #[test]
    fn issuance_cannot_be_unpaused_without_a_reserve_report() {
        let mut s = state();
        assert_eq!(
            s.set_paused("guardian", false),
            Err(StablecoinError::InvalidAttestation)
        );
        assert!(s.is_paused());
    }

    #[test]
    fn cannot_mint_before_reserve_report() {
        let mut s = state();
        assert_eq!(
            s.mint("issuer", "alice", 1),
            Err(StablecoinError::InvalidAttestation)
        );
        assert_eq!(s.total_supply(), 0);
    }

    #[test]
    fn one_usd_reserve_supports_one_usd_token_units() {
        let mut s = state();
        s.reconcile_reserves("guardian", reserve(1, 100)).unwrap();
        enable_test_issuance(&mut s);
        s.mint("issuer", "alice", 1_000_000).unwrap();
        assert_eq!(s.total_supply(), 1_000_000);
        assert_eq!(s.balance_of("alice"), 1_000_000);
    }

    #[test]
    fn mint_cannot_exceed_eligible_reserve_ceiling() {
        let mut s = state();
        s.reconcile_reserves("guardian", reserve(1, 100)).unwrap();
        enable_test_issuance(&mut s);
        assert_eq!(
            s.mint("issuer", "alice", 1_000_001),
            Err(StablecoinError::ReserveLimitExceeded)
        );
        assert_eq!(s.total_supply(), 0);
    }

    #[test]
    fn only_issuer_can_mint() {
        let mut s = state();
        s.reconcile_reserves("guardian", reserve(1, 100)).unwrap();
        assert_eq!(
            s.mint("mallory", "mallory", 1),
            Err(StablecoinError::Unauthorized)
        );
    }

    #[test]
    fn only_guardian_can_update_reserves_or_pause() {
        let mut s = state();
        assert_eq!(
            s.reconcile_reserves("mallory", reserve(1, 100)),
            Err(StablecoinError::Unauthorized)
        );
        assert_eq!(
            s.set_paused("mallory", true),
            Err(StablecoinError::Unauthorized)
        );
    }

    #[test]
    fn stale_or_replayed_reserve_sequence_is_rejected() {
        let mut s = state();
        s.reconcile_reserves("guardian", reserve(7, 100)).unwrap();
        assert_eq!(
            s.reconcile_reserves("guardian", reserve(7, 200)),
            Err(StablecoinError::StaleAttestation)
        );
        assert_eq!(
            s.reconcile_reserves("guardian", reserve(6, 200)),
            Err(StablecoinError::StaleAttestation)
        );
    }

    #[test]
    fn reserve_reduction_below_supply_is_rejected_atomically() {
        let mut s = state();
        s.reconcile_reserves("guardian", reserve(1, 100)).unwrap();
        enable_test_issuance(&mut s);
        s.mint("issuer", "alice", 1_000_000).unwrap();
        assert_eq!(
            s.reconcile_reserves("guardian", reserve(2, 99)),
            Err(StablecoinError::ReserveLimitExceeded)
        );
        assert_eq!(s.total_supply(), 1_000_000);
    }

    #[test]
    fn burn_reduces_supply_and_holder_balance() {
        let mut s = state();
        s.reconcile_reserves("guardian", reserve(1, 100)).unwrap();
        enable_test_issuance(&mut s);
        s.mint("issuer", "alice", 500_000).unwrap();
        s.burn("alice", 125_000).unwrap();
        assert_eq!(s.balance_of("alice"), 375_000);
        assert_eq!(s.total_supply(), 375_000);
    }

    #[test]
    fn guardian_pause_blocks_mint_and_burn() {
        let mut s = state();
        s.reconcile_reserves("guardian", reserve(1, 100)).unwrap();
        enable_test_issuance(&mut s);
        s.mint("issuer", "alice", 100).unwrap();
        s.set_paused("guardian", true).unwrap();
        assert_eq!(
            s.mint("issuer", "alice", 1),
            Err(StablecoinError::AssetPaused)
        );
        assert_eq!(s.burn("alice", 1), Err(StablecoinError::AssetPaused));
    }

    #[test]
    fn invalid_authorities_are_rejected() {
        assert_eq!(
            FlyUsdState::new("", "guardian"),
            Err(StablecoinError::InvalidAuthority)
        );
        assert_eq!(
            FlyUsdState::new("same", "same"),
            Err(StablecoinError::InvalidAuthority)
        );
    }
}
