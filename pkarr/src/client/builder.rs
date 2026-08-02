#[cfg(dht)]
use std::net::{SocketAddr, SocketAddrV4, ToSocketAddrs};
use std::{sync::Arc, time::Duration};

#[cfg(feature = "relays")]
use url::Url;

use crate::{Cache, DEFAULT_CACHE_SIZE, DEFAULT_MAXIMUM_TTL, DEFAULT_MINIMUM_TTL};

use crate::{errors::BuildError, Client};

#[cfg(feature = "endpoints")]
pub const DEFAULT_MAX_RECURSION_DEPTH: u8 = 7;

pub const DEFAULT_REQUEST_TIMEOUT: Duration = Duration::from_secs(2);

#[derive(Clone)]
pub(crate) struct Config {
    
    pub cache_size: usize,
    
    pub minimum_ttl: u32,
    
    pub maximum_ttl: u32,
    
    pub cache: Option<Arc<dyn Cache>>,

    #[cfg(dht)]
    pub dht: Option<mainline::Config>,
    
    #[cfg(dht)]
    pub dht_report_policy: crate::dht::ReportPolicy,

    #[cfg(relays)]
    pub relays: Option<Vec<Url>>,
    
    #[cfg(relays)]
    pub reqwest_client: Option<reqwest::Client>,

    pub request_timeout: Duration,

    #[cfg(feature = "endpoints")]
    pub max_recursion_depth: u8,
}

impl Default for Config {
    fn default() -> Self { panic!("STUB: not implemented") }
}

impl std::fmt::Debug for Config {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { panic!("STUB: not implemented") }
}

#[derive(Debug, Default, Clone)]
pub struct ClientBuilder(Config);

impl ClientBuilder {
    
    pub fn no_default_network(&mut self) -> &mut Self { panic!("STUB: not implemented") }

    pub fn no_dht(&mut self) -> &mut Self { panic!("STUB: not implemented") }

    #[cfg(dht)]
    
    pub fn dht<F>(&mut self, f: F) -> &mut Self
    where
        F: FnOnce(&mut mainline::Config) -> &mut mainline::Config,
    { panic!("STUB: not implemented") }

    #[cfg(dht)]
    pub fn dht_report_policy(&mut self, policy: crate::dht::ReportPolicy) -> &mut Self { panic!("STUB: not implemented") }

    #[cfg(dht)]
    pub fn bootstrap<T: ToSocketAddrs>(&mut self, bootstrap: &[T]) -> &mut Self { panic!("STUB: not implemented") }

    #[cfg(dht)]
    
    pub fn extra_bootstrap<T: ToSocketAddrs>(&mut self, bootstrap: &[T]) -> &mut Self { panic!("STUB: not implemented") }

    pub fn no_relays(&mut self) -> &mut Self { panic!("STUB: not implemented") }

    #[cfg(feature = "relays")]
    pub fn relays<T: reqwest::IntoUrl + Clone>(
        &mut self,
        relays: &[T],
    ) -> Result<&mut Self, InvalidRelayUrl> { panic!("STUB: not implemented") }

    #[cfg(feature = "relays")]
    
    pub fn extra_relays<T: reqwest::IntoUrl + Clone>(
        &mut self,
        relays: &[T],
    ) -> Result<&mut Self, InvalidRelayUrl> { panic!("STUB: not implemented") }

    pub fn cache_size(&mut self, cache_size: usize) -> &mut Self { panic!("STUB: not implemented") }

    pub fn minimum_ttl(&mut self, ttl: u32) -> &mut Self { panic!("STUB: not implemented") }

    pub fn maximum_ttl(&mut self, ttl: u32) -> &mut Self { panic!("STUB: not implemented") }

    pub fn cache(&mut self, cache: Arc<dyn Cache>) -> &mut Self { panic!("STUB: not implemented") }

    #[cfg(relays)]
    pub fn reqwest_client(&mut self, client: reqwest::Client) -> &mut Self { panic!("STUB: not implemented") }

    pub fn request_timeout(&mut self, timeout: Duration) -> &mut Self { panic!("STUB: not implemented") }

    #[cfg(feature = "endpoints")]
    
    pub fn max_recursion_depth(&mut self, max_recursion_depth: u8) -> &mut Self { panic!("STUB: not implemented") }

    pub fn build(&self) -> Result<Client, BuildError> { panic!("STUB: not implemented") }
}

#[cfg(dht)]
fn make_dht_config(request_timeout: Duration) -> mainline::Config { panic!("STUB: not implemented") }

#[cfg(dht)]
fn to_socket_address_v4<T: ToSocketAddrs>(bootstrap: &[T]) -> Vec<SocketAddrV4> { panic!("STUB: not implemented") }

#[cfg(relays)]
fn into_urls<T: reqwest::IntoUrl + Clone>(relays: &[T]) -> Result<Vec<Url>, InvalidRelayUrl> { panic!("STUB: not implemented") }

#[cfg(relays)]
#[derive(thiserror::Error, Debug)]

pub enum InvalidRelayUrl {
    #[error("Failed to parse into a Url: {0}")]
    
    Parse(reqwest::Error),

    #[error("Relays Urls should have `http` or `https`: {0}")]
    
    NotHttp(String),
}

#[cfg(all(test, dht))]
mod tests {
    use super::*;

    #[test]
    fn default_dht_timeout_matches_client_timeout() {
        let config = Config::default();
        let dht_config = config
            .dht
            .as_ref()
            .expect("dht should be enabled by default");

        assert_eq!(config.request_timeout, DEFAULT_REQUEST_TIMEOUT);
        assert_eq!(dht_config.request_timeout, DEFAULT_REQUEST_TIMEOUT);
    }

    #[test]
    fn recreated_dht_config_uses_current_client_timeout() {
        let timeout = Duration::from_secs(5);
        let mut builder = Client::builder();

        builder
            .request_timeout(timeout)
            .no_dht()
            .dht(|config| config);

        let dht_config = builder
            .0
            .dht
            .as_ref()
            .expect("dht config should be recreated");

        assert_eq!(dht_config.request_timeout, timeout);
    }

    #[test]
    fn default_dht_report_policy_is_mainnet() {
        let config = Config::default();

        assert_eq!(
            config.dht_report_policy,
            crate::dht::ReportPolicy::mainnet()
        );
    }

    #[test]
    fn custom_dht_report_policy_is_stored() {
        let mut builder = Client::builder();
        builder.dht_report_policy(crate::dht::ReportPolicy::testnet());

        assert_eq!(
            builder.0.dht_report_policy,
            crate::dht::ReportPolicy::testnet()
        );
    }
}

#[cfg(all(test, relays))]
mod relay_tests {
    use super::*;

    #[test]
    fn custom_reqwest_client_is_stored() {
        let mut builder = Client::builder();
        builder.reqwest_client(reqwest::Client::new());

        assert!(builder.0.reqwest_client.is_some());
    }
}
