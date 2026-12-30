//! Read-only multi-chain adapter boundary for the FLY CHAIN research project.
//!
//! This crate intentionally contains network descriptors and interfaces only.
//! It does not connect to RPC endpoints, verify remote consensus, sign/send
//! transactions, custody keys, or bridge assets. Do not use it for payments.

/// Distinguishes network execution and transaction models. Similar-looking
/// networks are not interchangeable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChainFamily {
    BitcoinUtxo,
    EvmAccount,
    TronAccount,
    SolanaRuntime,
    SuiObject,
    AptosMove,
}

/// Stable logical identifiers. These are not user-facing addresses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Network {
    BitcoinMainnet,
    EthereumMainnet,
    BnbSmartChainMainnet,
    TronMainnet,
    SolanaMainnet,
    BaseMainnet,
    ArbitrumOne,
    PolygonPos,
    SuiMainnet,
    AptosMainnet,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NetworkDescriptor {
    pub network: Network,
    pub display_name: &'static str,
    pub family: ChainFamily,
    /// EVM chain ID where applicable. None for non-EVM networks.
    pub evm_chain_id: Option<u64>,
    /// Indicates that a production-grade reader has NOT yet been implemented.
    pub read_only_adapter_implemented: bool,
}

pub const NETWORKS: [NetworkDescriptor; 10] = [
    NetworkDescriptor {
        network: Network::BitcoinMainnet,
        display_name: "Bitcoin",
        family: ChainFamily::BitcoinUtxo,
        evm_chain_id: None,
        read_only_adapter_implemented: false,
    },
    NetworkDescriptor {
        network: Network::EthereumMainnet,
        display_name: "Ethereum",
        family: ChainFamily::EvmAccount,
        evm_chain_id: Some(1),
        read_only_adapter_implemented: false,
    },
    NetworkDescriptor {
        network: Network::BnbSmartChainMainnet,
        display_name: "BNB Smart Chain",
        family: ChainFamily::EvmAccount,
        evm_chain_id: Some(56),
        read_only_adapter_implemented: false,
    },
    NetworkDescriptor {
        network: Network::TronMainnet,
        display_name: "TRON",
        family: ChainFamily::TronAccount,
        evm_chain_id: None,
        read_only_adapter_implemented: false,
    },
    NetworkDescriptor {
        network: Network::SolanaMainnet,
        display_name: "Solana",
        family: ChainFamily::SolanaRuntime,
        evm_chain_id: None,
        read_only_adapter_implemented: false,
    },
    NetworkDescriptor {
        network: Network::BaseMainnet,
        display_name: "Base",
        family: ChainFamily::EvmAccount,
        evm_chain_id: Some(8453),
        read_only_adapter_implemented: false,
    },
    NetworkDescriptor {
        network: Network::ArbitrumOne,
        display_name: "Arbitrum One",
        family: ChainFamily::EvmAccount,
        evm_chain_id: Some(42161),
        read_only_adapter_implemented: false,
    },
    NetworkDescriptor {
        network: Network::PolygonPos,
        display_name: "Polygon PoS",
        family: ChainFamily::EvmAccount,
        evm_chain_id: Some(137),
        read_only_adapter_implemented: false,
    },
    NetworkDescriptor {
        network: Network::SuiMainnet,
        display_name: "Sui",
        family: ChainFamily::SuiObject,
        evm_chain_id: None,
        read_only_adapter_implemented: false,
    },
    NetworkDescriptor {
        network: Network::AptosMainnet,
        display_name: "Aptos",
        family: ChainFamily::AptosMove,
        evm_chain_id: None,
        read_only_adapter_implemented: false,
    },
];

impl Network {
    pub fn descriptor(self) -> &'static NetworkDescriptor {
        NETWORKS
            .iter()
            .find(|entry| entry.network == self)
            .expect("every Network variant must have a descriptor")
    }
}

/// Errors returned by a future read-only adapter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AdapterError {
    NotImplemented,
    WrongNetwork,
    InvalidAddress,
    InvalidTransaction,
    UntrustedSource,
    InconsistentFinality,
    TransportUnavailable,
}

/// Minimal read-only boundary. Implementations must bind every response to
/// the expected network identity and document RPC/node trust assumptions.
pub trait ReadOnlyAdapter {
    fn network(&self) -> Network;

    /// Validate a native address for this exact network.
    fn validate_address(&self, address: &str) -> Result<(), AdapterError>;

    /// Return a transaction's inclusion/finality status only after validating
    /// the response against the adapter's documented trust model.
    fn transaction_status(&self, txid: &str) -> Result<TransactionStatus, AdapterError>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TransactionStatus {
    Unknown,
    Pending,
    Included {
        block_reference: String,
        confirmations: Option<u64>,
    },
    Finalized {
        block_reference: String,
    },
    ReorgedOut,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_supported_network_has_a_descriptor() {
        assert_eq!(NETWORKS.len(), 10);
        for descriptor in NETWORKS {
            assert_eq!(descriptor.network.descriptor(), &descriptor);
            assert!(!descriptor.read_only_adapter_implemented);
        }
    }

    #[test]
    fn evm_networks_have_distinct_chain_ids() {
        let ids = [
            Network::EthereumMainnet.descriptor().evm_chain_id,
            Network::BnbSmartChainMainnet.descriptor().evm_chain_id,
            Network::BaseMainnet.descriptor().evm_chain_id,
            Network::ArbitrumOne.descriptor().evm_chain_id,
            Network::PolygonPos.descriptor().evm_chain_id,
        ];
        for (index, id) in ids.iter().enumerate() {
            assert!(id.is_some());
            assert!(!ids[..index].contains(id));
        }
    }

    #[test]
    fn non_evm_networks_are_not_misclassified() {
        assert_eq!(
            Network::BitcoinMainnet.descriptor().family,
            ChainFamily::BitcoinUtxo
        );
        assert_eq!(
            Network::TronMainnet.descriptor().family,
            ChainFamily::TronAccount
        );
        assert_eq!(
            Network::SolanaMainnet.descriptor().family,
            ChainFamily::SolanaRuntime
        );
        assert_eq!(
            Network::SuiMainnet.descriptor().family,
            ChainFamily::SuiObject
        );
        assert_eq!(
            Network::AptosMainnet.descriptor().family,
            ChainFamily::AptosMove
        );
    }
}
