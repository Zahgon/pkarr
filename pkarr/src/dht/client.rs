use ed25519_dalek::Signature;
use futures_lite::{Stream, StreamExt};
use mainline::{
    async_dht::{AsyncDht, GetMutableDetailed},
    Config, Dht, MutableItem,
};
use ntimestamp::Timestamp;

use crate::{PublicKey, SignedPacket, StoredNodeCount};

use super::{DhtInfo, PublishError, ResolveError, ResolveOutcome, ResolveReport, ResolveResponse};

#[derive(Clone, Debug)]
pub struct DhtClient {
    inner: AsyncDht,
}

impl DhtClient {
    
    pub fn build(config: Config) -> Result<Self, std::io::Error> { panic!("STUB: not implemented") }

    pub async fn publish(
        &self,
        signed_packet: &SignedPacket,
    ) -> Result<StoredNodeCount, PublishError> { panic!("STUB: not implemented") }

    pub fn resolve_stream(
        &self,
        public_key: &PublicKey,
        more_recent_than: Option<Timestamp>,
    ) -> impl Stream<Item = SignedPacket> + Send {
        let more_recent_than = more_recent_than.map(|timestamp| timestamp.as_u64() as i64);

        self.inner
            .get_mutable(public_key.as_bytes(), None, more_recent_than)
            .filter_map(|item| SignedPacket::try_from(item).ok())
    }

    pub async fn resolve(
        &self,
        public_key: &PublicKey,
        more_recent_than: Option<Timestamp>,
    ) -> ResolveResponse { panic!("STUB: not implemented") }

    pub async fn info(&self) -> DhtInfo { panic!("STUB: not implemented") }
}

impl From<&SignedPacket> for MutableItem {
    fn from(s: &SignedPacket) -> Self { panic!("STUB: not implemented") }
}

impl TryFrom<&MutableItem> for SignedPacket {
    type Error = crate::errors::SignedPacketVerifyError;

    fn try_from(i: &MutableItem) -> Result<Self, crate::errors::SignedPacketVerifyError> { panic!("STUB: not implemented") }
}

impl TryFrom<MutableItem> for SignedPacket {
    type Error = crate::errors::SignedPacketVerifyError;

    fn try_from(i: MutableItem) -> Result<Self, crate::errors::SignedPacketVerifyError> { panic!("STUB: not implemented") }
}

async fn finish_resolve(
    mut detailed: GetMutableDetailed,
    mut most_recent: Option<SignedPacket>,
    mut highest_seq: Option<i64>,
) -> ResolveOutcome { panic!("STUB: not implemented") }

fn completed_resolve_result(
    most_recent: Option<SignedPacket>,
    highest_seq: Option<i64>,
    report: &ResolveReport,
) -> Result<SignedPacket, ResolveError> { panic!("STUB: not implemented") }

#[cfg(test)]
mod tests {
    use mainline::MutableItem;

    use crate::{Keypair, SignedPacket};

    fn report(outcome: mainline::GetMutableOutcome) -> super::ResolveReport {
        super::ResolveReport::new(outcome)
    }

    fn healthy_report() -> super::ResolveReport {
        report(mainline::GetMutableOutcome {
            queried: 20,
            values: 1,
            ..Default::default()
        })
    }

    #[test]
    fn signed_packet_converts_to_mutable_item() {
        let keypair = Keypair::random();

        let signed_packet = SignedPacket::builder()
            .address(
                "_derp_region.iroh.".try_into().unwrap(),
                "1.1.1.1".parse().unwrap(),
                30,
            )
            .sign(&keypair)
            .unwrap();

        let item: MutableItem = (&signed_packet).into();
        let seq = signed_packet.timestamp().as_u64() as i64;

        let expected = MutableItem::new(
            keypair.secret_key().into(),
            &signed_packet.packet().build_bytes_vec_compressed().unwrap(),
            seq,
            None,
        );

        assert_eq!(item, expected);
    }

    #[test]
    fn completed_resolve_result_preserves_valid_signed_packet_when_invalid_seq_is_not_newer() {
        let signed_packet = SignedPacket::builder()
            .timestamp(10.into())
            .address(
                "_derp_region.iroh.".try_into().unwrap(),
                "1.1.1.1".parse().unwrap(),
                30,
            )
            .sign(&Keypair::random())
            .unwrap();

        assert_eq!(
            super::completed_resolve_result(
                Some(signed_packet.clone()),
                Some(10),
                &healthy_report()
            ),
            Ok(signed_packet)
        );
    }

    #[test]
    fn completed_resolve_result_respects_newer_invalid_signed_packet_seq() {
        let signed_packet = SignedPacket::builder()
            .timestamp(10.into())
            .address(
                "_derp_region.iroh.".try_into().unwrap(),
                "1.1.1.1".parse().unwrap(),
                30,
            )
            .sign(&Keypair::random())
            .unwrap();

        assert_eq!(
            super::completed_resolve_result(Some(signed_packet), Some(11), &healthy_report()),
            Err(super::ResolveError::InvalidSignedPacket { seq: 11 })
        );
    }

    #[test]
    fn completed_resolve_result_reports_invalid_signed_packet_without_valid_packet() {
        assert_eq!(
            super::completed_resolve_result(None, Some(11), &healthy_report()),
            Err(super::ResolveError::InvalidSignedPacket { seq: 11 })
        );
    }

    #[test]
    fn completed_resolve_result_classifies_report_without_any_packet() {
        assert_eq!(
            super::completed_resolve_result(
                None,
                None,
                &report(mainline::GetMutableOutcome::default())
            ),
            Err(super::ResolveError::NoNodesQueried)
        );
    }
}
