
#![cfg_attr(not(test), warn(unused_crate_dependencies))]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![cfg_attr(not(test), deny(clippy::unwrap_used))]

#[cfg(client)]
mod client;
#[cfg(dht)]
pub mod dht;
#[cfg(client)]
pub mod extra;
#[cfg(relays)]
pub mod relay_client;
pub mod types;

pub const DEFAULT_MINIMUM_TTL: u32 = 300;

pub const DEFAULT_MAXIMUM_TTL: u32 = 24 * 60 * 60;

pub const DEFAULT_RELAYS: [&str; 2] = ["https://pkarr.pubky.app", "https://pkarr.pubky.org"];

pub const PKARR_INVALID_SIGNED_PACKET_SEQ: &str = "Pkarr-Invalid-Signed-Packet-Seq";

pub const PKARR_DHT_STORED_NODES: &str = "Pkarr-Dht-Stored-Nodes";
#[cfg(feature = "__client")]

pub const DEFAULT_CACHE_SIZE: usize = 1000;

#[cfg(client)]
pub use client::cache::{Cache, CacheKey, InMemoryCache};
#[cfg(client)]
pub use client::{builder::DEFAULT_REQUEST_TIMEOUT, Client, ClientBuilder};
pub use types::*;

#[cfg(dht)]
pub use mainline;
#[cfg(feature = "signed_packet")]
pub use ntimestamp::Timestamp;
#[cfg(feature = "signed_packet")]
pub use simple_dns as dns;

pub mod errors {
    
    pub use super::types::errors::*;

    #[cfg(relays)]
    pub use super::client::InvalidRelayUrl;
    #[cfg(client)]
    pub use super::client::{BuildError, PublishError, ResolveError};
}
