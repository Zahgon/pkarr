use super::resolve_report::ResolveReport;
use crate::StoredNodeCount;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReportPolicy {
    
    pub minimum_publish_stored_nodes: StoredNodeCount,
    
    pub minimum_queried_nodes: u32,
    
    pub minimum_responded_nodes: u32,
    
    pub minimum_usable_responses: u32,
    
    pub report_malformed_responses: bool,
    
    pub report_krpc_errors: bool,
}

impl ReportPolicy {
    const MAINNET: Self = Self {
        minimum_publish_stored_nodes: 10,
        minimum_queried_nodes: 20,
        minimum_responded_nodes: 5,
        minimum_usable_responses: 3,
        report_malformed_responses: true,
        report_krpc_errors: true,
    };

    const TESTNET: Self = Self {
        minimum_publish_stored_nodes: 1,
        minimum_queried_nodes: 1,
        minimum_responded_nodes: 1,
        minimum_usable_responses: 1,
        report_malformed_responses: false,
        report_krpc_errors: false,
    };

    pub fn mainnet() -> Self { panic!("STUB: not implemented") }

    pub fn testnet() -> Self { panic!("STUB: not implemented") }

    pub fn classify_publish_result(&self, stored_on: StoredNodeCount) -> Vec<PublishWarning> { panic!("STUB: not implemented") }

    pub fn classify_resolve_report(&self, report: &ResolveReport) -> Vec<ResolveWarning> { panic!("STUB: not implemented") }
}

#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PublishWarning {
    
    TooFewNodesStored {
        
        stored_on: StoredNodeCount,
        
        minimum: StoredNodeCount,
    },
}

#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResolveWarning {
    
    TooFewNodesQueried {
        
        queried: u32,
        
        minimum: u32,
    },
    
    TooFewNodesResponded {
        
        responded: u32,
        
        minimum: u32,
    },
    
    TooFewUsableResponses {
        
        usable_responses: u32,
        
        minimum: u32,
    },
    
    MalformedResponses {
        
        malformed_values: u32,
        
        malformed_responses: u32,
    },
    
    KrpcErrors {
        
        krpc_errors: u32,
    },
}

#[cfg(test)]
mod tests {
    use super::{PublishWarning, ReportPolicy, ResolveReport, ResolveWarning};

    fn report(outcome: mainline::GetMutableOutcome) -> ResolveReport {
        ResolveReport::new(outcome)
    }

    fn classify(report: &ResolveReport) -> Vec<ResolveWarning> {
        ReportPolicy::mainnet().classify_resolve_report(report)
    }

    #[test]
    fn mainnet_publish_policy_warns_when_too_few_nodes_store_packet() {
        let policy = ReportPolicy::mainnet();
        let minimum = policy.minimum_publish_stored_nodes;

        assert_eq!(
            policy.classify_publish_result(minimum - 1),
            vec![PublishWarning::TooFewNodesStored {
                stored_on: minimum - 1,
                minimum,
            }]
        );
        assert!(policy.classify_publish_result(minimum).is_empty());
    }

    #[test]
    fn testnet_publish_policy_relaxes_stored_nodes_threshold() {
        assert!(ReportPolicy::testnet()
            .classify_publish_result(1)
            .is_empty());
    }

    #[test]
    fn healthy_resolve_outcome_is_ok() {
        let report = report(mainline::GetMutableOutcome {
            queried: 20,
            values: 1,
            no_values: 4,
            no_more_recent: 0,
            invalid_values: 0,
            invalid_responses: 0,
            krpc_errors: 0,
        });

        assert!(classify(&report).is_empty());
    }

    #[test]
    fn sparse_resolve_outcome_produces_warnings() {
        let report = report(mainline::GetMutableOutcome {
            queried: 2,
            values: 0,
            no_values: 0,
            no_more_recent: 0,
            invalid_values: 0,
            invalid_responses: 0,
            krpc_errors: 0,
        });

        let policy = ReportPolicy::mainnet();
        assert_eq!(
            classify(&report),
            vec![
                ResolveWarning::TooFewNodesQueried {
                    queried: 2,
                    minimum: policy.minimum_queried_nodes,
                },
                ResolveWarning::TooFewNodesResponded {
                    responded: 0,
                    minimum: policy.minimum_responded_nodes,
                },
                ResolveWarning::TooFewUsableResponses {
                    usable_responses: 0,
                    minimum: policy.minimum_usable_responses,
                },
            ]
        );
    }

    #[test]
    fn malformed_and_error_resolve_responses_produce_warnings() {
        let report = report(mainline::GetMutableOutcome {
            queried: 20,
            values: 1,
            no_values: 2,
            no_more_recent: 0,
            invalid_values: 1,
            invalid_responses: 1,
            krpc_errors: 1,
        });

        assert_eq!(
            classify(&report),
            vec![
                ResolveWarning::MalformedResponses {
                    malformed_values: 1,
                    malformed_responses: 1,
                },
                ResolveWarning::KrpcErrors { krpc_errors: 1 },
            ]
        );
    }

    #[test]
    fn testnet_resolve_policy_relaxes_topology_thresholds() {
        let report = report(mainline::GetMutableOutcome {
            queried: 2,
            values: 0,
            no_values: 1,
            no_more_recent: 0,
            invalid_values: 0,
            invalid_responses: 0,
            krpc_errors: 0,
        });

        assert!(ReportPolicy::testnet()
            .classify_resolve_report(&report)
            .is_empty());
    }

    #[test]
    fn custom_resolve_policy_controls_warning_thresholds() {
        let report = report(mainline::GetMutableOutcome {
            queried: 2,
            values: 0,
            no_values: 1,
            no_more_recent: 0,
            invalid_values: 1,
            invalid_responses: 0,
            krpc_errors: 1,
        });

        let warnings = ReportPolicy {
            minimum_publish_stored_nodes: 1,
            minimum_queried_nodes: 2,
            minimum_responded_nodes: 1,
            minimum_usable_responses: 1,
            report_malformed_responses: false,
            report_krpc_errors: false,
        }
        .classify_resolve_report(&report);

        assert!(warnings.is_empty());
    }
}
