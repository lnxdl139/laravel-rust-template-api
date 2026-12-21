use laravel::schedule::{self, Schedule};

use crate::console::tasks::{prune_expired_mfa_records, prune_expired_tokens};

mod inspire;
pub mod make_package;
mod tasks;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule
        .call(prune_expired_mfa_records)
        .name("prune-expired-mfa-records")
        .daily()
        .on_one_runner();
    schedule
        .call(prune_expired_tokens)
        .name("prune-expired-tokens")
        .daily()
        .on_one_runner();
}
