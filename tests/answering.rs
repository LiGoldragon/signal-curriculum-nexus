//! An input is answered by position: each lands on its own capability, which
//! yields the output at the input's position or a refusal, any Output.

use signal_curriculum_nexus::{
    Answerable, Answering, CallerFaculty, DeclaredSelector, Input, MatchedStartupComposition,
    MatchedStartupSelection, ModuleIdentity, ModuleKind, ModuleReference, ModuleSelector,
    ModuleSubject, Number, Output, ReferenceVersion, Refusal, RequestFault, ResolvedModule,
    Revision, RoleComposition, RoleName, RoleSelection, StartupComposition, StartupPlacement,
    StartupSelection, Subversion, Surface, Target, Version,
};

/// Answers a major-prefix request with a concrete declaration.
struct Echo;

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

fn reference() -> ModuleReference {
    ModuleReference {
        module_kind: ModuleKind("Spirit".into()),
        module_subject: ModuleSubject("core".into()),
        reference_version: ReferenceVersion::Single(Version(0)),
    }
}

impl Answering for Echo {
    fn modules(&self) -> Result<Vec<signal_curriculum_nexus::Module>, Output> {
        Ok(vec![signal_curriculum_nexus::Module {
            module_identity: identity(),
            module_file: signal_curriculum_nexus::ModuleFile("/belief/spirit/core/0.md".into()),
        }])
    }
    fn modules_verbose(&self) -> Result<Vec<signal_curriculum_nexus::ModuleDescription>, Output> {
        Ok(vec![signal_curriculum_nexus::ModuleDescription {
            module: self.modules()?.pop().unwrap(),
            description_text: signal_curriculum_nexus::DescriptionText("Core module".into()),
        }])
    }
    fn resolve_skills(
        &self,
        module_reference_vector: &Vec<ModuleReference>,
    ) -> Result<Vec<ModuleIdentity>, Output> {
        assert_eq!(module_reference_vector, &[reference()]);
        Ok(vec![identity()])
    }

    fn resolve_sources(
        &self,
        _module_reference_vector: &Vec<ModuleReference>,
    ) -> Result<Vec<ResolvedModule>, Output> {
        Ok(Vec::new())
    }

    fn compose_startup(
        &self,
        _startup_selection: &StartupSelection,
    ) -> Result<StartupComposition, Output> {
        Err(Output::Rejected(Refusal::InvalidRequest(
            RequestFault::NothingSelected,
        )))
    }

    fn compose_role(&self, role_selection: &RoleSelection) -> Result<RoleComposition, Output> {
        Err(Output::Rejected(Refusal::UnknownRole(
            role_selection.clone(),
        )))
    }

    fn compose_matched_startup(
        &self,
        matched_startup_selection: &MatchedStartupSelection,
    ) -> Result<MatchedStartupComposition, Output> {
        Err(Output::Rejected(Refusal::InvalidRequest(
            RequestFault::WrongPlacement(
                matched_startup_selection.declared_selector_vector[0]
                    .module_selector
                    .clone(),
            ),
        )))
    }
}

#[test]
fn each_input_is_answered_by_its_own_capability() {
    let references = vec![reference()];
    assert_eq!(
        Input::ResolveSkills(references.clone()).answer(&Echo),
        Output::SkillsResolved(vec![identity()])
    );
    assert_eq!(
        Input::ResolveSources(references).answer(&Echo),
        Output::SourcesResolved(Vec::new())
    );
    let listed = Echo.modules().unwrap();
    assert_eq!(Input::Modules.answer(&Echo), Output::Modules(listed));
    assert_eq!(
        Input::ModulesVerbose.answer(&Echo),
        Output::ModulesVerbose(Echo.modules_verbose().unwrap())
    );
}

#[test]
fn a_refusal_is_answered_whole() {
    assert_eq!(
        Input::ComposeRole(RoleSelection {
            role_name: RoleName("read-trivial".into()),
            surface: Surface::ClaudeAgent,
        })
        .answer(&Echo),
        Output::Rejected(Refusal::UnknownRole(RoleSelection {
            role_name: RoleName("read-trivial".into()),
            surface: Surface::ClaudeAgent
        }))
    );
}

#[test]
fn a_matched_startup_lands_on_its_own_capability_on_the_ordinary_wire() {
    assert_eq!(
        Input::ComposeMatchedStartup(MatchedStartupSelection {
            edition_option: None,
            caller_faculty: CallerFaculty {
                faculty_role: signal_curriculum_nexus::FacultyRole("Code".into()),
                faculty_domain: signal_curriculum_nexus::FacultyDomain("ContextModules".into()),
            },
            target: Target::Claude,
            declared_selector_vector: vec![DeclaredSelector {
                module_selector: ModuleSelector("spirit:core:0".into()),
                startup_placement: StartupPlacement::System,
            }],
            flow_id_vector: Vec::new(),
        })
        .answer(&Echo),
        Output::Rejected(Refusal::InvalidRequest(RequestFault::WrongPlacement(
            ModuleSelector("spirit:core:0".into())
        )))
    );
}
