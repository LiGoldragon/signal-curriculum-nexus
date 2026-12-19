//! Under the datom feature, an input is read from the text a CLI is given,
//! and an output is written as the text a CLI prints.
#![cfg(feature = "datom")]

use datom_codec::{Actualizing, Budget, Datomizable, Potential};
use protos::{Protosizable, ReaderBudget, Textualizable};
use signal_curriculum_nexus::{
    DescriptionText, Input, Module, ModuleDescription, ModuleFile, ModuleIdentity, ModuleKind,
    ModuleReference, ModuleSubject, Number, Output, ReferenceVersion, Revision, RoleName,
    RoleSelection, Subversion, SubversionPrefix, Surface, Version,
};

fn identity() -> ModuleIdentity {
    ModuleIdentity {
        edition_option: None,
        module_kind: ModuleKind("Spirit".into()),
        module_subject: ModuleSubject("core".into()),
        number: Number {
            version: Version(0),
            subversion: Subversion(0),
            revision: Revision(0),
        },
    }
}

fn budget() -> Budget {
    Budget {
        remaining: 1_048_576,
        reader: ReaderBudget::try_from(1_048_576).expect("a constant reader budget"),
        depth: 0,
        maximum_depth: 1024,
    }
}

#[test]
fn module_identity_text_keeps_the_numeric_version_beside_the_optional_edition() {
    let none = "{ Notion edition { 0 4 0 } None }";
    let present = "{ Notion edition { 0 4 0 } Some.{ Ethos Second Next } }";
    let read = |text: &str| {
        Potential::<ModuleIdentity>::from(text)
            .actualize(&mut budget())
            .unwrap()
    };
    let legacy = read(none);
    let edited = read(present);
    assert_eq!(legacy.number, edited.number);
    assert_eq!(legacy.module_kind, edited.module_kind);
    assert_eq!(legacy.module_subject, edited.module_subject);
    assert!(legacy.edition_option.is_none());
    assert_eq!(
        edited.edition_option.as_ref().unwrap().ordinal,
        signal_curriculum_nexus::Ordinal::Second
    );
    assert_ne!(legacy, edited);
    for actual in [legacy, edited] {
        assert_eq!(
            read(&actual.datomize(vec![]).protosize().textualize()),
            actual
        );
    }
}

#[test]
fn an_input_is_read_from_its_text() {
    assert_eq!(
        Potential::<Input>::from("ComposeRole.{ read-trivial ClaudeAgent }")
            .actualize(&mut budget())
            .expect("an input"),
        Input::ComposeRole(RoleSelection {
            role_name: RoleName("read-trivial".into()),
            surface: Surface::ClaudeAgent,
        })
    );
    assert_eq!(
        Potential::<Input>::from("ResolveSkills.[ { Spirit core Single.0 } ]")
            .actualize(&mut budget())
            .expect("an input"),
        Input::ResolveSkills(vec![ModuleReference {
            module_kind: ModuleKind("Spirit".into()),
            module_subject: ModuleSubject("core".into()),
            reference_version: ReferenceVersion::Single(Version(0)),
        }])
    );
}

#[test]
fn state_can_be_requested_as_an_on_demand_source() {
    let input = Potential::<Input>::from("ResolveSources.[ { State hosts Single.0 } ]")
        .actualize(&mut budget())
        .expect("a State source request");
    assert_eq!(
        input,
        Input::ResolveSources(vec![ModuleReference {
            module_kind: ModuleKind("State".into()),
            module_subject: ModuleSubject("hosts".into()),
            reference_version: ReferenceVersion::Single(Version(0)),
        }])
    );
}

#[test]
fn an_output_is_written_as_its_text() {
    let output = Output::SkillsResolved(vec![identity()]);
    let text = output.datomize(vec![]).protosize().textualize();
    assert!(text.contains("{ 0 0 0 }"), "{text}");
    assert_eq!(
        Potential::<Output>::from(text)
            .actualize(&mut budget())
            .unwrap(),
        output
    );
}

#[test]
fn listing_inputs_and_empty_outputs_are_typed() {
    assert_eq!(
        Potential::<Input>::from("Modules")
            .actualize(&mut budget())
            .unwrap(),
        Input::Modules
    );
    assert_eq!(
        Potential::<Input>::from("ModulesVerbose")
            .actualize(&mut budget())
            .unwrap(),
        Input::ModulesVerbose
    );
    assert_eq!(
        Output::Modules(Vec::new())
            .datomize(vec![])
            .protosize()
            .textualize(),
        "Modules.[]"
    );
    assert_eq!(
        Output::ModulesVerbose(Vec::new())
            .datomize(vec![])
            .protosize()
            .textualize(),
        "ModulesVerbose.[]"
    );
}

#[test]
fn listing_records_preserve_concrete_identity_and_authored_file() {
    let legacy_file = Module {
        module_identity: identity(),
        module_file: ModuleFile("/belief/spirit/core/0.md".into()),
    };
    let explicit_file = ModuleDescription {
        module: Module {
            module_identity: ModuleIdentity {
                edition_option: None,
                module_kind: ModuleKind("Vision".into()),
                module_subject: ModuleSubject("topic".into()),
                number: Number {
                    version: Version(2),
                    subversion: Subversion(3),
                    revision: Revision(5),
                },
            },
            module_file: ModuleFile("/belief/vision/topic/2.3.5.md".into()),
        },
        description_text: DescriptionText("A concrete module.".into()),
    };
    for (output, number, file) in [
        (
            Output::Modules(vec![legacy_file]),
            "{ 0 0 0 }",
            "/belief/spirit/core/0.md",
        ),
        (
            Output::ModulesVerbose(vec![explicit_file]),
            "{ 2 3 5 }",
            "/belief/vision/topic/2.3.5.md",
        ),
    ] {
        let text = output.datomize(vec![]).protosize().textualize();
        assert!(text.contains(number) && text.contains(file), "{text}");
        assert_eq!(
            Potential::<Output>::from(text)
                .actualize(&mut budget())
                .unwrap(),
            output
        );
    }
}

#[test]
fn notion_identity_round_trips_text_and_signal() {
    let input = Potential::<Input>::from("ResolveSources.[ { Notion harness-nexus Single.0 } ]")
        .actualize(&mut budget())
        .unwrap();
    let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&input).unwrap();
    assert_eq!(
        rkyv::from_bytes::<Input, rkyv::rancor::Error>(&bytes).unwrap(),
        input
    );
    match input {
        Input::ResolveSources(modules) => {
            assert_eq!(modules[0].module_kind, ModuleKind("Notion".into()))
        }
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn exact_request_round_trips_datom_with_all_components() {
    let input = Potential::<Input>::from("ResolveSkills.[ { Vision flow-nexus Exact.{ 2 3 5 } } ]")
        .actualize(&mut budget())
        .unwrap();
    assert_eq!(
        input,
        Input::ResolveSkills(vec![ModuleReference {
            module_kind: ModuleKind("Vision".into()),
            module_subject: ModuleSubject("flow-nexus".into()),
            reference_version: ReferenceVersion::Exact(Number {
                version: Version(2),
                subversion: Subversion(3),
                revision: Revision(5),
            }),
        }])
    );
    let text = input.datomize(vec![]).protosize().textualize();
    assert!(text.contains("Exact.{ 2 3 5 }"), "{text}");
    assert_eq!(
        Potential::<Input>::from(text)
            .actualize(&mut budget())
            .unwrap(),
        input
    );
}

#[test]
fn removed_and_malformed_selectors_refuse_as_datom() {
    for version in [
        "Pair.{ 2 }",
        "Pair.{ 2 3 5 }",
        "Single.2.3.5",
        "Span.{ 2 3 }",
        "All",
        "all",
        "Triple.{ 2 3 5 }",
        "Exact.{ 2 3 }",
        "Exact.{ 2 3 5 7 }",
    ] {
        let text = format!("ResolveSkills.[ {{ Vision flow-nexus {version} }} ]");
        assert!(
            Potential::<Input>::from(text)
                .actualize(&mut budget())
                .is_err(),
            "{version}"
        );
    }
}

#[test]
fn pair_is_a_reference_not_a_declaration_or_result() {
    let reference = "{ Vision flow-nexus Pair.{ 2 3 } }";
    let actual = Potential::<ModuleReference>::from(reference)
        .actualize(&mut budget())
        .unwrap();
    assert_eq!(
        actual,
        ModuleReference {
            module_kind: ModuleKind("Vision".into()),
            module_subject: ModuleSubject("flow-nexus".into()),
            reference_version: ReferenceVersion::Pair(SubversionPrefix {
                version: Version(2),
                subversion: Subversion(3),
            }),
        }
    );
    assert_eq!(
        Potential::<ModuleReference>::from(actual.datomize(vec![]).protosize().textualize())
            .actualize(&mut budget())
            .unwrap(),
        actual,
    );
    assert!(
        Potential::<ModuleIdentity>::from(reference)
            .actualize(&mut budget())
            .is_err()
    );
    let reply = format!("SkillsResolved.[ {reference} ]");
    assert!(
        Potential::<Output>::from(reply)
            .actualize(&mut budget())
            .is_err()
    );
}

#[test]
fn rationale_source_request_round_trips_text_and_signal() {
    let input =
        Potential::<Input>::from("ResolveSources.[ { Rationale representation Single.0 } ]")
            .actualize(&mut budget())
            .unwrap();
    assert_eq!(
        input,
        Input::ResolveSources(vec![ModuleReference {
            module_kind: ModuleKind("Rationale".into()),
            module_subject: ModuleSubject("representation".into()),
            reference_version: ReferenceVersion::Single(Version(0)),
        }])
    );
    let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&input).unwrap();
    assert_eq!(
        rkyv::from_bytes::<Input, rkyv::rancor::Error>(&bytes).unwrap(),
        input
    );
}

#[test]
fn a_refusal_has_datom_vocabulary_instead_of_a_reason_string() {
    use signal_curriculum_nexus::{Flow_Data, FlowId, RecordFailure, RecordFault, Refusal};

    let text = "Rejected.RecordMissing.Flow.{ predecessor FileNotText }";
    let reply = Output::Rejected(Refusal::RecordMissing(RecordFailure::Flow(Flow_Data {
        flow_id: FlowId("predecessor".into()),
        record_fault: RecordFault::FileNotText,
    })));
    assert_eq!(
        Potential::<Output>::from(text)
            .actualize(&mut budget())
            .unwrap(),
        reply
    );
    let written = reply.datomize(vec![]).protosize().textualize();
    assert_eq!(written, text);
    assert!(
        Potential::<Output>::from("Rejected.«record missing: predecessor»")
            .actualize(&mut budget())
            .is_err()
    );
}

#[test]
fn undeclared_roles_are_a_registry_refusal_in_text() {
    use signal_curriculum_nexus::{Refusal, RegistryFailure};

    let text = "Rejected.RegistryUnavailable.RolesUndeclared";
    let reply = Output::Rejected(Refusal::RegistryUnavailable(
        RegistryFailure::RolesUndeclared,
    ));
    assert_eq!(
        Potential::<Output>::from(text)
            .actualize(&mut budget())
            .unwrap(),
        reply
    );
    assert_eq!(reply.datomize(vec![]).protosize().textualize(), text);
}

#[test]
fn a_packet_its_table_cannot_place_is_refused_in_text() {
    use signal_curriculum_nexus::{
        ModelName, Refusal, RoleName, RoleSelection, Surface, Unheld_Data, Unrunnable_Data,
        WorkRole,
    };

    let unrunnable = "Rejected.Unrunnable.{ { tester CodexAgent } Sonnet }";
    let unheld = "Rejected.Unheld.{ { book ClaudeAgent } Publisher }";
    let replies = [
        (
            unrunnable,
            Output::Rejected(Refusal::Unrunnable(Unrunnable_Data {
                role_selection: RoleSelection {
                    role_name: RoleName("tester".into()),
                    surface: Surface::CodexAgent,
                },
                model_name: ModelName("Sonnet".into()),
            })),
        ),
        (
            unheld,
            Output::Rejected(Refusal::Unheld(Unheld_Data {
                role_selection: RoleSelection {
                    role_name: RoleName("book".into()),
                    surface: Surface::ClaudeAgent,
                },
                work_role: WorkRole("Publisher".into()),
            })),
        ),
    ];
    for (text, reply) in replies {
        assert_eq!(
            Potential::<Output>::from(text)
                .actualize(&mut budget())
                .unwrap(),
            reply
        );
        let written = reply.datomize(vec![]).protosize().textualize();
        assert_eq!(
            Potential::<Output>::from(written)
                .actualize(&mut budget())
                .unwrap(),
            reply
        );
    }
}
