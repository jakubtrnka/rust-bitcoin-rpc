//! Request and response types for the fee-estimation RPCs.
//!
//! Transcribed from the `RPCResult` block of `estimatesmartfee` in
//! `src/rpc/fees.cpp` in Bitcoin Core v32.1. No response struct rejects
//! unknown fields, so a newer node adding a field does not break
//! deserialization.

use super::amount::FeeRate;

/// The `options` argument of `estimatesmartfee`.
///
/// Every field left `None` is omitted, so the node applies its default.
/// Bitcoin Core v32 added the argument: a node before v32 rejects any
/// `options` at all, even an empty one, so pass `None` instead of
/// `Some(&FeeEstimateOptions::default())` to stay compatible with them.
#[derive(Debug, Clone, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct FeeEstimateOptions {
    /// Which fee rate estimator to use: `"auto"` (the node's default, the
    /// lower of the block policy and mempool estimates), `"block_policy"` or
    /// `"mempool_policy"`. The node rejects any other value.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub fee_rate_estimator: Option<String>,
    /// `1` (the node's default) returns the fee rate or errors; `2` or more
    /// also returns [`FeeEstimate::mempool_health_statistics`].
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub verbosity: Option<u32>,
}

/// Result of `estimatesmartfee`.
///
/// When the node cannot produce an estimate, `feerate` is absent and
/// `errors` carries the reason instead.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct FeeEstimate {
    /// Estimated fee rate (only present if no errors were encountered).
    #[cfg_attr(feature = "serde", serde(default))]
    pub feerate: Option<FeeRate>,
    /// The fee rate estimator that produced the estimate, e.g.
    /// `"block_policy"` or `"mempool_policy"`. Only present for a
    /// successful estimate with the `"auto"` estimator.
    ///
    /// Absent from nodes before Bitcoin Core v32, so `None` there.
    #[cfg_attr(feature = "serde", serde(default))]
    pub estimator: Option<String>,
    /// Errors encountered during processing, if there are any.
    #[cfg_attr(feature = "serde", serde(default))]
    pub errors: Option<Vec<String>>,
    /// The confirmation target, in blocks, of the returned estimate.
    ///
    /// For the block policy estimator, the request target raised to at least
    /// 2 and capped at the highest target it can currently estimate for,
    /// which is lower than 2, down to 0, on a node with too little data. For
    /// the mempool estimator (Bitcoin Core v32 and later), always 2. Never
    /// negative.
    pub blocks: u64,
    /// Health statistics for the most recently mined blocks the mempool
    /// estimator tracks. Only present when
    /// [`FeeEstimateOptions::verbosity`] is 2 or more.
    ///
    /// Absent from nodes before Bitcoin Core v32, so `None` there.
    #[cfg_attr(feature = "serde", serde(default))]
    pub mempool_health_statistics: Option<Vec<MempoolHealthStatistic>>,
}

/// One block's entry in [`FeeEstimate::mempool_health_statistics`].
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MempoolHealthStatistic {
    /// The block height.
    pub block_height: u64,
    /// Total weight of the block's non-coinbase transactions.
    pub block_weight: u64,
    /// Total weight of the transactions removed from the mempool for this
    /// block.
    pub mempool_txs_weight: u64,
}
