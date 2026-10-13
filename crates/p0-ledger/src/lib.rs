#![forbid(unsafe_code)]
use p0_domain::*;
#[derive(Clone, Debug)]
pub struct AuditRecord {
    pub sequence: u64,
    pub time: LogicalTime,
    pub event: String,
}
pub trait Ledger {
    fn append(&mut self, event: String, time: LogicalTime);
    fn records(&self) -> &[AuditRecord];
}
#[derive(Default)]
pub struct MemoryLedger {
    records: Vec<AuditRecord>,
}
impl Ledger for MemoryLedger {
    fn append(&mut self, event: String, time: LogicalTime) {
        self.records.push(AuditRecord {
            sequence: self.records.len() as u64,
            time,
            event,
        })
    }
    fn records(&self) -> &[AuditRecord] {
        &self.records
    }
}
