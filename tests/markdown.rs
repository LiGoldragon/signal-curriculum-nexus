use signal_curriculum_nexus::{
    ModuleIdentity, ModuleKind, ModuleSubject, Number, RenderedDescription, Revision,
    SourceRelativePath, Subversion, Version,
    markdown::{AuthoredModuleName, prelude},
};

fn identity(subversion: i64) -> ModuleIdentity {
    ModuleIdentity {
        module_kind: ModuleKind::Vision,
        module_subject: ModuleSubject("example".into()),
        number: Number {
            version: Version(2),
            subversion: Subversion(subversion),
            revision: Revision(0),
        },
    }
}

#[test]
fn the_same_numeric_point_names_distinct_authored_spellings() {
    let point = identity(0);
    let single_path = SourceRelativePath("vision/example/2.md".into());
    let point_path = SourceRelativePath("vision/example/2.0.0.md".into());
    let single = AuthoredModuleName::from_source(&point, &single_path).unwrap();
    let explicit = AuthoredModuleName::from_source(&point, &point_path).unwrap();
    assert_eq!(single.id(), "vision:example:2");
    assert_eq!(explicit.id(), "vision:example:2.0.0");
    assert_eq!(
        single.opening(None).unwrap(),
        "# { Vision example 2.0.0 }\n\n"
    );
    assert_eq!(
        explicit.opening(None).unwrap(),
        "# { Vision example 2.0.0 }\n\n"
    );
    assert!(AuthoredModuleName::from_source(&identity(1), &single_path).is_none());
    for bad in [
        "/vision/example/2.md",
        "vision/example/../2.md",
        "vision/example/02.md",
        "vision/example/2.1.0.md",
        "vision/example/2.txt",
    ] {
        assert!(AuthoredModuleName::from_source(&point, &SourceRelativePath(bad.into())).is_none());
    }
}

#[test]
fn the_title_holds_three_numbers_without_a_number_wrapper() {
    let point = ModuleIdentity {
        module_kind: ModuleKind::Knowledge,
        module_subject: ModuleSubject("example".into()),
        number: Number {
            version: Version(2),
            subversion: Subversion(3),
            revision: Revision(5),
        },
    };
    let path = SourceRelativePath("knowledge/example/2.3.5.md".into());
    let name = AuthoredModuleName::from_source(&point, &path).unwrap();
    assert_eq!(name.id(), "knowledge:example:2.3.5");
    let opening = name.opening(None).unwrap();
    assert_eq!(opening, "# { Knowledge example 2.3.5 }\n\n");
    assert!(!opening.contains("Number"));
    let legacy = identity(0);
    let legacy_path = SourceRelativePath("vision/example/2.md".into());
    let legacy_name = AuthoredModuleName::from_source(&legacy, &legacy_path).unwrap();
    assert_eq!(legacy_name.id(), "vision:example:2");
    assert!(!legacy_name.opening(None).unwrap().contains("Number"));
}

#[test]
fn the_prelude_and_heading_preserve_exact_framing() {
    let point = identity(0);
    let path = SourceRelativePath("vision/example/2.md".into());
    let name = AuthoredModuleName::from_source(&point, &path).unwrap();
    assert_eq!(
        prelude(&[name.id()]),
        "These are your skills, given here; do not reload them.\n\nModule IDs: vision:example:2"
    );
    let description = "First\r\nsecond\nthird\rfourth\r\n\n";
    let rendered = RenderedDescription(description.into());
    assert_eq!(
        name.opening(Some(&rendered)).unwrap(),
        "# { Vision example 2.0.0 }\n## First second third fourth\n\n"
    );
    assert_eq!(rendered.0, description);
    assert!(
        name.opening(Some(&RenderedDescription(" \t\n".into())))
            .is_none()
    );
}
