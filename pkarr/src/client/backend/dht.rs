use crate::dht::{DhtClient, ReportPolicy, ResolveOutcome, ResolveReport, ResolveResponse};
use crate::{PublicKey, SignedPacket, StoredNodeCount};

use crate::client::{PublishError, ResolveError};

use super::{
    resolve_result_accumulator::ResolveResultAccumulator, BackendResolvePolicy, CacheContext,
};

#[derive(Debug)]
pub(in crate::client) struct DhtBackend {
    client: DhtClient,
    report_policy: ReportPolicy,
}

impl DhtBackend {
    pub(super) fn new(client: DhtClient, report_policy: ReportPolicy) -> Self { panic!("STUB: not implemented") }

    pub(super) async fn publish(
        &self,
        signed_packet: &SignedPacket,
    ) -> Result<StoredNodeCount, PublishError> { panic!("STUB: not implemented") }

    pub(super) async fn resolve(
        &self,
        public_key: &PublicKey,
        policy: BackendResolvePolicy<'_>,
    ) -> Result<SignedPacket, ResolveError> { panic!("STUB: not implemented") }

    async fn resolve_cache_first(
        &self,
        public_key: &PublicKey,
        cache_context: CacheContext<'_>,
    ) -> Result<SignedPacket, ResolveError> { panic!("STUB: not implemented") }

    async fn complete_resolve(
        &self,
        public_key: &PublicKey,
        response: ResolveResponse,
    ) -> ResolveOutcome { panic!("STUB: not implemented") }

    fn log_publish_warnings(&self, public_key: &PublicKey, stored_on: StoredNodeCount) { panic!("STUB: not implemented") }

    fn log_resolve_warnings(&self, public_key: &PublicKey, report: &ResolveReport) { panic!("STUB: not implemented") }
}
