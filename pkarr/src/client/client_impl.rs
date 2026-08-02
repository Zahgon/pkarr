use std::future::Future;
use std::num::NonZeroUsize;
use std::sync::Arc;

use crate::{
    Cache, CacheKey, ClientBuilder, InMemoryCache, PublicKey, ResolvePolicy, SignedPacket,
    StoredNodeCount,
};

use super::backend::{Backend, BackendResolvePolicy, CacheContext};
use super::builder::Config;
use super::errors::ResolveError;
use super::{BuildError, PublishError};

#[derive(Clone, Debug)]
pub struct Client {
    minimum_ttl: u32,
    maximum_ttl: u32,
    cache: Option<Arc<dyn Cache>>,
    backend: Arc<Backend>,
    #[cfg(feature = "endpoints")]
    pub(crate) max_recursion_depth: u8,
}

impl Client {
    
    pub fn builder() -> ClientBuilder { panic!("STUB: not implemented") }

    pub(crate) fn new(config: Config) -> Result<Self, BuildError> { panic!("STUB: not implemented") }

    pub async fn publish(&self, packet: &SignedPacket) -> Result<StoredNodeCount, PublishError> { panic!("STUB: not implemented") }

    async fn publish_inner(&self, packet: &SignedPacket) -> Result<StoredNodeCount, PublishError> { panic!("STUB: not implemented") }

    pub async fn resolve(
        &self,
        key: &PublicKey,
        policy: ResolvePolicy,
    ) -> Result<SignedPacket, ResolveError> { panic!("STUB: not implemented") }

    async fn resolve_inner(
        &self,
        key: &PublicKey,
        policy: ResolvePolicy,
    ) -> Result<SignedPacket, ResolveError> { panic!("STUB: not implemented") }

    async fn resolve_cache_only(&self, key: &PublicKey) -> Result<SignedPacket, ResolveError> { panic!("STUB: not implemented") }

    async fn resolve_cache_first(&self, key: &PublicKey) -> Result<SignedPacket, ResolveError> { panic!("STUB: not implemented") }

    fn get_cached(&self, key: &PublicKey) -> Option<SignedPacket> { panic!("STUB: not implemented") }

    fn update_cache_if_needed(&self, packet: &SignedPacket) { panic!("STUB: not implemented") }

    #[cfg(test)]
    pub(crate) fn cache(&self) -> Option<&dyn Cache> {
        self.cache.as_deref()
    }
}

fn validate_cached_publish(
    packet: &SignedPacket,
    cached: &SignedPacket,
) -> Result<(), PublishError> { panic!("STUB: not implemented") }

fn build_cache(cache_size: usize, cache: Option<Arc<dyn Cache>>) -> Option<Arc<dyn Cache>> { panic!("STUB: not implemented") }

async fn async_compat_if_necessary<O>(fut: impl Future<Output = O>) -> O { panic!("STUB: not implemented") }

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug)]
    struct ReadableZeroCapacityCache(SignedPacket);

    impl Cache for ReadableZeroCapacityCache {
        fn len(&self) -> usize {
            1
        }

        fn put(&self, _key: &CacheKey, _signed_packet: &SignedPacket) {}

        fn get(&self, _key: &CacheKey) -> Option<SignedPacket> {
            Some(self.0.clone())
        }
    }

    #[test]
    fn build_cache_disables_readable_custom_cache_with_zero_capacity() {
        let packet = SignedPacket::builder()
            .sign(&crate::Keypair::random())
            .unwrap();
        let key = packet.public_key().into();
        let cache: Arc<dyn Cache> = Arc::new(ReadableZeroCapacityCache(packet));

        assert!(cache.get(&key).is_some());
        assert!(build_cache(crate::DEFAULT_CACHE_SIZE, Some(cache)).is_none());
    }
}
