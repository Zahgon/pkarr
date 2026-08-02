use std::cmp::Ordering;
use std::collections::HashMap;

use crate::client::PublishError;
use crate::StoredNodeCount;

#[derive(Default)]
pub(super) struct PublishResultAccumulator {
    success_count: usize,
    max_stored_nodes: StoredNodeCount,
    error_counts: HashMap<PublishError, usize>,
}

impl PublishResultAccumulator {
    
    pub(super) fn record_result(&mut self, result: Result<StoredNodeCount, PublishError>) { panic!("STUB: not implemented") }

    pub(super) fn into_result(self) -> Result<StoredNodeCount, PublishError> { panic!("STUB: not implemented") }

    fn has_conflict_quorum(&self) -> bool { panic!("STUB: not implemented") }
}

fn most_common_error(error_counts: HashMap<PublishError, usize>) -> PublishError { panic!("STUB: not implemented") }

fn compare_errors(left: &PublishError, right: &PublishError) -> Ordering { panic!("STUB: not implemented") }

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    fn accumulated_result(
        results: impl IntoIterator<Item = Result<StoredNodeCount, PublishError>>,
    ) -> Result<StoredNodeCount, PublishError> {
        let mut accumulator = PublishResultAccumulator::default();
        for result in results {
            accumulator.record_result(result);
        }
        accumulator.into_result()
    }

    #[rstest]
    #[case::empty(vec![], Err(PublishError::UnexpectedResponses))]
    #[case::maximum_stored_nodes(vec![Ok(3), Ok(11), Ok(7)], Ok(11))]
    #[case::conflict_quorum(
        vec![Ok(11), Err(PublishError::NotMostRecent)],
        Err(PublishError::NotMostRecent)
    )]
    #[case::success_quorum(
        vec![Ok(3), Ok(11), Err(PublishError::NotMostRecent)],
        Ok(11)
    )]
    #[case::conflict_precedes_more_common_error(
        vec![
            Ok(3),
            Ok(5),
            Err(PublishError::NotMostRecent),
            Err(PublishError::NotMostRecent),
            Err(PublishError::NoResponses),
            Err(PublishError::NoResponses),
            Err(PublishError::NoResponses),
        ],
        Err(PublishError::NotMostRecent)
    )]
    #[case::error_priority_breaks_count_tie(
        vec![
            Err(PublishError::NoResponses),
            Err(PublishError::NoDhtNodesQueried),
        ],
        Err(PublishError::NoDhtNodesQueried)
    )]
    #[case::error_count_precedes_priority(
        vec![
            Err(PublishError::NoResponses),
            Err(PublishError::NoResponses),
            Err(PublishError::NoDhtNodesQueried),
        ],
        Err(PublishError::NoResponses)
    )]
    #[case::rejection_details_break_tie(
        vec![
            Err(PublishError::Rejected {
                code: 400,
                description: "first".to_owned(),
            }),
            Err(PublishError::Rejected {
                code: 500,
                description: "second".to_owned(),
            }),
        ],
        Err(PublishError::Rejected {
            code: 500,
            description: "second".to_owned(),
        })
    )]
    fn into_result_applies_publish_selection_rules(
        #[case] results: Vec<Result<StoredNodeCount, PublishError>>,
        #[case] expected: Result<StoredNodeCount, PublishError>,
    ) {
        assert_eq!(accumulated_result(results), expected);
    }
}
