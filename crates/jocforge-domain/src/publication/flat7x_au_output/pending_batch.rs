// pattern: Functional Core
//! An unpublished batch of validated pairs. Its tentative owner stays private until readback.

use super::{
    Flat7xAuAppendProposal, Flat7xAuAttemptRetirement, Flat7xAuOutputOwner,
    Flat7xAuSourceReceiptInput,
};
use crate::profile::Flat7xAuByteSequenceCandidate;
use sha2::{Digest, Sha256};

pub const MAX_PENDING_PAIRS: usize = 256;

#[derive(Debug)]
pub enum Flat7xBatchError {
    Full,
    Rejected(Flat7xAuAttemptRetirement),
    InvalidReadback,
}

/// Only validated proposals can enter the batch. A failed transition consumes the attempt.
#[must_use]
pub struct PendingFlat7xBatch {
    start: u64,
    units: usize,
    bytes: Vec<u8>,
    tentative: Flat7xAuOutputOwner,
}

impl PendingFlat7xBatch {
    pub fn start(first: Flat7xAuAppendProposal<'_>) -> Self {
        let start = first.ledger_entry.offset();
        let mut bytes = Vec::with_capacity(first.bytes().len() * MAX_PENDING_PAIRS);
        bytes.extend_from_slice(first.bytes());
        Self {
            start,
            units: 1,
            bytes,
            tentative: first.after_owner,
        }
    }

    pub fn stage(
        mut self,
        sequence: Flat7xAuByteSequenceCandidate,
        receipts: Flat7xAuSourceReceiptInput<'_>,
    ) -> Result<Self, Flat7xBatchError> {
        if self.units == MAX_PENDING_PAIRS {
            return Err(Flat7xBatchError::Full);
        }
        let next = self
            .tentative
            .stage_next_access_unit(sequence, receipts)
            .map_err(Flat7xBatchError::Rejected)?;
        self.bytes.extend_from_slice(next.bytes());
        self.tentative = next.after_owner;
        self.units += 1;
        Ok(self)
    }

    pub const fn units(&self) -> usize {
        self.units
    }

    pub const fn offset(&self) -> u64 {
        self.start
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Releases the new owner only once the full readback matches every ledger entry.
    ///
    /// # Safety
    /// The trusted file adapter must have synced the complete batch at this exact offset
    /// and read it back from the same attempt file. This verifies the data, not the IO effects.
    #[allow(unsafe_code)]
    pub unsafe fn accept_durable_readback(
        self,
        readback: &[u8],
    ) -> Result<Flat7xAuOutputOwner, Flat7xBatchError> {
        let ledger = self.tentative.ledger();
        let entries = &ledger[ledger.len() - self.units..];
        let width = self.bytes.len() / self.units;
        if readback != self.bytes
            || entries
                .iter()
                .zip(readback.chunks_exact(width))
                .any(|(entry, pair)| {
                    let digest: [u8; 32] = Sha256::digest(pair).into();
                    &digest != entry.au_sha256()
                })
        {
            return Err(Flat7xBatchError::InvalidReadback);
        }
        Ok(self.tentative)
    }
}
