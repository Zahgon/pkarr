#[cfg(relays)]
use std::time::Duration;
#[cfg(relays)]
use url::Url;

use crate::client::{BuildError, PublishError, ResolveError};
#[cfg(dht)]
use crate::dht::{DhtClient, ReportPolicy};
use crate::{PublicKey, SignedPacket, StoredNodeCount};

#[cfg(all(dht, relays))]
use super::combined::CombinedBackend;
#[cfg(dht)]
use super::dht::DhtBackend;
#[cfg(relays)]
use super::relay::RelayBackend;
use super::BackendResolvePolicy;

#[derive(Debug)]
pub(in crate::client) enum Backend {
    #[cfg(relays)]
    Relay(RelayBackend),
    #[cfg(dht)]
    Dht(DhtBackend),
    #[cfg(all(dht, relays))]
    Combined(CombinedBackend),
}

impl Backend {
    #[cfg(relays)]
    pub(in crate::client) fn relay(
        relays: Vec<Url>,
        request_timeout: Duration,
        reqwest_client: Option<reqwest::Client>,
    ) -> Result<Self, BuildError> { panic!("STUB: not implemented") }

    #[cfg(dht)]
    pub(in crate::client) fn dht(
        config: mainline::Config,
        report_policy: ReportPolicy,
    ) -> Result<Self, BuildError> { panic!("STUB: not implemented") }

    pub(in crate::client) fn checked_combine(self, other: Self) -> Option<Self> { panic!("STUB: not implemented") }

    pub(in crate::client) async fn publish(
        &self,
        packet: &SignedPacket,
    ) -> Result<StoredNodeCount, PublishError> { panic!("STUB: not implemented") }

    pub(in crate::client) async fn resolve(
        &self,
        public_key: &PublicKey,
        policy: BackendResolvePolicy<'_>,
    ) -> Result<SignedPacket, ResolveError> { panic!("STUB: not implemented") }
}
