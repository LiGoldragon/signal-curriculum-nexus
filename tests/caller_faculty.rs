#![cfg(feature = "datom")]

use datom_codec::{Actualizing, Budget, Datomizable, Potential};
use protos::{Protosizable, ReaderBudget, Textualizable};
use signal_curriculum_nexus::{CallerFaculty, FacultyDomain, FacultyRole, Input, RoleCallers};

fn budget() -> Budget {
    Budget {
        remaining: 1_048_576,
        reader: ReaderBudget::try_from(1_048_576).unwrap(),
        depth: 0,
        maximum_depth: 1024,
    }
}

#[test]
fn matched_startup_carries_one_edition_without_rewriting_its_selectors() {
    let request = "ComposeMatchedStartup.{ { Design System } Codex [ { notion:edition:0 User } ] [] Some.{ Ethos Second Next } }";
    let input = Potential::<Input>::from(request)
        .actualize(&mut budget())
        .unwrap();
    let Input::ComposeMatchedStartup(selection) = &input else {
        panic!("expected a matched startup");
    };
    let edition = selection.edition_option.as_ref().unwrap();
    assert_eq!(edition.project.0, "Ethos");
    assert_eq!(edition.ordinal, signal_curriculum_nexus::Ordinal::Second);
    assert_eq!(edition.branch_name.0, "Next");
    assert_eq!(
        selection.declared_selector_vector[0].module_selector.0,
        "notion:edition:0"
    );
    let frame = rkyv::to_bytes::<rkyv::rancor::Error>(&input).unwrap();
    assert_eq!(
        rkyv::from_bytes::<Input, rkyv::rancor::Error>(&frame).unwrap(),
        input
    );
}

#[test]
fn startup_and_role_callers_use_only_two_words() {
    let startup =
        Potential::<Input>::from("ComposeStartup.{ { Design System } Claude [] [] [] None }")
            .actualize(&mut budget())
            .unwrap();
    let Input::ComposeStartup(selection) = &startup else {
        panic!("not a startup request");
    };
    let faculty = CallerFaculty {
        faculty_role: FacultyRole("Design".into()),
        faculty_domain: FacultyDomain("System".into()),
    };
    assert_eq!(selection.caller_faculty, faculty);
    let wire = rkyv::to_bytes::<rkyv::rancor::Error>(&startup).unwrap();
    assert_eq!(
        rkyv::from_bytes::<Input, rkyv::rancor::Error>(&wire).unwrap(),
        startup
    );

    let callers = Potential::<RoleCallers>::from("Only.[ { Design System } ]")
        .actualize(&mut budget())
        .unwrap();
    assert_eq!(callers, RoleCallers::Only(vec![faculty]));
    let text = callers.datomize(vec![]).protosize().textualize();
    assert_eq!(
        Potential::<RoleCallers>::from(text)
            .actualize(&mut budget())
            .unwrap(),
        callers
    );
    assert!(
        Potential::<Input>::from("ComposeStartup.{ { Psyche system Fable } Claude [] [] [] None }")
            .actualize(&mut budget())
            .is_err()
    );
    assert!(
        Potential::<RoleCallers>::from("Only.[ { Psyche system Fable } ]")
            .actualize(&mut budget())
            .is_err()
    );
}

#[test]
fn matched_startup_uses_the_same_faculty_name() {
    let matched = Potential::<Input>::from(
        "ComposeMatchedStartup.{ { Operation CriomOS } Codex [] [] None }",
    )
    .actualize(&mut budget())
    .unwrap();
    let Input::ComposeMatchedStartup(selection) = matched else {
        panic!("not a matched startup request");
    };
    assert_eq!(
        selection.caller_faculty.faculty_role,
        FacultyRole("Operation".into())
    );
    assert_eq!(
        selection.caller_faculty.faculty_domain,
        FacultyDomain("CriomOS".into())
    );
    assert!(
        Potential::<Input>::from(
            "ComposeMatchedStartup.{ { Field criomos Sol } Codex [] [] None }",
        )
        .actualize(&mut budget())
        .is_err()
    );
}
