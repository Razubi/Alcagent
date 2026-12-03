//! Disciplinary case pipeline (Directive §9).
//!
//! Cases track the life-cycle of a major incident through charges, hearings,
//! sanctions, and appeals, persisted as part of the engine state.

use alc_core::{PrisonerId, SimTime};
use serde::{Deserialize, Serialize};

/// Unique identifier for a disciplinary case.
pub type CaseId = u64;

/// Status of a disciplinary case.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CaseStatus {
    /// Case opened after incident report.
    Pending,
    /// Hearing is scheduled.
    Scheduled,
    /// Hearing in progress.
    InHearing,
    /// Verdict reached and sanction applied.
    Sanctioned,
    /// Verdict overturned or case closed without sanction.
    Dismissed,
    /// Verdict appealed.
    Appealed,
    /// Case expired without action (e.g., stale evidence).
    Expired,
}

/// A specific sanction applied.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Sanction {
    /// Loss of privileges for a duration.
    LossOfPrivileges { /// Duration of the privilege loss in days.
        duration_days: u32,
    },
    /// Solitary confinement (segregation).
    Isolation { /// Duration of segregation in days.
        duration_days: u32,
    },
    /// Parole impact.
    ParoleImpact { /// Points assessed against the prisoner's parole.
        points: i32,
    },
    /// Fine (for non-prisoner staff or if applicable).
    Fine { /// Fine amount in currency units.
        amount: u32,
    },
}

/// A disciplinary case tracking a major incident through the justice pipeline.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DisciplinaryCase {
    /// Unique case identifier.
    pub id: CaseId,
    /// The incident that triggered this case.
    pub incident_id: u64,
    /// The prisoner subject of this case.
    pub prisoner_id: PrisonerId,
    /// Current status of the case.
    pub status: CaseStatus,
    /// Timestamp when the case was opened.
    pub opened_at: SimTime,
    /// Timestamp when the hearing was held, if applicable.
    pub hearing_at: Option<SimTime>,
    /// The verdict text, if a hearing occurred.
    pub verdict: Option<String>,
    /// Sanctions applied to the prisoner.
    pub sanctions: Vec<Sanction>,
    /// Expiration time for the case, if applicable.
    pub expires_at: Option<SimTime>,
}

/// Audit ledger for disciplinary cases.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DisciplineLedger {
    /// Mapping of case IDs to their current state.
    pub cases: std::collections::BTreeMap<CaseId, DisciplinaryCase>,
    /// The next case ID to be assigned.
    pub next_id: CaseId,
}

impl DisciplineLedger {
    /// Open a new case.
    pub fn open(&mut self, incident_id: u64, prisoner_id: PrisonerId, now: SimTime) -> CaseId {
        let id = self.next_id;
        self.next_id += 1;
        self.cases.insert(
            id,
            DisciplinaryCase {
                id,
                incident_id,
                prisoner_id,
                status: CaseStatus::Pending,
                opened_at: now,
                hearing_at: None,
                verdict: None,
                sanctions: Vec::new(),
                expires_at: None,
            },
        );
        id
    }

    /// Advance a case to the next stage deterministically.
    pub fn advance(&mut self, id: CaseId, new_status: CaseStatus, now: SimTime) -> Option<&mut DisciplinaryCase> {
        self.cases.get_mut(&id).map(|case| {
            case.status = new_status;
            if new_status == CaseStatus::Sanctioned {
                case.hearing_at = Some(now);
            }
            case
        })
    }
}