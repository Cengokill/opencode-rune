//! What Cengokill's fork registers in every window's kernel, apart from the official features so
//! `kernel.rs` takes official's changes as they come.

use opencode_kernel::KernelBuilder;

use crate::App;

pub(crate) fn register(b: &mut KernelBuilder<App>) {
    b.with_feature(&crate::surfaces::achievements::AchievementsFeature);
    b.with_feature(&crate::shell::sync::SyncFeature);
    b.with_feature(&crate::session::timeline::lift::LiftFeature);
    b.with_feature(&crate::session::composer::status_bar::StatusBarFeature);
    b.with_feature(&crate::session::composer::prompt_rewrite::PromptRewriteFeature);
    b.register_slot(&crate::appearance::seasonal::CLOCK);
}
