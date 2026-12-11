//! Curriculum's translator carries each ordinary call to the Nexus as it was
//! read, and writes each answer back as it came, a refusal among them.
#![cfg(feature = "translating")]

use shared_translator::{Caller, ProcessId, UserId};
use signal_curriculum_nexus::{Input, Output, Refusal, RegistryFailure};
use translator_contract::{Answered, Enveloping};

#[test]
fn a_call_is_carried_as_read_and_an_answer_as_it_came() {
    let caller = Caller {
        process_id: ProcessId(17),
        user_id: UserId(23),
    };
    assert_eq!(Input::enveloped(caller, Input::Modules), Input::Modules);
    let refused = Output::Rejected(Refusal::RegistryUnavailable(
        RegistryFailure::RolesUndeclared,
    ));
    assert_eq!(Output::answered(refused.clone()), Ok(refused));
}
