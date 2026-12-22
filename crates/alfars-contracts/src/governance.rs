// free signals: https://194-242-56-10.sslip.io/m/gh
//! Pure-value decision facts, audit ledger facts, and Research (RW) to
//! Production (RO) signed closure promotion contracts.

pub mod artifact_closure;
pub mod decision_facts;
pub mod risk_exec_facts;

pub use artifact_closure::{
    ARTIFACT_CLOSURE_FORMAT_VERSION, ArtifactClosure, ArtifactClosureId, ArtifactClosureIdInputs,
    ArtifactClosureInput, ArtifactKind, ClosureError, PromotionBinding, PromotionReceipt,
    WarehouseMode,
};
pub use decision_facts::{
    BreakerVerdictFact, DecisionFact, RelaxCategory, RelaxDecisionFact, RiskInterventionFact,
};
