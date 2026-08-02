
use crate::{Keypair, PublicKey};
use bytes::{Bytes, BytesMut};
use ed25519_dalek::{Signature, SignatureError};
use self_cell::self_cell;
use simple_dns::{
    rdata::{RData, A, AAAA, HTTPS, SVCB, TXT},
    Name, Packet, ResourceRecord, SimpleDnsError, CLASS,
};
use std::{
    char,
    fmt::{self, Debug, Display, Formatter},
    net::{IpAddr, Ipv4Addr, Ipv6Addr},
};

use serde::{Deserialize, Serialize};

use ntimestamp::Timestamp;

#[derive(Debug, Clone, Default)]

pub struct SignedPacketBuilder {
    records: Vec<ResourceRecord<'static>>,
    timestamp: Option<Timestamp>,
}

impl SignedPacketBuilder {
    
    pub fn record(mut self, record: ResourceRecord<'_>) -> Self { panic!("STUB: not implemented") }

    pub fn rdata(self, name: Name<'_>, rdata: RData, ttl: u32) -> Self { panic!("STUB: not implemented") }

    pub fn a(self, name: Name<'_>, address: Ipv4Addr, ttl: u32) -> Self { panic!("STUB: not implemented") }

    pub fn aaaa(self, name: Name<'_>, address: Ipv6Addr, ttl: u32) -> Self { panic!("STUB: not implemented") }

    pub fn address(self, name: Name<'_>, address: IpAddr, ttl: u32) -> Self { panic!("STUB: not implemented") }

    pub fn cname(self, name: Name<'_>, cname: Name<'_>, ttl: u32) -> Self { panic!("STUB: not implemented") }

    pub fn txt(self, name: Name<'_>, text: TXT<'_>, ttl: u32) -> Self { panic!("STUB: not implemented") }

    pub fn https(self, name: Name<'_>, svcb: SVCB, ttl: u32) -> Self { panic!("STUB: not implemented") }

    pub fn svcb(self, name: Name<'_>, svcb: SVCB, ttl: u32) -> Self { panic!("STUB: not implemented") }

    pub fn timestamp(mut self, timestamp: Timestamp) -> Self { panic!("STUB: not implemented") }

    pub fn build(self, keypair: &Keypair) -> Result<SignedPacket, SignedPacketBuildError> { panic!("STUB: not implemented") }

    pub fn sign(self, keypair: &Keypair) -> Result<SignedPacket, SignedPacketBuildError> { panic!("STUB: not implemented") }
}

const DOT: char = '.';

self_cell!(
    pub(crate) struct Inner {
        owner: Bytes,

        #[covariant]
        dependent: Packet,
    }

    impl{PartialEq, Eq}
);

impl Inner {
    pub(crate) fn try_from_parts(
        public_key: &PublicKey,
        signature: &Signature,
        timestamp: u64,
        encoded_packet: &[u8],
    ) -> Result<Self, SimpleDnsError> { panic!("STUB: not implemented") }

    fn try_from_bytes(bytes: Bytes) -> Result<Self, SimpleDnsError> { panic!("STUB: not implemented") }
}

#[derive(PartialEq, Eq)]

pub struct SignedPacket {
    pub(crate) inner: Inner,
    pub(crate) last_seen: Timestamp,
}

impl SignedPacket {
    
    pub const MAX_BYTES: u64 = 1104;

    pub fn builder() -> SignedPacketBuilder { panic!("STUB: not implemented") }

    pub fn new(
        keypair: &Keypair,
        answers: &[ResourceRecord<'_>],
        timestamp: Timestamp,
    ) -> Result<SignedPacket, SignedPacketBuildError> { panic!("STUB: not implemented") }

    pub fn from_relay_payload(
        public_key: &PublicKey,
        payload: &Bytes,
    ) -> Result<SignedPacket, SignedPacketVerifyError> { panic!("STUB: not implemented") }

    pub fn as_bytes(&self) -> &Bytes { panic!("STUB: not implemented") }

    pub fn serialize(&self) -> Vec<u8> { panic!("STUB: not implemented") }

    pub fn deserialize(bytes: &[u8]) -> Result<Self, SimpleDnsError> { panic!("STUB: not implemented") }

    pub fn to_relay_payload(&self) -> Bytes { panic!("STUB: not implemented") }

    pub fn public_key(&self) -> PublicKey { panic!("STUB: not implemented") }

    pub fn signature(&self) -> Signature { panic!("STUB: not implemented") }

    pub fn timestamp(&self) -> Timestamp { panic!("STUB: not implemented") }

    pub fn encoded_packet(&self) -> Bytes { panic!("STUB: not implemented") }

    pub(crate) fn packet(&self) -> &Packet<'_> { panic!("STUB: not implemented") }

    pub fn last_seen(&self) -> &Timestamp { panic!("STUB: not implemented") }

    pub fn set_last_seen(&mut self, last_seen: &Timestamp) { panic!("STUB: not implemented") }

    pub fn refresh(&mut self) { panic!("STUB: not implemented") }

    pub fn more_recent_than(&self, other: &SignedPacket) -> bool { panic!("STUB: not implemented") }

    pub fn is_same_as(&self, other: &SignedPacket) -> bool { panic!("STUB: not implemented") }

    pub fn resource_records(&self, name: &str) -> impl Iterator<Item = &ResourceRecord<'_>> {
        let origin = self.public_key().to_z32();
        let normalized_name = normalize_name(&origin, name.to_string());
        let is_wildcard = normalized_name.starts_with('*');

        self.all_resource_records().filter(move |rr| {
            if is_wildcard {
                rr.name
                    .to_string()
                    .strip_suffix(&normalized_name[1..])
                    .map(|m| !m.contains('.'))
                    .unwrap_or_default()
            } else {
                rr.name.to_string() == normalized_name
            }
        })
    }

    pub fn fresh_resource_records(&self, name: &str) -> impl Iterator<Item = &ResourceRecord<'_>> {
        self.resource_records(name)
            .filter(move |rr| rr.ttl > self.elapsed())
    }

    pub fn all_resource_records(&self) -> impl Iterator<Item = &ResourceRecord<'_>> {
        self.packet().answers.iter()
    }

    pub fn expires_in(&self, min: u32, max: u32) -> u32 { panic!("STUB: not implemented") }

    pub fn ttl(&self, min: u32, max: u32) -> u32 { panic!("STUB: not implemented") }

    pub fn is_expired(&self, min: u32, max: u32) -> bool { panic!("STUB: not implemented") }

    pub fn elapsed(&self) -> u32 { panic!("STUB: not implemented") }

    fn from_bytes(bytes: &Bytes) -> Result<SignedPacket, SignedPacketVerifyError> { panic!("STUB: not implemented") }

    fn from_bytes_unchecked(bytes: &Bytes, last_seen: impl Into<Timestamp>) -> SignedPacket { panic!("STUB: not implemented") }
}

fn signable(timestamp: u64, v: &[u8]) -> Box<[u8]> { panic!("STUB: not implemented") }

fn normalize_name(origin: &str, name: String) -> String { panic!("STUB: not implemented") }

use super::keys::PublicKeyError;

impl AsRef<[u8]> for SignedPacket {
    
    fn as_ref(&self) -> &[u8] { panic!("STUB: not implemented") }
}

impl Clone for SignedPacket {
    fn clone(&self) -> Self { panic!("STUB: not implemented") }
}

impl Debug for SignedPacket {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { panic!("STUB: not implemented") }
}

impl Display for SignedPacket {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl Serialize for SignedPacket {
    
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    { panic!("STUB: not implemented") }
}

impl<'de> Deserialize<'de> for SignedPacket {
    
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    { panic!("STUB: not implemented") }
}

#[derive(thiserror::Error, Debug)]

pub enum SignedPacketVerifyError {
    #[error(transparent)]
    
    SignatureError(#[from] SignatureError),

    #[error(transparent)]
    
    DnsError(#[from] simple_dns::SimpleDnsError),

    #[error("Invalid SignedPacket bytes length, expected at least 104 bytes but got: {0}")]
    
    InvalidSignedPacketBytesLength(usize),

    #[error("DNS Packet is too large, expected max 1000 bytes but got: {0}")]
    
    PacketTooLarge(usize),

    #[error(transparent)]
    
    PublicKeyError(#[from] PublicKeyError),
}

#[derive(thiserror::Error, Debug, PartialEq, Eq)]

pub enum SignedPacketBuildError {
    #[error("DNS Packet is too large, expected max 1000 bytes but got: {0}")]
    
    PacketTooLarge(usize),

    #[error("Failed to write encoded DNS packet due to I/O error: {0}")]
    
    FailedToWrite(#[from] SimpleDnsError),
}

#[cfg(test)]
mod tests {
    use simple_dns::rdata::CNAME;

    use super::*;

    use crate::{DEFAULT_MAXIMUM_TTL, DEFAULT_MINIMUM_TTL};

    #[test]
    fn custom_timestamp() {
        let timestamp = Timestamp::from(42);

        let signed_packet = SignedPacket::builder()
            .timestamp(timestamp)
            .sign(&Keypair::random())
            .unwrap();

        assert_eq!(signed_packet.timestamp(), timestamp);
    }

    #[test]
    fn normalize_names() {
        let origin = "ed4mn3aoazuf1ahpy9rz1nyswhukbj5483ryefwkue7fbp3egkzo";

        assert_eq!(normalize_name(origin, ".".to_string()), origin);
        assert_eq!(normalize_name(origin, "@".to_string()), origin);
        assert_eq!(normalize_name(origin, "@.".to_string()), origin);
        assert_eq!(normalize_name(origin, origin.to_string()), origin);
        assert_eq!(
            normalize_name(origin, "_derp_region.irorh".to_string()),
            format!("_derp_region.irorh.{origin}")
        );
        assert_eq!(
            normalize_name(origin, format!("_derp_region.irorh.{origin}")),
            format!("_derp_region.irorh.{origin}")
        );
        assert_eq!(
            normalize_name(origin, format!("_derp_region.irorh.{origin}.")),
            format!("_derp_region.irorh.{origin}")
        );
    }

    #[test]
    fn sign_verify() {
        let keypair = Keypair::random();

        let signed_packet = SignedPacket::builder()
            .address(
                "_derp_region.iroh.".try_into().unwrap(),
                "1.1.1.1".parse().unwrap(),
                30,
            )
            .sign(&keypair)
            .unwrap();

        assert!(SignedPacket::from_relay_payload(
            &signed_packet.public_key(),
            &signed_packet.to_relay_payload()
        )
        .is_ok());
    }

    #[test]
    fn from_too_large_bytes() {
        let keypair = Keypair::random();

        let bytes = vec![0; 1073];
        let error = SignedPacket::from_relay_payload(&keypair.public_key(), &bytes.into());

        assert!(error.is_err());
    }

    #[test]
    fn from_too_large_packet() {
        let keypair = Keypair::random();

        let mut builder = SignedPacket::builder();

        for _ in 0..100 {
            builder = builder.address(
                "_derp_region.iroh.".try_into().unwrap(),
                "1.1.1.1".parse().unwrap(),
                30,
            );
        }

        let error = builder.sign(&keypair);

        assert!(error.is_err());
    }

    #[test]
    fn resource_records_iterator() {
        let keypair = Keypair::random();

        let target = ResourceRecord::new(
            Name::new("_derp_region.iroh.").unwrap(),
            simple_dns::CLASS::IN,
            30,
            RData::A(A {
                address: Ipv4Addr::new(1, 1, 1, 1).into(),
            }),
        );

        let signed_packet = SignedPacket::builder()
            .record(target.clone())
            .address(
                "something-else".try_into().unwrap(),
                "1.1.1.1".parse().unwrap(),
                30,
            )
            .sign(&keypair)
            .unwrap();

        let iter = signed_packet.resource_records("_derp_region.iroh");
        assert_eq!(iter.count(), 1);

        for record in signed_packet.resource_records("_derp_region.iroh") {
            assert_eq!(record.rdata, target.rdata);
        }
    }

    #[test]
    fn compressed_names() {
        let keypair = Keypair::random();

        let signed_packet = SignedPacket::builder()
            .cname(".".try_into().unwrap(), "foobar".try_into().unwrap(), 30)
            .cname(".".try_into().unwrap(), "foobar".try_into().unwrap(), 30)
            .sign(&keypair)
            .unwrap();

        assert_eq!(
            signed_packet
                .resource_records("@")
                .map(|r| r.rdata.clone())
                .collect::<Vec<_>>(),
            vec![
                RData::CNAME(CNAME("foobar".try_into().unwrap())),
                RData::CNAME(CNAME("foobar".try_into().unwrap()))
            ]
        )
    }

    #[test]
    fn to_bytes_from_bytes() {
        let keypair = Keypair::random();

        let signed_packet = SignedPacket::builder()
            .txt("_foo".try_into().unwrap(), "hello".try_into().unwrap(), 30)
            .sign(&keypair)
            .unwrap();

        let bytes = signed_packet.as_bytes();
        let from_bytes = SignedPacket::from_bytes(bytes).unwrap();
        assert_eq!(signed_packet.as_bytes(), from_bytes.as_bytes());
        let from_bytes2 = SignedPacket::from_bytes_unchecked(bytes, signed_packet.last_seen);
        assert_eq!(signed_packet.as_bytes(), from_bytes2.as_bytes());

        let public_key = keypair.public_key();
        let payload = signed_packet.to_relay_payload();
        let from_relay_payload = SignedPacket::from_relay_payload(&public_key, &payload).unwrap();
        assert_eq!(signed_packet.as_bytes(), from_relay_payload.as_bytes());
    }

    #[test]
    fn clone() {
        let keypair = Keypair::random();

        let signed = SignedPacket::builder()
            .txt("_foo".try_into().unwrap(), "hello".try_into().unwrap(), 30)
            .sign(&keypair)
            .unwrap();

        let cloned = signed.clone();

        assert_eq!(cloned.as_bytes(), signed.as_bytes());
    }

    #[test]
    fn expires_in_minimum_ttl() {
        let keypair = Keypair::random();

        let mut signed_packet = SignedPacket::builder()
            .txt("_foo".try_into().unwrap(), "hello".try_into().unwrap(), 10)
            .sign(&keypair)
            .unwrap();

        signed_packet.last_seen -= 20 * 1_000_000_u64;

        assert!(
            signed_packet.expires_in(30, u32::MAX) > 0,
            "input minimum_ttl is 30 so ttl = 30"
        );

        assert!(
            signed_packet.expires_in(0, u32::MAX) == 0,
            "input minimum_ttl is 0 so ttl = 10 (smallest in resource records)"
        );
    }

    #[test]
    fn expires_in_maximum_ttl() {
        let keypair = Keypair::random();

        let mut signed_packet = SignedPacket::builder()
            .txt(
                "_foo".try_into().unwrap(),
                "hello".try_into().unwrap(),
                3 * DEFAULT_MAXIMUM_TTL,
            )
            .sign(&keypair)
            .unwrap();

        signed_packet.last_seen -= 2 * (DEFAULT_MAXIMUM_TTL as u64) * 1_000_000;

        assert!(
            signed_packet.expires_in(0, DEFAULT_MAXIMUM_TTL) == 0,
            "input maximum_ttl is the dfeault 86400 so maximum ttl = 86400"
        );

        assert!(
            signed_packet.expires_in(0, 7 * DEFAULT_MAXIMUM_TTL) > 0,
            "input maximum_ttl is 7 * 86400 so ttl = 3 * 86400 (smallest in resource records)"
        );
    }

    #[test]
    fn fresh_resource_records() {
        let keypair = Keypair::random();

        let mut signed_packet = SignedPacket::builder()
            .txt("_foo".try_into().unwrap(), "hello".try_into().unwrap(), 30)
            .txt("_foo".try_into().unwrap(), "world".try_into().unwrap(), 60)
            .txt("_bar".try_into().unwrap(), "world".try_into().unwrap(), 60)
            .sign(&keypair)
            .unwrap();

        signed_packet.last_seen -= 30 * 1_000_000;

        assert_eq!(signed_packet.fresh_resource_records("_foo").count(), 1);
    }

    #[test]
    fn ttl_empty() {
        let keypair = Keypair::random();

        let signed_packet = SignedPacket::builder().sign(&keypair).unwrap();

        assert_eq!(
            signed_packet.ttl(DEFAULT_MINIMUM_TTL, DEFAULT_MAXIMUM_TTL),
            300
        );
    }

    #[test]
    fn ttl_with_records_less_than_minimum() {
        let keypair = Keypair::random();

        let signed_packet = SignedPacket::builder()
            .txt(
                "_foo".try_into().unwrap(),
                "hello".try_into().unwrap(),
                DEFAULT_MINIMUM_TTL / 2,
            )
            .txt(
                "_foo".try_into().unwrap(),
                "world".try_into().unwrap(),
                DEFAULT_MINIMUM_TTL / 4,
            )
            .sign(&keypair)
            .unwrap();

        assert_eq!(
            signed_packet.ttl(DEFAULT_MINIMUM_TTL, DEFAULT_MAXIMUM_TTL),
            DEFAULT_MINIMUM_TTL
        );

        assert_eq!(
            signed_packet.ttl(0, DEFAULT_MAXIMUM_TTL),
            DEFAULT_MINIMUM_TTL / 4
        );
    }

    #[test]
    fn ttl_with_records_more_than_maximum() {
        let keypair = Keypair::random();

        let signed_packet = SignedPacket::builder()
            .txt(
                "_foo".try_into().unwrap(),
                "hello".try_into().unwrap(),
                DEFAULT_MAXIMUM_TTL * 2,
            )
            .txt(
                "_foo".try_into().unwrap(),
                "world".try_into().unwrap(),
                DEFAULT_MAXIMUM_TTL * 4,
            )
            .sign(&keypair)
            .unwrap();

        assert_eq!(
            signed_packet.ttl(DEFAULT_MINIMUM_TTL, DEFAULT_MAXIMUM_TTL),
            DEFAULT_MAXIMUM_TTL
        );

        assert_eq!(
            signed_packet.ttl(0, DEFAULT_MAXIMUM_TTL * 8),
            DEFAULT_MAXIMUM_TTL * 2
        );
    }

    #[test]
    fn serde() {
        use postcard::{from_bytes, to_allocvec};

        let keypair = Keypair::random();

        let signed_packet = SignedPacket::builder()
            .address(
                "_derp_region.iroh.".try_into().unwrap(),
                "1.1.1.1".parse().unwrap(),
                30,
            )
            .sign(&keypair)
            .unwrap();

        let serialized = to_allocvec(&signed_packet).unwrap();
        let deserialized: SignedPacket = from_bytes(&serialized).unwrap();

        assert_eq!(deserialized, signed_packet);

        {
            let mut bytes = vec![];

            bytes.extend_from_slice(&[210, 1]);
            bytes.extend_from_slice(&signed_packet.last_seen().as_u64().to_le_bytes());
            bytes.extend_from_slice(signed_packet.as_bytes());

            let deserialized: SignedPacket = from_bytes(&bytes).unwrap();

            assert_eq!(deserialized.as_bytes(), signed_packet.as_bytes());
            assert_eq!(deserialized.last_seen(), &Timestamp::from(0));
        }
    }

    #[test]
    fn wildcards() {
        let keypair = Keypair::random();

        let signed_packet = SignedPacket::builder()
            .txt("bar.foo.".try_into().unwrap(), "_".try_into().unwrap(), 30)
            .txt("x.bar.foo".try_into().unwrap(), "_".try_into().unwrap(), 30)
            .txt("foo".try_into().unwrap(), "_".try_into().unwrap(), 60)
            .sign(&keypair)
            .unwrap();

        assert_eq!(signed_packet.fresh_resource_records("*.foo.").count(), 1);
    }
}
