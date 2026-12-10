//! Names and framing shared by the Markdown producer and its verifier.
use crate::{ModuleIdentity, ModuleKind, Number, RenderedDescription, SourceRelativePath};

pub const SEGMENT_SEPARATOR: &str = "\n\n";

/// The concrete identity in the spelling of its admitted source basename.
pub struct AuthoredModuleName<'a> {
    kind: &'static str,
    subject: &'a str,
    basename: &'a str,
    number: &'a Number,
}

impl<'a> AuthoredModuleName<'a> {
    pub fn from_source(
        identity: &'a ModuleIdentity,
        source: &'a SourceRelativePath,
    ) -> Option<Self> {
        let path = &source.0;
        if path
            .split('/')
            .any(|component| matches!(component, "" | "." | ".."))
            || path.chars().any(char::is_control)
        {
            return None;
        }
        let basename = path.rsplit('/').next()?.strip_suffix(".md")?;
        let subject = identity.module_subject.0.as_str();
        if subject.is_empty()
            || !subject
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        {
            return None;
        }
        let crate::Number {
            version: crate::Version(version),
            subversion: crate::Subversion(subversion),
            revision: crate::Revision(revision),
        } = &identity.number;
        if [*version, *subversion, *revision]
            .into_iter()
            .any(|component| component < 0)
        {
            return None;
        }
        let point = basename == format!("{version}.{subversion}.{revision}");
        let legacy = *subversion == 0 && *revision == 0 && basename == version.to_string();
        if !point && !legacy {
            return None;
        }
        let kind = match identity.module_kind {
            ModuleKind::Spirit => "Spirit",
            ModuleKind::Intent => "Intent",
            ModuleKind::Vision => "Vision",
            ModuleKind::Knowledge => "Knowledge",
            ModuleKind::Inquiry => "Inquiry",
            ModuleKind::Compensation => "Compensation",
            ModuleKind::Role => "Role",
            ModuleKind::Raw => "Raw",
            ModuleKind::Notion => "Notion",
            ModuleKind::State => "State",
            ModuleKind::Rationale => "Rationale",
        };
        Some(Self {
            kind,
            subject,
            basename,
            number: &identity.number,
        })
    }

    pub fn id(&self) -> String {
        format!(
            "{}:{}:{}",
            self.kind.to_ascii_lowercase(),
            self.subject,
            self.basename
        )
    }

    /// The exact prefix of this module's segment, including its blank line.
    /// The title holds the module's three numbers whichever spelling its
    /// source basename has: a legacy `2.md` is titled `2.0.0`.
    pub fn opening(&self, description: Option<&RenderedDescription>) -> Option<String> {
        let mut opening = format!(
            "# {{ {} {} {}.{}.{} }}",
            self.kind,
            self.subject,
            self.number.version.0,
            self.number.subversion.0,
            self.number.revision.0
        );
        if let Some(description) = description {
            opening.push_str("\n## ");
            opening.push_str(&description.heading()?);
        }
        opening.push_str(SEGMENT_SEPARATOR);
        Some(opening)
    }
}

/// The common opening, without a final newline; separators are not hashed as
/// part of a segment. Each caller defines how its empty placement is rendered.
pub fn prelude(ids: &[String]) -> String {
    format!(
        "These are your skills, given here; do not reload them.\n\nModule IDs: {}",
        ids.join(", ")
    )
}

impl RenderedDescription {
    /// Convert only line breaks for the single ATX heading. The value
    /// itself is still the exact target-rendered description.
    pub fn heading(&self) -> Option<String> {
        if self.0.trim().is_empty() {
            return None;
        }
        Some(
            self.0
                .trim_end_matches(['\r', '\n'])
                .replace("\r\n", "\n")
                .replace(['\r', '\n'], " "),
        )
    }
}
