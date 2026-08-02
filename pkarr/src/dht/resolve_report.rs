
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolveReport(pub(super) mainline::GetMutableOutcome);

impl ResolveReport {
    
    pub(crate) fn new(outcome: mainline::GetMutableOutcome) -> Self { panic!("STUB: not implemented") }

    pub fn queried(&self) -> u32 { panic!("STUB: not implemented") }

    pub fn responded(&self) -> u32 { panic!("STUB: not implemented") }

    pub fn usable_responses(&self) -> u32 { panic!("STUB: not implemented") }
}
