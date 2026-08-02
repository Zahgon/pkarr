
use bytes::Bytes;
use ntimestamp::Timestamp;
use reqwest::{header, Client, Response, StatusCode};
use std::time::Duration;
use url::Url;

use crate::{
    PublicKey, ResolvePolicy, SignedPacket, StoredNodeCount, PKARR_DHT_STORED_NODES,
    PKARR_INVALID_SIGNED_PACKET_SEQ,
};

const MEMENTO_DATETIME: &str = "memento-datetime";
const CACHE_BYPASS: &str = "no-cache, no-store, must-revalidate";

macro_rules! debug {
    ($($arg:tt)*) => {
        #[cfg(target_arch = "wasm32")]
        log::debug!($($arg)*);
        #[cfg(not(target_arch = "wasm32"))]
        tracing::debug!($($arg)*);
    };
}

#[derive(Clone, Debug)]
pub struct RelayClient {
    base_url: Url,
    client: Client,
    timeout: Duration,
}

impl RelayClient {
    
    pub fn new(base_url: Url, client: Client, timeout: Duration) -> Result<Self, RelayError> { panic!("STUB: not implemented") }

    pub fn base_url(&self) -> &Url { panic!("STUB: not implemented") }

    pub async fn publish(&self, packet: &SignedPacket) -> Result<StoredNodeCount, RelayError> { panic!("STUB: not implemented") }

    pub async fn resolve(
        &self,
        key: &PublicKey,
        policy: ResolvePolicy,
        newer_than: Option<Timestamp>,
    ) -> Result<SignedPacket, RelayError> { panic!("STUB: not implemented") }

    async fn send_resolve_request(
        &self,
        url: &Url,
        bypass_cache: bool,
        newer_than: Option<Timestamp>,
    ) -> Result<Response, RelayError> { panic!("STUB: not implemented") }

    fn build_url(&self, public_key: &PublicKey, policy: Option<ResolvePolicy>) -> Url { panic!("STUB: not implemented") }
}

#[derive(thiserror::Error, Debug)]
pub enum RelayError {
    
    #[error("failed to build relay client: {0}")]
    Build(String),

    #[error("relay request timed out")]
    Timeout,

    #[error("relay request failed: {0}")]
    Request(reqwest::Error),

    #[error("relay response body is larger than {limit} bytes")]
    BodyTooLarge {
        
        limit: usize,
    },

    #[error("relay returned an invalid signed packet: {0}")]
    InvalidSignedPacket(crate::errors::SignedPacketVerifyError),

    #[error("relay returned a malformed Pkarr-Invalid-Signed-Packet-Seq header")]
    InvalidSignedPacketSeqHeader,

    #[error("relay returned a malformed Pkarr-Dht-Stored-Nodes header")]
    InvalidDhtStoredNodesHeader,

    #[error("relay request contained an invalid header: {0}")]
    InvalidHeader(header::InvalidHeaderValue),

    #[error("relay returned bad request")]
    BadRequest,

    #[error("relay has a more recent signed packet")]
    NotMostRecent,

    #[error("relay DHT query is unavailable")]
    DhtUnavailable,

    #[error("relay returned unexpected status code {0}")]
    UnexpectedStatus(StatusCode),

    #[error(
        "relay reported a newer DHT mutable item at seq {seq} that is not a valid signed packet"
    )]
    InvalidSignedPacketSeq {
        
        seq: i64,
    },

    #[error("relay found no signed packet")]
    NotFound,
}

impl RelayError {
    fn from_reqwest(error: reqwest::Error) -> Self { panic!("STUB: not implemented") }

    fn from_status(status: StatusCode) -> Self { panic!("STUB: not implemented") }
}

fn extract_memento_datetime(response: &Response) -> Option<Timestamp> { panic!("STUB: not implemented") }

fn extract_invalid_signed_packet_seq(response: &Response) -> Result<Option<i64>, RelayError> { panic!("STUB: not implemented") }

fn extract_dht_stored_nodes(response: &Response) -> Result<StoredNodeCount, RelayError> { panic!("STUB: not implemented") }

fn invalid_seq_is_not_newer_than_request(seq: i64, newer_than: Option<&Timestamp>) -> bool { panic!("STUB: not implemented") }

fn should_retry_with_cache_bypass(
    response: &Response,
    if_modified_since: Option<&Timestamp>,
) -> bool { panic!("STUB: not implemented") }

#[cfg(not(target_arch = "wasm32"))]
async fn read_body_with_limit(mut response: Response, limit: usize) -> Result<Bytes, RelayError> { panic!("STUB: not implemented") }

#[cfg(target_arch = "wasm32")]
async fn read_body_with_limit(response: Response, limit: usize) -> Result<Bytes, RelayError> { panic!("STUB: not implemented") }

fn reject_known_too_large(content_length: Option<u64>, limit: usize) -> Result<(), RelayError> { panic!("STUB: not implemented") }

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use std::sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    };
    use std::time::Duration;

    use axum::{
        http::{HeaderMap, StatusCode as HttpStatusCode},
        routing::{get, put},
        Router,
    };
    use ntimestamp::Timestamp;
    use rstest::rstest;
    use tokio::net::TcpListener;
    use url::Url;

    use super::*;
    use crate::Keypair;

    const TIMEOUT: Duration = Duration::from_secs(1);

    fn test_client(base_url: Url) -> RelayClient {
        let client = Client::builder().build().unwrap();
        RelayClient::new(base_url, client, TIMEOUT).unwrap()
    }

    #[test]
    fn relay_503_status_maps_to_dht_unavailable() {
        assert!(matches!(
            RelayError::from_status(StatusCode::SERVICE_UNAVAILABLE),
            RelayError::DhtUnavailable
        ));
    }

    #[tokio::test]
    async fn publish_returns_dht_stored_nodes() {
        let keypair = Keypair::random();
        let signed_packet = SignedPacket::builder().sign(&keypair).unwrap();
        let app = Router::new().route(
            &format!("/{}", keypair.public_key()),
            put(|| async { (HttpStatusCode::NO_CONTENT, [(PKARR_DHT_STORED_NODES, "7")]) }),
        );
        let client = test_client(serve(app).await);

        let stored_on = client.publish(&signed_packet).await.unwrap();

        assert_eq!(stored_on, 7);
    }

    #[tokio::test]
    async fn publish_rejects_malformed_dht_stored_nodes_header() {
        let keypair = Keypair::random();
        let signed_packet = SignedPacket::builder().sign(&keypair).unwrap();
        let app = Router::new().route(
            &format!("/{}", keypair.public_key()),
            put(|| async {
                (
                    HttpStatusCode::NO_CONTENT,
                    [(PKARR_DHT_STORED_NODES, "not a count")],
                )
            }),
        );
        let client = test_client(serve(app).await);

        let error = client.publish(&signed_packet).await.unwrap_err();

        assert!(matches!(error, RelayError::InvalidDhtStoredNodesHeader));
    }

    #[tokio::test]
    async fn publish_defaults_missing_dht_stored_nodes_header_to_one() {
        let keypair = Keypair::random();
        let signed_packet = SignedPacket::builder().sign(&keypair).unwrap();
        let app = Router::new().route(
            &format!("/{}", keypair.public_key()),
            put(|| async { HttpStatusCode::NO_CONTENT }),
        );
        let client = test_client(serve(app).await);

        let stored_on = client.publish(&signed_packet).await.unwrap();

        assert_eq!(stored_on, 1);
    }

    #[tokio::test]
    async fn resolve_maps_503_to_dht_unavailable() {
        assert!(matches!(
            resolve_error_for_status(HttpStatusCode::SERVICE_UNAVAILABLE).await,
            RelayError::DhtUnavailable
        ));
    }

    #[tokio::test]
    async fn resolve_returns_not_found_on_not_found() {
        let keypair = Keypair::random();
        let app = Router::new().route(
            &format!("/{}", keypair.public_key()),
            get(|| async { HttpStatusCode::NOT_FOUND }),
        );
        let client = test_client(serve(app).await);

        let error = client
            .resolve(&keypair.public_key(), ResolvePolicy::CacheOnly, None)
            .await
            .unwrap_err();

        assert!(matches!(error, RelayError::NotFound));
    }

    #[tokio::test]
    async fn resolve_returns_invalid_signed_packet_seq_on_not_found() {
        let keypair = Keypair::random();
        let app = Router::new().route(
            &format!("/{}", keypair.public_key()),
            get(|| async {
                (
                    HttpStatusCode::NOT_FOUND,
                    [(PKARR_INVALID_SIGNED_PACKET_SEQ, "42")],
                )
            }),
        );
        let client = test_client(serve(app).await);

        let error = client
            .resolve(&keypair.public_key(), ResolvePolicy::CacheOnly, None)
            .await
            .unwrap_err();

        assert!(matches!(
            error,
            RelayError::InvalidSignedPacketSeq { seq: 42 }
        ));
    }

    #[tokio::test]
    async fn resolve_maps_invalid_signed_packet_seq_at_request_bound_to_not_found() {
        let keypair = Keypair::random();
        let app = Router::new().route(
            &format!("/{}", keypair.public_key()),
            get(|| async {
                (
                    HttpStatusCode::NOT_FOUND,
                    [(PKARR_INVALID_SIGNED_PACKET_SEQ, "41")],
                )
            }),
        );
        let client = test_client(serve(app).await);

        let error = client
            .resolve(
                &keypair.public_key(),
                ResolvePolicy::CacheFirst,
                Some(Timestamp::from(41)),
            )
            .await
            .unwrap_err();

        assert!(matches!(error, RelayError::NotFound));
    }

    #[tokio::test]
    async fn resolve_reports_invalid_signed_packet_seq_newer_than_request_bound() {
        let keypair = Keypair::random();
        let app = Router::new().route(
            &format!("/{}", keypair.public_key()),
            get(|| async {
                (
                    HttpStatusCode::NOT_FOUND,
                    [(PKARR_INVALID_SIGNED_PACKET_SEQ, "43")],
                )
            }),
        );
        let client = test_client(serve(app).await);

        let error = client
            .resolve(
                &keypair.public_key(),
                ResolvePolicy::CacheFirst,
                Some(Timestamp::from(41)),
            )
            .await
            .unwrap_err();

        assert!(matches!(
            error,
            RelayError::InvalidSignedPacketSeq { seq: 43 }
        ));
    }

    #[tokio::test]
    async fn resolve_rejects_malformed_invalid_signed_packet_seq_header() {
        let keypair = Keypair::random();
        let app = Router::new().route(
            &format!("/{}", keypair.public_key()),
            get(|| async {
                (
                    HttpStatusCode::NOT_FOUND,
                    [(PKARR_INVALID_SIGNED_PACKET_SEQ, "not a seq")],
                )
            }),
        );
        let client = test_client(serve(app).await);

        let error = client
            .resolve(&keypair.public_key(), ResolvePolicy::CacheOnly, None)
            .await
            .unwrap_err();

        assert!(matches!(error, RelayError::InvalidSignedPacketSeqHeader));
    }

    #[tokio::test]
    async fn resolve_returns_not_found_on_not_modified() {
        let keypair = Keypair::random();
        let app = Router::new().route(
            &format!("/{}", keypair.public_key()),
            get(|| async { HttpStatusCode::NOT_MODIFIED }),
        );
        let client = test_client(serve(app).await);

        let error = client
            .resolve(
                &keypair.public_key(),
                ResolvePolicy::CacheOnly,
                Some(Timestamp::now()),
            )
            .await
            .unwrap_err();

        assert!(matches!(error, RelayError::NotFound));
    }

    #[tokio::test]
    async fn network_only_resolve_bypasses_http_cache() {
        let keypair = Keypair::random();
        let signed_packet = SignedPacket::builder().sign(&keypair).unwrap();
        let app = Router::new().route(
            &format!("/{}", keypair.public_key()),
            get({
                let payload = signed_packet.to_relay_payload();

                move |headers: HeaderMap| {
                    let payload = payload.clone();

                    async move {
                        match headers
                            .get(header::CACHE_CONTROL)
                            .and_then(|value| value.to_str().ok())
                        {
                            Some(CACHE_BYPASS) => (HttpStatusCode::OK, payload),
                            _ => (HttpStatusCode::BAD_REQUEST, Bytes::new()),
                        }
                    }
                }
            }),
        );
        let client = test_client(serve(app).await);

        let resolved = client
            .resolve(&keypair.public_key(), ResolvePolicy::NetworkOnly, None)
            .await
            .unwrap();

        assert_eq!(resolved.as_bytes(), signed_packet.as_bytes());
    }

    #[tokio::test]
    async fn resolve_retries_unexpected_not_modified_with_cache_bypass() {
        let keypair = Keypair::random();
        let signed_packet = SignedPacket::builder().sign(&keypair).unwrap();
        let app = Router::new().route(
            &format!("/{}", keypair.public_key()),
            get({
                let payload = signed_packet.to_relay_payload();

                move |headers: HeaderMap| {
                    let payload = payload.clone();

                    async move {
                        match headers
                            .get(header::CACHE_CONTROL)
                            .and_then(|v| v.to_str().ok())
                        {
                            Some(CACHE_BYPASS) => (HttpStatusCode::OK, payload),
                            _ => (HttpStatusCode::NOT_MODIFIED, Bytes::new()),
                        }
                    }
                }
            }),
        );
        let client = test_client(serve(app).await);

        let resolved = client
            .resolve(&keypair.public_key(), ResolvePolicy::CacheOnly, None)
            .await
            .unwrap();

        assert_eq!(resolved.as_bytes(), signed_packet.as_bytes());
    }

    #[rstest]
    #[case::nonzero(Timestamp::from(42))]
    #[case::zero(Timestamp::from(0))]
    #[tokio::test]
    async fn resolve_sends_if_modified_since(#[case] newer_than: Timestamp) {
        let keypair = Keypair::random();
        let signed_packet = SignedPacket::builder().sign(&keypair).unwrap();
        let expected_header = newer_than.format_http_date();
        let seen_header = Arc::new(Mutex::new(None));
        let app = Router::new().route(
            &format!("/{}", keypair.public_key()),
            get({
                let payload = signed_packet.to_relay_payload();
                let seen_header = seen_header.clone();

                move |headers: HeaderMap| {
                    let payload = payload.clone();
                    let seen_header = seen_header.clone();

                    async move {
                        let if_modified_since = headers
                            .get(header::IF_MODIFIED_SINCE)
                            .and_then(|value| value.to_str().ok())
                            .map(ToOwned::to_owned);
                        *seen_header.lock().unwrap() = if_modified_since;

                        payload
                    }
                }
            }),
        );
        let client = test_client(serve(app).await);

        let resolved = client
            .resolve(
                &keypair.public_key(),
                ResolvePolicy::CacheFirst,
                Some(newer_than),
            )
            .await
            .unwrap();

        assert_eq!(resolved.as_bytes(), signed_packet.as_bytes());
        assert_eq!(
            seen_header.lock().unwrap().as_deref(),
            Some(expected_header.as_str())
        );
    }

    #[tokio::test]
    async fn resolve_retries_empty_success_with_cache_bypass() {
        let keypair = Keypair::random();
        let signed_packet = SignedPacket::builder().sign(&keypair).unwrap();
        let app = Router::new().route(
            &format!("/{}", keypair.public_key()),
            get({
                let payload = signed_packet.to_relay_payload();

                move |headers: HeaderMap| {
                    let payload = payload.clone();

                    async move {
                        match headers
                            .get(header::CACHE_CONTROL)
                            .and_then(|v| v.to_str().ok())
                        {
                            Some(CACHE_BYPASS) => payload,
                            _ => Bytes::new(),
                        }
                    }
                }
            }),
        );
        let client = test_client(serve(app).await);

        let resolved = client
            .resolve(&keypair.public_key(), ResolvePolicy::CacheOnly, None)
            .await
            .unwrap();

        assert_eq!(resolved.as_bytes(), signed_packet.as_bytes());
    }

    #[tokio::test]
    async fn resolve_rejects_response_body_larger_than_signed_packet_limit() {
        let keypair = Keypair::random();
        let app = Router::new().route(
            &format!("/{}", keypair.public_key()),
            get(|| async { vec![0; SignedPacket::MAX_BYTES as usize + 1] }),
        );
        let client = test_client(serve(app).await);

        let error = client
            .resolve(&keypair.public_key(), ResolvePolicy::CacheOnly, None)
            .await
            .unwrap_err();

        assert!(matches!(error, RelayError::BodyTooLarge { .. }));
    }

    #[test]
    fn rejects_known_too_large_content_length_before_buffering() {
        assert!(reject_known_too_large(Some(101), 100).is_err());
        assert!(reject_known_too_large(Some(100), 100).is_ok());
        assert!(reject_known_too_large(None, 100).is_ok());
    }

    #[tokio::test]
    async fn resolve_rejects_invalid_signed_packet_payload() {
        let keypair = Keypair::random();
        let app = Router::new().route(
            &format!("/{}", keypair.public_key()),
            get(|| async { vec![0; 1] }),
        );
        let client = test_client(serve(app).await);

        let error = client
            .resolve(&keypair.public_key(), ResolvePolicy::CacheOnly, None)
            .await
            .unwrap_err();

        assert!(matches!(error, RelayError::InvalidSignedPacket(_)));
    }

    #[tokio::test]
    async fn resolve_sets_last_seen_from_memento_datetime() {
        let keypair = Keypair::random();
        let signed_packet = SignedPacket::builder().sign(&keypair).unwrap();
        let last_seen = Timestamp::parse_http_date("Sun, 06 Nov 1994 08:49:37 GMT").unwrap();

        let app = Router::new().route(
            &format!("/{}", keypair.public_key()),
            get({
                let payload = signed_packet.to_relay_payload();
                let last_seen = last_seen.format_http_date();

                move || {
                    let payload = payload.clone();
                    let last_seen = last_seen.clone();

                    async move { ([(MEMENTO_DATETIME, last_seen)], payload) }
                }
            }),
        );

        let base_url = serve(app).await;

        let client = test_client(base_url);
        let resolved = client
            .resolve(&keypair.public_key(), ResolvePolicy::CacheOnly, None)
            .await
            .unwrap();

        assert_eq!(resolved.as_bytes(), signed_packet.as_bytes());
        assert_eq!(resolved.last_seen(), &last_seen);
    }

    #[tokio::test]
    async fn resolve_ignores_invalid_memento_datetime() {
        let keypair = Keypair::random();
        let signed_packet = SignedPacket::builder().sign(&keypair).unwrap();
        let app = Router::new().route(
            &format!("/{}", keypair.public_key()),
            get({
                let payload = signed_packet.to_relay_payload();

                move || {
                    let payload = payload.clone();

                    async move { ([(MEMENTO_DATETIME, "not an http date")], payload) }
                }
            }),
        );
        let client = test_client(serve(app).await);

        let resolved = client
            .resolve(&keypair.public_key(), ResolvePolicy::CacheOnly, None)
            .await
            .unwrap();

        assert_eq!(resolved.as_bytes(), signed_packet.as_bytes());
        assert_ne!(
            resolved.last_seen(),
            &Timestamp::parse_http_date("Sun, 06 Nov 1994 08:49:37 GMT").unwrap()
        );
    }

    #[tokio::test]
    async fn resolve_ignores_future_memento_datetime() {
        let keypair = Keypair::random();
        let signed_packet = SignedPacket::builder().sign(&keypair).unwrap();
        let future_last_seen = Timestamp::now() + 60_000_000;

        let app = Router::new().route(
            &format!("/{}", keypair.public_key()),
            get({
                let payload = signed_packet.to_relay_payload();
                let future_last_seen = future_last_seen.format_http_date();

                move || {
                    let payload = payload.clone();
                    let future_last_seen = future_last_seen.clone();

                    async move { ([(MEMENTO_DATETIME, future_last_seen)], payload) }
                }
            }),
        );
        let client = test_client(serve(app).await);

        let resolved = client
            .resolve(&keypair.public_key(), ResolvePolicy::CacheOnly, None)
            .await
            .unwrap();

        assert_eq!(resolved.as_bytes(), signed_packet.as_bytes());
        assert!(resolved.last_seen() <= &Timestamp::now());
    }

    #[tokio::test]
    async fn resolve_succeeds_without_memento_datetime() {
        let keypair = Keypair::random();
        let signed_packet = SignedPacket::builder().sign(&keypair).unwrap();
        let app = Router::new().route(
            &format!("/{}", keypair.public_key()),
            get({
                let payload = signed_packet.to_relay_payload();

                move || {
                    let payload = payload.clone();

                    async move { payload }
                }
            }),
        );
        let client = test_client(serve(app).await);

        let resolved = client
            .resolve(&keypair.public_key(), ResolvePolicy::CacheOnly, None)
            .await
            .unwrap();

        assert_eq!(resolved.as_bytes(), signed_packet.as_bytes());
    }

    #[tokio::test]
    async fn resolve_rejects_packet_with_same_timestamp_as_newer_than() {
        let keypair = Keypair::random();
        let signed_packet = SignedPacket::builder()
            .timestamp(Timestamp::from(42))
            .sign(&keypair)
            .unwrap();
        let app = Router::new().route(
            &format!("/{}", keypair.public_key()),
            get({
                let payload = signed_packet.to_relay_payload();

                move || {
                    let payload = payload.clone();

                    async move { payload }
                }
            }),
        );
        let client = test_client(serve(app).await);

        let error = client
            .resolve(
                &keypair.public_key(),
                ResolvePolicy::CacheFirst,
                Some(signed_packet.timestamp()),
            )
            .await
            .unwrap_err();

        assert!(matches!(error, RelayError::NotFound));
    }

    #[tokio::test]
    async fn client_works_with_https() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let https_url = format!("https://{}", listener.local_addr().unwrap())
            .parse()
            .unwrap();
        let reached_listener = Arc::new(AtomicBool::new(false));

        tokio::spawn({
            let reached_listener = reached_listener.clone();
            async move {
                if listener.accept().await.is_ok() {
                    reached_listener.store(true, Ordering::SeqCst);
                }
            }
        });

        let client = test_client(https_url);
        let keypair = Keypair::random();
        let err = client
            .resolve(&keypair.public_key(), ResolvePolicy::CacheOnly, None)
            .await
            .unwrap_err();
        assert!(
            reached_listener.load(Ordering::SeqCst),
            "HTTPS request never reached the TCP listener, got {err:?}"
        );
    }

    async fn resolve_error_for_status(status: HttpStatusCode) -> RelayError {
        let keypair = Keypair::random();
        let app = Router::new().route(
            &format!("/{}", keypair.public_key()),
            get(move || async move { status }),
        );
        let client = test_client(serve(app).await);

        client
            .resolve(&keypair.public_key(), ResolvePolicy::CacheOnly, None)
            .await
            .unwrap_err()
    }

    async fn serve(app: Router) -> Url {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base_url = format!("http://{}", listener.local_addr().unwrap())
            .parse()
            .unwrap();

        tokio::spawn(async move {
            axum::serve(listener, app).await.unwrap();
        });

        base_url
    }
}
