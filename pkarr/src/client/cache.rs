
use dyn_clone::DynClone;
use lru::LruCache;
use std::fmt::Debug;
use std::num::NonZeroUsize;
use std::sync::{Arc, RwLock};

use crate::SignedPacket;

pub type CacheKey = [u8; 20];

impl From<&crate::PublicKey> for CacheKey {
    fn from(public_key: &crate::PublicKey) -> CacheKey { panic!("STUB: not implemented") }
}

impl From<crate::PublicKey> for CacheKey {
    fn from(value: crate::PublicKey) -> Self { panic!("STUB: not implemented") }
}

pub trait Cache: Debug + Send + Sync + DynClone {
    
    fn capacity(&self) -> usize { panic!("STUB: not implemented") }
    
    fn len(&self) -> usize;
    
    fn is_empty(&self) -> bool { panic!("STUB: not implemented") }
    
    fn put(&self, key: &CacheKey, signed_packet: &SignedPacket);
    
    fn get(&self, key: &CacheKey) -> Option<SignedPacket>;
    
    fn get_read_only(&self, key: &CacheKey) -> Option<SignedPacket> { panic!("STUB: not implemented") }
}

dyn_clone::clone_trait_object!(Cache);

#[derive(Debug, Clone)]
pub struct InMemoryCache {
    inner: Arc<RwLock<LruCache<CacheKey, SignedPacket>>>,
}

impl InMemoryCache {
    
    pub fn new(capacity: NonZeroUsize) -> Self { panic!("STUB: not implemented") }
}

impl Cache for InMemoryCache {
    fn capacity(&self) -> usize { panic!("STUB: not implemented") }

    fn len(&self) -> usize { panic!("STUB: not implemented") }

    fn put(&self, key: &CacheKey, signed_packet: &SignedPacket) { panic!("STUB: not implemented") }

    fn get(&self, key: &CacheKey) -> Option<SignedPacket> { panic!("STUB: not implemented") }

    fn get_read_only(&self, key: &CacheKey) -> Option<SignedPacket> { panic!("STUB: not implemented") }
}
