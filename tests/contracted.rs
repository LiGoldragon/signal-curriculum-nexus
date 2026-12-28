//! The input greets with the generated contract digest.
use signal::{Contracted, Greeting};
use signal_curriculum_nexus::{DIGEST, Input, LOGOS};

#[test]
fn the_greeting_names_the_generated_contract() {
    assert_eq!(Input::CONTRACT_DIGEST, DIGEST);
    assert_eq!(Input::GREETING, DIGEST);
    assert_eq!(LOGOS, include_str!("../logos/signal.logos"));
}
