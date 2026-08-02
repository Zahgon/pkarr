use std::time::Duration;

use futures_buffered::FuturesUnorderedBounded;
use futures_lite::StreamExt;
use ntimestamp::Timestamp;
use url::Url;

use super::publish_result_accumulator::PublishResultAccumulator;
use super::resolve_result_accumulator::ResolveResultAccumulator;
use super::{BackendResolvePolicy, CacheContext};
use crate::client::{PublishError, ResolveError};
use crate::relay_client::{RelayClient, RelayError};
use crate::{PublicKey, ResolvePolicy, SignedPacket, StoredNodeCount};

#[derive(Clone, Debug)]
pub(in crate::client) struct RelayBackend {
    relays: Vec<RelayClient>,
}

struct RelayResolveOptions<'a> {
    relay_policy: ResolvePolicy,
    cache_context: Option<CacheContext<'a>>,
    request_lower_bound: Option<Timestamp>,
    complete_on_first_acceptable: bool,
}

impl<'a> From<BackendResolvePolicy<'a>> for RelayResolveOptions<'a> {
    fn from(policy: BackendResolvePolicy<'a>) -> Self { panic!("STUB: not implemented") }
}

impl RelayBackend {
    pub(super) fn new(
        relays: Vec<Url>,
        timeout: Duration,
        client: Option<reqwest::Client>,
    ) -> Result<Self, RelayError> { panic!("STUB: not implemented") }

    pub(super) async fn publish(
        &self,
        packet: &SignedPacket,
    ) -> Result<StoredNodeCount, PublishError> { panic!("STUB: not implemented") }

    pub(super) async fn resolve(
        &self,
        key: &PublicKey,
        policy: BackendResolvePolicy<'_>,
    ) -> Result<SignedPacket, ResolveError> { panic!("STUB: not implemented") }
}
