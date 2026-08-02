use super::CacheContext;

#[derive(Clone, Copy, Debug)]
pub(in crate::client) enum BackendResolvePolicy<'a> {
    
    CacheOnly,
    
    CacheFirst(CacheContext<'a>),
    
    NetworkOnly,
}
