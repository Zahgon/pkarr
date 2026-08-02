use std::cmp::Ordering;
use std::collections::HashMap;

use crate::client::ResolveError;
use crate::SignedPacket;

use super::CacheContext;

#[derive(Default)]
pub(super) struct ResolveResultAccumulator<'a> {
    cache_context: Option<CacheContext<'a>>,
    highest_invalid_signed_packet_seq: Option<i64>,
    most_recent: Option<SignedPacket>,
    fresh_candidate: Option<SignedPacket>,
    errors: HashMap<ResolveError, usize>,
    empty_responses: usize,
}

impl<'a> ResolveResultAccumulator<'a> {
    
    pub(super) fn new(cache_context: Option<CacheContext<'a>>) -> Self { panic!("STUB: not implemented") }

    pub(super) fn record_result(&mut self, result: Result<SignedPacket, ResolveError>) -> bool { panic!("STUB: not implemented") }

    pub(super) fn into_result(self) -> Result<SignedPacket, ResolveError> { panic!("STUB: not implemented") }
}

fn most_common_error(error_counts: HashMap<ResolveError, usize>) -> ResolveError { panic!("STUB: not implemented") }

fn compare_errors(left: &ResolveError, right: &ResolveError) -> Ordering { panic!("STUB: not implemented") }

fn most_recent_packet(most_recent: Option<SignedPacket>, packet: SignedPacket) -> SignedPacket { panic!("STUB: not implemented") }

#[cfg(test)]
mod tests {
    use ntimestamp::Timestamp;

    use super::*;
    use crate::Keypair;

    #[test]
    fn record_result_waits_for_packet_above_cache_floor() {
        let keypair = Keypair::random();
        let first = SignedPacket::builder()
            .txt("foo".try_into().unwrap(), "first".try_into().unwrap(), 30)
            .timestamp(Timestamp::from(10))
            .sign(&keypair)
            .unwrap();
        let second = SignedPacket::builder()
            .txt("foo".try_into().unwrap(), "second".try_into().unwrap(), 30)
            .timestamp(Timestamp::from(10))
            .sign(&keypair)
            .unwrap();
        let (cached, below_floor) = if first.more_recent_than(&second) {
            (first, second)
        } else {
            (second, first)
        };
        let above_floor = SignedPacket::builder()
            .timestamp(Timestamp::from(11))
            .sign(&keypair)
            .unwrap();

        let mut accumulator =
            ResolveResultAccumulator::new(Some(CacheContext::new(Some(&cached), 0, 0)));
        assert!(!accumulator.record_result(Ok(below_floor)));
        assert!(accumulator.record_result(Ok(above_floor.clone())));

        assert_eq!(accumulator.into_result(), Ok(above_floor));
    }

    #[test]
    fn into_result_treats_equal_invalid_seq_as_covered_by_cache() {
        let cached = SignedPacket::builder()
            .timestamp(Timestamp::from(10))
            .sign(&Keypair::random())
            .unwrap();
        let mut accumulator =
            ResolveResultAccumulator::new(Some(CacheContext::new(Some(&cached), 0, 0)));

        accumulator.record_result(Err(ResolveError::InvalidSignedPacket { seq: 10 }));

        assert_eq!(accumulator.into_result(), Err(ResolveError::NotFound));
    }

    #[test]
    fn into_result_preserves_freshest_last_seen_for_identical_packets() {
        let mut stale = SignedPacket::builder().sign(&Keypair::random()).unwrap();
        stale.set_last_seen(&Timestamp::from(10));
        let mut fresh = stale.clone();
        fresh.set_last_seen(&Timestamp::from(20));

        let mut accumulator = ResolveResultAccumulator::default();
        accumulator.record_result(Ok(fresh));
        accumulator.record_result(Ok(stale));
        let resolved = accumulator.into_result().unwrap();

        assert_eq!(resolved.last_seen(), &Timestamp::from(20));
    }

    #[test]
    fn fresh_candidate_is_not_hidden_by_newer_expired_packet() {
        let keypair = Keypair::random();
        let mut cached = SignedPacket::builder()
            .timestamp(Timestamp::from(9))
            .sign(&keypair)
            .unwrap();
        cached.set_last_seen(&(Timestamp::now() - 60 * 1_000_000_u64));
        let mut expired = SignedPacket::builder()
            .timestamp(Timestamp::from(11))
            .sign(&keypair)
            .unwrap();
        expired.set_last_seen(&(Timestamp::now() - 60 * 1_000_000_u64));
        let mut fresh = SignedPacket::builder()
            .txt("foo".try_into().unwrap(), "fresh".try_into().unwrap(), 30)
            .timestamp(Timestamp::from(10))
            .sign(&keypair)
            .unwrap();
        fresh.set_last_seen(&Timestamp::now());

        let mut accumulator =
            ResolveResultAccumulator::new(Some(CacheContext::new(Some(&cached), 0, 30)));
        assert!(!accumulator.record_result(Ok(expired)));
        assert!(accumulator.record_result(Ok(fresh.clone())));

        assert_eq!(accumulator.into_result(), Ok(fresh));
    }

    #[test]
    fn into_result_prefers_more_specific_error_when_counts_tie() {
        let mut accumulator = ResolveResultAccumulator::default();
        accumulator.record_result(Err(ResolveError::NoResponses));
        accumulator.record_result(Err(ResolveError::NoUsableResponses));

        assert_eq!(
            accumulator.into_result(),
            Err(ResolveError::NoUsableResponses)
        );
    }
}
