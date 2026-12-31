//! Desktop host adapter for `opencode-feature-prompt-rewrite` (`features/prompt-rewrite`): the
//! composer's rewrite button asks the server's one-shot text generation, which belongs to no
//! session, with the composer's model, and puts the answer in the draft.

pub use opencode_feature_prompt_rewrite::*;

use opencode_i18n::t;
use opencode_kernel::{Feature, KernelBuilder, Slot};
use opencode_kit::model::{Message, Part};
use opencode_ui::prompt_history::Entry;
use rune::{Mark, MarkRange, TextEdit, Tx};
use session_view::composer::ComposerHost as _;
use crate::pickers::PickerHost as _;

use crate::jobs::Apply;
use crate::{App, Route};

pub(crate) static REWRITE: Slot<Rewrite> = Slot::new();

/// Whether the shown draft takes no typing now: a model is rewriting it.
pub(crate) fn locked(s: &App) -> bool {
    let shown = &s.kernel.slots.get(&crate::restore::RESTORE).shown;
    s.kernel.slots.get(&REWRITE).locks(shown.as_deref())
}

/// Whether a send waits for the model. A rewrite of a draft since edited ends here, without
/// waiting for the next frame.
pub(crate) fn holds_send(s: &mut App) -> bool {
    if locked(s) {
        seen(s);
    }
    locked(s)
}

/// What the cached toolbar row shows of the button: the state it is in, and whether the draft can
/// be rewritten.
pub(crate) fn stamp(s: &App) -> (std::mem::Discriminant<State>, bool, bool) {
    let rewrite = s.kernel.slots.get(&REWRITE);
    (std::mem::discriminant(rewrite.state()), locked(s), rewritable(&s.composer.text))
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

    fn rewrite_messages(&self) -> Vec<(Who, String)> {
        let Route::Session { id, .. } = &*self.route else { return Vec::new() };
        let Some(transcript) = self.transcripts.get(id) else { return Vec::new() };
        // Twice what is quoted: an exchange can hold several answers.
        let recent = transcript.messages.len().saturating_sub(40);
        transcript.messages[recent..]
            .iter()
            .filter_map(|message| match message {
                Message::User { text, .. } => Some((Who::User, text.to_string())),
                Message::Assistant(answer) => {
                    let said: Vec<String> = answer
                        .parts
                        .iter()
                        .filter_map(|part| match part {
                            Part::Text { text } => Some(text.to_string()),
                            _ => None,
                        })
                        .collect();
                    (!said.is_empty()).then(|| (Who::Agent, said.join("\n")))
                }
                _ => None,
            })
            .collect()
    }

    fn rewrite_persists(&self) -> bool {
        self.live()
    }

    fn rewrite_ask(&mut self, attempt: u64, prompt: String) {
        let key = self.rewrite_key().unwrap_or_default();
        // Nothing to ask (a fixture): the rewrite fails as a request would.
        if !self.live() {
            return self.later(Box::new(move |s: &mut App, tx: &mut Tx| {
                replied(s, attempt, Err(t!("common.requestFailed").to_owned()), &key, tx);
            }));
        }
        let model = self.selection().model;
        // A cancel only drops the answer: a job runs to its end on its own thread, so the server
        // still finishes this request.
        self.job_async(move |srv| async move {
            let answer = srv.generate_text(&prompt, Some(&model)).await;
            Box::new(move |s: &mut App, tx: &mut Tx| replied(s, attempt, answer, &key, tx)) as Apply
        });
    }

    fn rewrite_apply(&mut self, entry: &Entry, tx: &mut Tx) {
        tx.instant();
        // Select all and insert, so Ctrl+Z still brings the original back.
        let len = self.composer.text.len();
        self.composer.set_selection(0, len);
        self.composer.insert(&entry.text);
        self.composer.set_marks(entry.pills.iter().map(|(r, id)| MarkRange::new(r.clone(), Mark::Pill(id.clone()))).collect());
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

    fn rewrite_fail(&mut self, failure: Failure) {
        let why = match failure {
            Failure::TooLong(Level::High) => t!("rune.composer.rewrite.tooLongHigh").to_owned(),
            Failure::TooLong(_) => t!("rune.composer.rewrite.tooLong").to_owned(),
            Failure::Empty => t!("rune.composer.rewrite.empty").to_owned(),
            Failure::Server(why) => why,
        };
        crate::status_toast::say(self, t!("rune.composer.rewrite.failed").to_owned(), why);
    }

    fn rewrite_done(&mut self) {
        crate::achievements::report::did(self, "reformule");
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
            let due = {
                let shown = &s.kernel.slots.get(&crate::restore::RESTORE).shown;
                s.kernel.slots.get(&REWRITE).due(shown.as_deref(), &s.composer.text)
            };
            if due {
                seen(s);
            }
            false
        });
    }
}
