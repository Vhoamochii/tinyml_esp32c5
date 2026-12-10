//! Re-export engine tu tinyol-core de fw dung chung voi PC.
pub use tinyol_core::mem_pool::{Cell, CellState, DropReason, EvictReason, LabelError, MemPool};
pub use tinyol_core::head_linear::{Head, LinearHead, Quant, N_FEATURES};
pub use tinyol_core::head_mlp::MlpHead;
pub use tinyol_core::xor_tanh::{XorTanhNet, XOR_DATA};
pub use tinyol_core::epoch_fixture::{EPOCH_FEATURES, EPOCH_LABELS, LABEL_SCHEDULE, PREDICT_STEPS, TOTAL_STEPS};
pub use tinyol_core::learner::{LearnCfg, LearnEvent, LearnSched, Learner};
pub use tinyol_core::label_cases::{run_label_case, JEvent, CaseSummary};
pub use tinyol_core::feature_extract::{extract, quantize, Norm, Twiddle, WIN};
