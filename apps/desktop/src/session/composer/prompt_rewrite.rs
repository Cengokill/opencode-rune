//! Desktop host adapter for `opencode-feature-prompt-rewrite` (`features/prompt-rewrite`): the
//! composer's rewrite button asks the server's one-shot text generation, which belongs to no
//! session, and puts the answer in the draft.

pub use opencode_feature_prompt_rewrite::*;

use opencode_kernel::{Feature, KernelBuilder, Slot};
use opencode_ui::prompt_history::Entry;
use rune::{TextEdit, Tx};
use session_view::composer::ComposerHost as _;
use session_view::pickers::PickerHost as _;

use crate::jobs::Apply;
use crate::App;

pub(crate) static REWRITE: Slot<Rewrite> = Slot::new();

/// Whether the shown draft takes no typing now: a model is rewriting it.
pub(crate) fn locked(s: &App) -> bool {
    let key = s.kernel.slots.get(&crate::restore::RESTORE).shown.clone();
    s.kernel.slots.get(&REWRITE).locks(key.as_deref())
}

impl RewriteHost for App {
    fn rewrite(&self) -> &Rewrite {
        self.kernel.slots.get(&REWRITE)
    }

    fn rewrite_mut(&mut self) -> &mut Rewrite {
        self.kernel.slots.get_mut(&REWRITE)
    }

    fn rewrite_key(&self) -> Option<String> {
        self.kernel.slots.get(&crate::restore::RESTORE).shown.clone()
    }

    fn rewrite_draft(&self) -> &TextEdit {
        &self.composer
    }

    fn rewrite_ask(&mut self, attempt: u64, prompt: String) {
        let key = self.rewrite_key().unwrap_or_default();
        // Nothing to ask (a fixture): the rewrite fails as a request would.
        if !self.live() {
            return self.later(Box::new(move |s: &mut App, tx: &mut Tx| {
                replied(s, attempt, Err(opencode_i18n::t!("common.requestFailed").to_owned()), &key, tx);
            }));
        }
        let model = self.selection().model;
        self.job(move |srv| {
            let answer = srv.generate_text(&prompt, Some(&model));
            Box::new(move |s: &mut App, tx: &mut Tx| replied(s, attempt, answer, &key, tx)) as Apply
        });
    }

    fn rewrite_apply(&mut self, text: &str, tx: &mut Tx) {
        tx.instant();
        // Select all and insert, so Ctrl+Z still brings the original back.
        let len = self.composer.text.len();
        self.composer.set_selection(0, len);
        self.composer.insert(text);
        self.composer.mark_edited();
        self.composer_on_change(tx);
        crate::plugin_host::bump();
    }

    fn rewrite_put(&mut self, entry: &Entry, caret: usize, tx: &mut Tx) {
        tx.instant();
        entry.put(&mut self.composer, caret.min(entry.text.len()));
        self.composer.mark_edited();
        self.composer_on_change(tx);
        crate::plugin_host::bump();
    }

    fn rewrite_fail(&mut self, why: &str) {
        crate::status_toast::say(self, opencode_i18n::t!("rune.composer.rewrite.failed").to_owned(), why.to_owned());
    }
}

pub struct PromptRewriteFeature;

impl Feature<App> for PromptRewriteFeature {
    fn id(&self) -> &'static str {
        "feature.prompt-rewrite"
    }

    fn register(&self, builder: &mut KernelBuilder<App>) {
        builder.register_slot(&REWRITE);
        builder.schedule(crate::tick::stage::DERIVE_COMPOSER, "prompt_rewrite.seen", |s, _, _| {
            seen(s);
            false
        });
    }
}
