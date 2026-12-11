use sha2::{Digest, Sha256};
use signal_curriculum_nexus::{
    MatchedInput, MatchedOutput, ModuleSelector, SelectorResolution, SelectorStanding,
    matched::{CONTRACT_SOURCE, FRAME_LIMIT, FrameLength, OFFER},
};

#[test]
fn matched_archive_echo_and_frame_boundaries() {
    let selector = ModuleSelector("vision:example:2.3".into());
    let input = MatchedInput::ResolveSelector(selector.clone());
    let output = MatchedOutput::SelectorResolved(SelectorResolution {
        module_selector: selector,
        selector_standing: SelectorStanding::Unheld,
    });
    let query = rkyv::to_bytes::<rkyv::rancor::Error>(&input).unwrap();
    let reply = rkyv::to_bytes::<rkyv::rancor::Error>(&output).unwrap();
    assert_eq!(
        rkyv::from_bytes::<MatchedInput, rkyv::rancor::Error>(&query).unwrap(),
        input
    );
    assert_eq!(
        rkyv::from_bytes::<MatchedOutput, rkyv::rancor::Error>(&reply).unwrap(),
        output
    );
    assert_eq!(&OFFER[..8], b"\0\0\0\0CST1");
    for size in [1, query.len(), reply.len(), FRAME_LIMIT] {
        let prefix = <[u8; 4]>::from(FrameLength::try_from(size).unwrap());
        assert_eq!(u32::from_be_bytes(prefix) as usize, size);
        assert_eq!(usize::from(FrameLength::try_from(prefix).unwrap()), size);
    }
    for size in [0, FRAME_LIMIT as u32 + 1, u32::MAX] {
        assert!(FrameLength::try_from(size.to_be_bytes()).is_err());
    }
}

#[test]
fn offer_fences_the_current_contract() {
    assert_eq!(&OFFER[..8], b"\0\0\0\0CST1");
    assert_eq!(&OFFER[8..], &Sha256::digest(CONTRACT_SOURCE)[..]);
}

#[test]
fn startup_and_selector_refusals_cross_the_matched_archive_whole() {
    use signal_curriculum_nexus::{
        Flow_Data, FlowId, IntegrityFailure, RecordFailure, RecordFault, RegistryFailure,
        RequestFault, SelectorRefusal, Setting, StartupRefusal,
    };

    let selector = ModuleSelector("intent:example:1.2".into());
    let registry = RegistryFailure::Unset(Setting::PsycheRepository);
    let integrity = IntegrityFailure::SelectorOmitted(selector.clone());
    let startup = [
        StartupRefusal::InvalidSelection(RequestFault::Duplicate(selector.clone())),
        StartupRefusal::Unheld(selector.clone()),
        StartupRefusal::RecordMissing(RecordFailure::Flow(Flow_Data {
            flow_id: FlowId("previous".into()),
            record_fault: RecordFault::FileNotText,
        })),
        StartupRefusal::RegistryUnavailable(registry.clone()),
        StartupRefusal::SourceIntegrity(integrity.clone()),
    ];
    let refused_selector = [
        SelectorRefusal::RegistryUnavailable(registry),
        SelectorRefusal::SourceIntegrity(integrity),
    ];
    let outputs = startup
        .into_iter()
        .map(MatchedOutput::StartupRefused)
        .chain(refused_selector.into_iter().map(|refusal| {
            MatchedOutput::SelectorResolved(SelectorResolution {
                module_selector: selector.clone(),
                selector_standing: SelectorStanding::Refused(refusal),
            })
        }));
    for output in outputs {
        let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&output).unwrap();
        assert_eq!(
            rkyv::from_bytes::<MatchedOutput, rkyv::rancor::Error>(&bytes).unwrap(),
            output
        );
    }
}
