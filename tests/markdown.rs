use signal_curriculum_nexus::{
    ModuleIdentity, ModuleKind, ModuleSubject, Number, RenderedDescription, Revision,
    SourceRelativePath, Subversion, Version,
    markdown::{AuthoredModuleName, ModuleBody, Nested, prelude},
};

fn identity(subversion: i64) -> ModuleIdentity {
    ModuleIdentity {
        edition_option: None,
        module_kind: ModuleKind("Vision".into()),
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
        edition_option: None,
        module_kind: ModuleKind("Knowledge".into()),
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
        "# { Vision example 2.0.0 }\n\n## First second third fourth\n\n"
    );
    assert_eq!(rendered.0, description);
    assert!(
        name.opening(Some(&RenderedDescription(" \t\n".into())))
            .is_none()
    );
}

#[test]
fn a_module_s_own_headings_stand_at_level_three_or_deeper() {
    let body = "Opening line.\n\n# Top\n\nText.\n\n## Under\n\n```sh\n# a shell comment\n```\n\n   ### Indented\n#not a heading\n";
    assert_eq!(
        ModuleBody(body).nested(),
        "Opening line.\n\n### Top\n\nText.\n\n#### Under\n\n```sh\n# a shell comment\n```\n\n   ##### Indented\n#not a heading\n"
    );
}

#[test]
fn a_module_whose_headings_already_stand_deep_enough_is_unchanged() {
    let body = "### Already\n\n#### Deeper\n";
    assert_eq!(ModuleBody(body).nested(), body);
    let plain = "No heading at all.\n";
    assert_eq!(ModuleBody(plain).nested(), plain);
}

#[test]
fn headings_are_pushed_down_together_and_never_past_level_six() {
    assert_eq!(
        ModuleBody("## Two\n##### Five\n###### Six\n").nested(),
        "### Two\n###### Five\n###### Six\n"
    );
}

#[test]
fn fenced_code_is_left_as_written_until_its_own_fence_closes_it() {
    let body =
        "````markdown\n# inside\n```\n# still inside\n````\n# Outside\n~~~\n# tilde inside\n~~~\n";
    assert_eq!(
        ModuleBody(body).nested(),
        "````markdown\n# inside\n```\n# still inside\n````\n### Outside\n~~~\n# tilde inside\n~~~\n"
    );
}

#[test]
fn line_endings_and_closed_headings_are_kept() {
    assert_eq!(
        ModuleBody("# Title #\r\nText\r\n#\n").nested(),
        "### Title #\r\nText\r\n###\n"
    );
}
