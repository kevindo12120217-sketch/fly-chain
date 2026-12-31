//! Merchant invoice and settlement state machine for future Flysmartglobal checkout.
//!
//! This crate contains deterministic business rules only. It does not connect to
//! a blockchain, issue invoices over HTTP, verify chain proofs, or move funds.

use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaymentInvoice {
    pub invoice_id: String,
    /// Opaque order reference only. Never put customer PII here.
    pub order_ref: String,
    pub chain_id: String,
    pub asset_id: String,
    pub recipient: String,
    pub amount_minor: u128,
    pub created_at_unix: u64,
    pub expires_at_unix: u64,
    pub status: InvoiceStatus,
    pub accepted_payment_ids: BTreeSet<String>,
    pub received_minor: u128,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InvoiceStatus {
    Open,
    Underpaid,
    Paid,
    Overpaid,
    Expired,
    Cancelled,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifiedPayment {
    /// Must be supplied only by a trusted chain adapter after independent verification.
    pub payment_id: String,
    pub chain_id: String,
    pub asset_id: String,
    pub recipient: String,
    pub amount_minor: u128,
    pub observed_at_unix: u64,
    pub finalized: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InvoiceError {
    EmptyRequiredField,
    InvalidAmount,
    InvalidExpiry,
    InvoiceNotOpen,
    PaymentNotFinalized,
    PaymentBeforeInvoice,
    PaymentAfterExpiry,
    ZeroPayment,
    WrongChain,
    WrongAsset,
    WrongRecipient,
    DuplicatePayment,
    ArithmeticOverflow,
}

impl PaymentInvoice {
    // Keep the explicit constructor arguments for source compatibility: each value
    // is a distinct invoice invariant and grouping them now would break callers.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        invoice_id: impl Into<String>,
        order_ref: impl Into<String>,
        chain_id: impl Into<String>,
        asset_id: impl Into<String>,
        recipient: impl Into<String>,
        amount_minor: u128,
        created_at_unix: u64,
        expires_at_unix: u64,
    ) -> Result<Self, InvoiceError> {
        let invoice_id = invoice_id.into();
        let order_ref = order_ref.into();
        let chain_id = chain_id.into();
        let asset_id = asset_id.into();
        let recipient = recipient.into();
        if invoice_id.is_empty()
            || order_ref.is_empty()
            || chain_id.is_empty()
            || asset_id.is_empty()
            || recipient.is_empty()
        {
            return Err(InvoiceError::EmptyRequiredField);
        }
        if amount_minor == 0 {
            return Err(InvoiceError::InvalidAmount);
        }
        if expires_at_unix <= created_at_unix {
            return Err(InvoiceError::InvalidExpiry);
        }
        Ok(Self {
            invoice_id,
            order_ref,
            chain_id,
            asset_id,
            recipient,
            amount_minor,
            created_at_unix,
            expires_at_unix,
            status: InvoiceStatus::Open,
            accepted_payment_ids: BTreeSet::new(),
            received_minor: 0,
        })
    }

    /// Apply a payment only after a chain adapter has independently verified
    /// the transaction and its chain-specific finality.
    pub fn apply_verified_payment(
        &mut self,
        payment: &VerifiedPayment,
    ) -> Result<InvoiceStatus, InvoiceError> {
        if self.status == InvoiceStatus::Cancelled
            || self.status == InvoiceStatus::Expired
            || self.status == InvoiceStatus::Paid
            || self.status == InvoiceStatus::Overpaid
        {
            return Err(InvoiceError::InvoiceNotOpen);
        }
        if !payment.finalized {
            return Err(InvoiceError::PaymentNotFinalized);
        }
        if payment.observed_at_unix < self.created_at_unix {
            return Err(InvoiceError::PaymentBeforeInvoice);
        }
        if payment.observed_at_unix > self.expires_at_unix {
            return Err(InvoiceError::PaymentAfterExpiry);
        }
        if payment.amount_minor == 0 {
            return Err(InvoiceError::ZeroPayment);
        }
        if payment.chain_id != self.chain_id {
            return Err(InvoiceError::WrongChain);
        }
        if payment.asset_id != self.asset_id {
            return Err(InvoiceError::WrongAsset);
        }
        if payment.recipient != self.recipient {
            return Err(InvoiceError::WrongRecipient);
        }
        if payment.payment_id.is_empty() {
            return Err(InvoiceError::EmptyRequiredField);
        }
        if self.accepted_payment_ids.contains(&payment.payment_id) {
            return Err(InvoiceError::DuplicatePayment);
        }

        let next_received = self
            .received_minor
            .checked_add(payment.amount_minor)
            .ok_or(InvoiceError::ArithmeticOverflow)?;
        self.accepted_payment_ids.insert(payment.payment_id.clone());
        self.received_minor = next_received;
        self.status = if next_received < self.amount_minor {
            InvoiceStatus::Underpaid
        } else if next_received == self.amount_minor {
            InvoiceStatus::Paid
        } else {
            InvoiceStatus::Overpaid
        };
        Ok(self.status.clone())
    }

    pub fn expire(&mut self, now_unix: u64) -> Result<(), InvoiceError> {
        if self.status != InvoiceStatus::Open && self.status != InvoiceStatus::Underpaid {
            return Err(InvoiceError::InvoiceNotOpen);
        }
        if now_unix < self.expires_at_unix {
            return Err(InvoiceError::InvalidExpiry);
        }
        self.status = InvoiceStatus::Expired;
        Ok(())
    }

    pub fn cancel(&mut self) -> Result<(), InvoiceError> {
        if self.status != InvoiceStatus::Open && self.status != InvoiceStatus::Underpaid {
            return Err(InvoiceError::InvoiceNotOpen);
        }
        self.status = InvoiceStatus::Cancelled;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn invoice() -> PaymentInvoice {
        PaymentInvoice::new(
            "inv-001",
            "order-opaque-1",
            "fly-devnet-1",
            "FLY_NATIVE",
            "fly1merchant",
            100,
            1_000,
            1_600,
        )
        .unwrap()
    }
    fn payment(id: &str, amount: u128) -> VerifiedPayment {
        VerifiedPayment {
            payment_id: id.into(),
            chain_id: "fly-devnet-1".into(),
            asset_id: "FLY_NATIVE".into(),
            recipient: "fly1merchant".into(),
            amount_minor: amount,
            observed_at_unix: 1_100,
            finalized: true,
        }
    }

    #[test]
    fn exact_payment_marks_invoice_paid() {
        let mut i = invoice();
        assert_eq!(
            i.apply_verified_payment(&payment("tx-1", 100)),
            Ok(InvoiceStatus::Paid)
        );
    }
    #[test]
    fn partial_payments_can_complete_invoice() {
        let mut i = invoice();
        assert_eq!(
            i.apply_verified_payment(&payment("tx-1", 40)),
            Ok(InvoiceStatus::Underpaid)
        );
        assert_eq!(
            i.apply_verified_payment(&payment("tx-2", 60)),
            Ok(InvoiceStatus::Paid)
        );
    }
    #[test]
    fn overpayment_is_not_silently_marked_paid() {
        let mut i = invoice();
        assert_eq!(
            i.apply_verified_payment(&payment("tx-1", 101)),
            Ok(InvoiceStatus::Overpaid)
        );
    }
    #[test]
    fn duplicate_payment_is_rejected() {
        let mut i = invoice();
        i.apply_verified_payment(&payment("tx-1", 50)).unwrap();
        assert_eq!(
            i.apply_verified_payment(&payment("tx-1", 50)),
            Err(InvoiceError::DuplicatePayment)
        );
        assert_eq!(i.received_minor, 50);
    }
    #[test]
    fn wrong_network_or_asset_is_rejected() {
        let mut i = invoice();
        let mut p = payment("tx-1", 100);
        p.chain_id = "ethereum".into();
        assert_eq!(i.apply_verified_payment(&p), Err(InvoiceError::WrongChain));
        let mut p = payment("tx-2", 100);
        p.asset_id = "FAKE_FLY".into();
        assert_eq!(i.apply_verified_payment(&p), Err(InvoiceError::WrongAsset));
    }
    #[test]
    fn unfinalized_payment_is_rejected() {
        let mut i = invoice();
        let mut p = payment("tx-1", 100);
        p.finalized = false;
        assert_eq!(
            i.apply_verified_payment(&p),
            Err(InvoiceError::PaymentNotFinalized)
        );
    }
    #[test]
    fn payment_to_wrong_recipient_is_rejected() {
        let mut i = invoice();
        let mut p = payment("tx-1", 100);
        p.recipient = "attacker".into();
        assert_eq!(
            i.apply_verified_payment(&p),
            Err(InvoiceError::WrongRecipient)
        );
    }
    #[test]
    fn expired_invoice_cannot_accept_payment() {
        let mut i = invoice();
        i.expire(1_600).unwrap();
        assert_eq!(
            i.apply_verified_payment(&payment("tx-1", 100)),
            Err(InvoiceError::InvoiceNotOpen)
        );
    }
    #[test]
    fn payment_observed_after_expiry_is_rejected() {
        let mut i = invoice();
        let mut p = payment("tx-late", 100);
        p.observed_at_unix = 1_601;
        assert_eq!(
            i.apply_verified_payment(&p),
            Err(InvoiceError::PaymentAfterExpiry)
        );
        assert_eq!(i.received_minor, 0);
    }
    #[test]
    fn zero_value_payment_is_rejected() {
        let mut i = invoice();
        assert_eq!(
            i.apply_verified_payment(&payment("tx-zero", 0)),
            Err(InvoiceError::ZeroPayment)
        );
    }
    #[test]
    fn cannot_overflow_received_total() {
        let mut i = invoice();
        i.amount_minor = u128::MAX;
        assert_eq!(
            i.apply_verified_payment(&payment("tx-1", u128::MAX - 1)),
            Ok(InvoiceStatus::Underpaid)
        );
        assert_eq!(
            i.apply_verified_payment(&payment("tx-2", 2)),
            Err(InvoiceError::ArithmeticOverflow)
        );
        assert_eq!(i.received_minor, u128::MAX - 1);
    }
}
