//! Every input and output crosses the wire as an rkyv archive and is read
//! back whole.

use signal_curriculum_nexus::{
    BodySha256, CallerFaculty, ContextPayloadSha256, ContextProvenance, ContextRendering,
    ContextText, DeclaredPlacement, DeclaredSelector, DescriptionPayloadSha256, DescriptionText,
    Effort, FlowId, Input, IntegrityFailure, MarkdownSegment, MatchedStartupSelection, ModelId,
    ModelName, Module, ModuleDescription, ModuleFile, ModuleIdentity, ModuleKind, ModuleReference,
    ModuleSelector, ModuleSubject, Number, Output, Permission, RecordFailure, RecordsPayloadSha256,
    RecordsText, ReferenceVersion, Refusal, RegistryFailure, RenderedDescription, RenderedSha256,
    RepositoryName, RequestFault, ResolvedModule, Revision, RoleCallers, RoleComposition, RoleName,
    RoleSelection, RoleTools, SegmentByteLength, SegmentSha256, SourceRelativePath, SourceRevision,
    SourceRoot, SourceSha256, StartupComposition, StartupPlacement, StartupSelection, Subversion,
    SubversionPrefix, Surface, SystemModules, SystemPayloadSha256, SystemText, Target, Unheld_Data,
    Unrunnable_Data, UserModules, UserPayloadSha256, UserText, Version, WorkRole,
};

fn identity(text: &str) -> ModuleIdentity {
    let mut parts = text.split(':');
    let module_kind = match parts.next().unwrap() {
        "spirit" => ModuleKind("Spirit".into()),
        "intent" => ModuleKind("Intent".into()),
        "vision" => ModuleKind("Vision".into()),
        "knowledge" => ModuleKind("Knowledge".into()),
        "inquiry" => ModuleKind("Inquiry".into()),
        "compensation" => ModuleKind("Compensation".into()),
        "role" => ModuleKind("Role".into()),
        "raw" => ModuleKind("Raw".into()),
        "notion" => ModuleKind("Notion".into()),
        "state" => ModuleKind("State".into()),
        _ => panic!(),
    };
    let module_subject = ModuleSubject(parts.next().unwrap().into());
    let version = Version(parts.next().unwrap().parse().unwrap());
    ModuleIdentity {
        edition_option: None,
        module_kind,
        module_subject,
        number: Number {
            version,
            subversion: Subversion(0),
            revision: Revision(0),
        },
    }
}

fn exact_identity() -> ModuleIdentity {
    ModuleIdentity {
        edition_option: None,
        module_kind: ModuleKind("Vision".into()),
        module_subject: ModuleSubject("flow-nexus".into()),
        number: Number {
            version: Version(2),
            subversion: Subversion(3),
            revision: Revision(5),
        },
    }
}

#[test]
fn an_uneditioned_identity_and_each_edition_survive_the_same_archive() {
    use signal_curriculum_nexus::{BranchName, Edition, Ordinal, Project};

    let legacy = exact_identity();
    let in_edition = |ordinal, branch: &str| ModuleIdentity {
        edition_option: Some(Edition {
            project: Project("Ethos".into()),
            ordinal,
            branch_name: BranchName(branch.into()),
        }),
        ..legacy.clone()
    };
    let modules = vec![
        legacy.clone(),
        in_edition(Ordinal::First, "Main"),
        in_edition(Ordinal::Second, "Main"),
        in_edition(Ordinal::Second, "Next"),
    ];
    assert_eq!(
        modules
            .iter()
            .collect::<std::collections::HashSet<_>>()
            .len(),
        modules.len()
    );
    let output = Output::SkillsResolved(modules);
    let frame = rkyv::to_bytes::<rkyv::rancor::Error>(&output).unwrap();
    assert_eq!(
        rkyv::from_bytes::<Output, rkyv::rancor::Error>(&frame).unwrap(),
        output
    );
}

fn reference(identity: ModuleIdentity) -> ModuleReference {
    ModuleReference {
        module_kind: identity.module_kind,
        module_subject: identity.module_subject,
        reference_version: ReferenceVersion::Exact(identity.number),
    }
}

fn pair() -> ModuleReference {
    ModuleReference {
        module_kind: ModuleKind("Vision".into()),
        module_subject: ModuleSubject("flow-nexus".into()),
        reference_version: ReferenceVersion::Pair(SubversionPrefix {
            version: Version(2),
            subversion: Subversion(3),
        }),
    }
}

fn caller() -> CallerFaculty {
    CallerFaculty {
        faculty_role: signal_curriculum_nexus::FacultyRole("Code".into()),
        faculty_domain: signal_curriculum_nexus::FacultyDomain("ContextModules".into()),
    }
}

fn provenance() -> ContextProvenance {
    ContextProvenance {
        module_identity: identity("spirit:core:0"),
        repository_name: RepositoryName("psyche-belief".into()),
        source_revision: SourceRevision("0".repeat(40)),
        source_relative_path: SourceRelativePath("spirit/core/0.md".into()),
        source_sha256: SourceSha256("a".repeat(64)),
        body_sha256: BodySha256("b".repeat(64)),
        rendered_sha256: RenderedSha256("c".repeat(64)),
        startup_placement: StartupPlacement::System,
        integer: 0,
        context_rendering: ContextRendering::Markdown(MarkdownSegment {
            rendered_description_option: Some(RenderedDescription("Fixture.\n".into())),
            segment_byte_length: SegmentByteLength(27),
            segment_sha256: SegmentSha256("d".repeat(64)),
        }),
    }
}

fn inputs() -> Vec<Input> {
    vec![
        Input::Modules,
        Input::ModulesVerbose,
        Input::ResolveSkills(vec![ModuleReference {
            module_kind: ModuleKind("Spirit".into()),
            module_subject: ModuleSubject("core".into()),
            reference_version: ReferenceVersion::Single(Version(0)),
        }]),
        Input::ResolveSources(vec![
            reference(identity("intent:design:0")),
            reference(identity("vision:ethos:0")),
            reference(identity("notion:harness-nexus:0")),
            reference(identity("state:hosts:0")),
            reference(exact_identity()),
            pair(),
        ]),
        Input::ComposeStartup(StartupSelection {
            edition_option: None,
            caller_faculty: caller(),
            target: Target::Codex,
            system_modules: SystemModules(vec![reference(identity("spirit:core:0"))]),
            user_modules: UserModules(vec![
                reference(identity("knowledge:psyche:0")),
                reference(exact_identity()),
                pair(),
            ]),
            flow_id_vector: vec![FlowId("896bac".into())],
        }),
        Input::ComposeRole(RoleSelection {
            role_name: RoleName("read-trivial".into()),
            surface: Surface::PiAgent,
        }),
        Input::ComposeMatchedStartup(MatchedStartupSelection {
            edition_option: None,
            caller_faculty: caller(),
            target: Target::Claude,
            declared_selector_vector: vec![DeclaredSelector {
                module_selector: ModuleSelector("knowledge:psyche:0".into()),
                startup_placement: StartupPlacement::User,
            }],
            flow_id_vector: vec![FlowId("896bac".into())],
        }),
    ]
}

fn outputs() -> Vec<Output> {
    vec![
        Output::Modules(vec![Module {
            module_identity: identity("spirit:core:0"),
            module_file: ModuleFile("/belief/spirit/core/0.md".into()),
        }]),
        Output::ModulesVerbose(vec![ModuleDescription {
            module: Module {
                module_identity: exact_identity(),
                module_file: ModuleFile("/belief/vision/flow-nexus/2.3.5.md".into()),
            },
            description_text: DescriptionText("A concrete module.".into()),
        }]),
        Output::SkillsResolved(vec![identity("spirit:core:0"), exact_identity()]),
        Output::SourcesResolved(vec![ResolvedModule {
            module_identity: identity("spirit:core:0"),
            repository_name: RepositoryName("psyche-belief".into()),
            source_revision: SourceRevision("0".repeat(40)),
            source_root: SourceRoot("/belief/psyche-belief".into()),
            source_relative_path: SourceRelativePath("spirit/core/0.md".into()),
            declared_placement: DeclaredPlacement("system".into()),
            source_sha256: SourceSha256("a".repeat(64)),
            body_sha256: BodySha256("b".repeat(64)),
            string: "The body.\n".into(),
            string_vector: vec!["intent:design:0".into()],
        }]),
        Output::StartupComposed(StartupComposition {
            system_text: SystemText("system".into()),
            user_text: UserText("user".into()),
            records_text: RecordsText(String::new()),
            system_payload_sha256: SystemPayloadSha256("d".repeat(64)),
            user_payload_sha256: UserPayloadSha256("e".repeat(64)),
            records_payload_sha256: RecordsPayloadSha256("f".repeat(64)),
            context_provenance_vector: vec![
                provenance(),
                ContextProvenance {
                    module_identity: exact_identity(),
                    source_relative_path: SourceRelativePath("vision/flow-nexus/2.3.5.md".into()),
                    startup_placement: StartupPlacement::User,
                    ..provenance()
                },
            ],
        }),
        Output::RoleComposed(RoleComposition {
            role_name: RoleName("read-trivial".into()),
            surface: Surface::ClaudeAgent,
            model_id: ModelId("claude-haiku".into()),
            effort: Effort::Low,
            permission: Permission::Restricted,
            description_text: DescriptionText("Reads.".into()),
            context_text: ContextText("Context.".into()),
            role_tools: RoleTools::Explicit(vec!["Read".into()]),
            role_callers: RoleCallers::Only(vec![caller()]),
            context_provenance_vector: vec![ContextProvenance {
                context_rendering: ContextRendering::SeparateDescription,
                ..provenance()
            }],
            description_payload_sha256: DescriptionPayloadSha256("1".repeat(64)),
            context_payload_sha256: ContextPayloadSha256("2".repeat(64)),
        }),
        Output::Rejected(Refusal::RegistryUnavailable(
            RegistryFailure::RolesUndeclared,
        )),
        Output::Rejected(Refusal::InvalidRequest(RequestFault::InvalidSelector(
            ModuleSelector("vision:example".into()),
        ))),
        Output::Rejected(Refusal::UnknownModule(reference(exact_identity()))),
        Output::Rejected(Refusal::EditionSelection(
            signal_curriculum_nexus::EditionSelectionFailure::UneditionedModule(reference(
                exact_identity(),
            )),
        )),
        Output::Rejected(Refusal::EditionSelection(
            signal_curriculum_nexus::EditionSelectionFailure::ConflictingEditions(reference(
                exact_identity(),
            )),
        )),
        Output::Rejected(Refusal::UnknownRole(RoleSelection {
            role_name: RoleName("unlisted".into()),
            surface: Surface::CodexAgent,
        })),
        Output::Rejected(Refusal::Unheld(Unheld_Data {
            role_selection: RoleSelection {
                role_name: RoleName("book".into()),
                surface: Surface::ClaudeAgent,
            },
            work_role: WorkRole("Publisher".into()),
        })),
        Output::Rejected(Refusal::Unrunnable(Unrunnable_Data {
            role_selection: RoleSelection {
                role_name: RoleName("tester".into()),
                surface: Surface::PiAgent,
            },
            model_name: ModelName("Sonnet".into()),
        })),
        Output::Rejected(Refusal::RecordMissing(RecordFailure::RootUnavailable)),
        Output::Rejected(Refusal::SourceIntegrity(IntegrityFailure::SelectorOmitted(
            ModuleSelector("intent:example:1".into()),
        ))),
    ]
}

#[test]
fn every_input_reads_back_from_its_archive() {
    for input in inputs() {
        let frame = rkyv::to_bytes::<rkyv::rancor::Error>(&input).expect("archive input");
        assert_eq!(
            rkyv::from_bytes::<Input, rkyv::rancor::Error>(&frame).expect("read input"),
            input
        );
    }
}

#[test]
fn every_output_reads_back_from_its_archive() {
    for output in outputs() {
        let frame = rkyv::to_bytes::<rkyv::rancor::Error>(&output).expect("archive output");
        assert_eq!(
            rkyv::from_bytes::<Output, rkyv::rancor::Error>(&frame).expect("read output"),
            output
        );
    }
}

#[test]
fn an_input_frame_is_not_read_as_an_output() {
    let frame = rkyv::to_bytes::<rkyv::rancor::Error>(&Input::ComposeRole(RoleSelection {
        role_name: RoleName("read-trivial".into()),
        surface: Surface::PiAgent,
    }))
    .expect("archive input");
    assert!(rkyv::from_bytes::<Output, rkyv::rancor::Error>(&frame).is_err());
}

#[test]
fn source_refusals_retain_the_operands_reported_by_the_registry() {
    use signal_curriculum_nexus::{
        FrontmatterFault, HeldModule_Data, InvalidSource_Data, MisnamedFile_Data, ModuleFault,
        SourceFailure, SourceFault, SourcePath, VisibilityValue,
    };

    let bad_file = SourceFault::MisnamedFile(MisnamedFile_Data {
        module_selector: ModuleSelector("vision:example:2".into()),
        module_file: ModuleFile("vision/example/three.md".into()),
    });
    let bad_version = SourceFault::NegativeVersion(ReferenceVersion::Exact(Number {
        version: Version(2),
        subversion: Subversion(-1),
        revision: Revision(5),
    }));
    let admission = [bad_version, bad_file].into_iter().map(|source_fault| {
        Refusal::RegistryUnavailable(RegistryFailure::Unreadable(SourceFailure::InvalidSource(
            InvalidSource_Data {
                source_path: SourcePath("modules.datom".into()),
                source_fault,
            },
        )))
    });
    let bad_visibility = ModuleFault::Frontmatter(FrontmatterFault::InvalidVisibility(
        VisibilityValue("either".into()),
    ));
    let bad_name = ModuleFault::NameMismatch(SourceRelativePath("vision/other/2.3.5.md".into()));
    let held = [bad_name, bad_visibility].into_iter().map(|module_fault| {
        Refusal::SourceIntegrity(IntegrityFailure::HeldModule(HeldModule_Data {
            module_identity: exact_identity(),
            module_fault,
        }))
    });
    for refusal in admission.chain(held) {
        let output = Output::Rejected(refusal);
        let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&output).unwrap();
        assert_eq!(
            rkyv::from_bytes::<Output, rkyv::rancor::Error>(&bytes).unwrap(),
            output
        );
    }
}

#[test]
fn an_unobserved_refresh_keeps_the_library_value_whole() {
    use nexus::{Rejection, Unobserved};
    use signal_curriculum_nexus::{InvalidSource_Data, SourceFailure, SourceFault, SourcePath};

    for unobserved in [
        Unobserved::Unsubmitted,
        Unobserved::Rejected(Rejection::Unadmitted),
        Unobserved::Rejected(Rejection::Undecodable),
        Unobserved::Unanswered,
    ] {
        let output = Output::Rejected(Refusal::RegistryUnavailable(RegistryFailure::Unreadable(
            SourceFailure::InvalidSource(InvalidSource_Data {
                source_path: SourcePath("/refresh".into()),
                source_fault: SourceFault::RefreshUnobserved(unobserved),
            }),
        )));
        let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&output).unwrap();
        assert_eq!(
            rkyv::from_bytes::<Output, rkyv::rancor::Error>(&bytes).unwrap(),
            output
        );
    }
}
