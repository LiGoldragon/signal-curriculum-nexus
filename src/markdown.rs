//! Names and framing shared by the Markdown producer and its verifier.
use crate::{ModuleIdentity, ModuleKind, Number, RenderedDescription, SourceRelativePath};

pub const SEGMENT_SEPARATOR: &str = "\n\n";

/// The concrete identity in the spelling of its admitted source name.
pub struct AuthoredModuleName<'a> {
    kind: &'static str,
    subject: &'a str,
    version_spelling: &'a str,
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
        let file_name = path.rsplit('/').next()?;
        let stem = file_name.strip_suffix(".md")?;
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
            ModuleKind::Skill => "Skill",
        };
        let point = format!("{version}.{subversion}.{revision}");
        let version_spelling = if let Some((file_kind, rest)) = stem.split_once(':') {
            let (file_subject, file_version) = rest.split_once(':')?;
            if path.as_str() != file_name
                || file_kind != kind.to_ascii_lowercase()
                || file_subject != subject
                || file_version != point
            {
                return None;
            }
            file_version
        } else {
            let legacy = *subversion == 0 && *revision == 0 && stem == version.to_string();
            if stem != point && !legacy {
                return None;
            }
            stem
        };
        Some(Self {
            kind,
            subject,
            version_spelling,
            number: &identity.number,
        })
    }

    pub fn id(&self) -> String {
        format!(
            "{}:{}:{}",
            self.kind.to_ascii_lowercase(),
            self.subject,
            self.version_spelling
        )
    }

    /// The exact prefix of this module's segment, including its blank line.
    /// The title holds the module's three numbers whichever spelling its
    /// source basename has: a legacy `2.md` is titled `2.0.0`. A blank line
    /// parts the title from the description beneath it.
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
            opening.push_str(SEGMENT_SEPARATOR);
            opening.push_str("## ");
            opening.push_str(&description.heading()?);
        }
        opening.push_str(SEGMENT_SEPARATOR);
        Some(opening)
    }
}

/// The level of a module's own shallowest heading in a prompt: level one is
/// the module's title and level two its description.
const OWN_HEADING_LEVEL: usize = 3;
/// The deepest heading Markdown has.
const DEEPEST_HEADING_LEVEL: usize = 6;

/// A module's rendered text, as its source wrote it, before its opening.
pub struct ModuleBody<'a>(pub &'a str);

/// Text placed under a module's opening.
pub trait Nested {
    /// The text with the module's own headings pushed down together, so
    /// that its shallowest stands at level three; a heading already there
    /// or deeper, and every line of fenced code, are left as written.
    fn nested(&self) -> String;
}

impl Nested for ModuleBody<'_> {
    fn nested(&self) -> String {
        let mut fence: Option<Fence> = None;
        let mut lines = Vec::new();
        for line in self.0.split_inclusive('\n') {
            let content = line.trim_start_matches(' ');
            let indent = &line[..line.len() - content.len()];
            let read = if indent.len() > 3 {
                BodyLine::Other(line)
            } else if let Some(open) = fence {
                if open.closes(content) {
                    fence = None;
                }
                BodyLine::Other(line)
            } else if let Some(opened) = Fence::opening(content) {
                fence = Some(opened);
                BodyLine::Other(line)
            } else {
                BodyLine::read(line, indent.len())
            };
            lines.push(read);
        }
        let shallowest = lines.iter().filter_map(BodyLine::level).min();
        let deeper = shallowest.map_or(0, |level| OWN_HEADING_LEVEL.saturating_sub(level));
        lines.into_iter().map(|line| line.pushed(deeper)).collect()
    }
}

/// An open fence of code: its character and how many of it opened it.
#[derive(Clone, Copy)]
struct Fence {
    character: u8,
    length: usize,
}

impl Fence {
    fn opening(content: &str) -> Option<Self> {
        let character = *content.as_bytes().first()?;
        if !matches!(character, b'`' | b'~') {
            return None;
        }
        let length = content
            .bytes()
            .take_while(|byte| *byte == character)
            .count();
        let information = &content[length..];
        (length >= 3 && !(character == b'`' && information.contains('`')))
            .then_some(Self { character, length })
    }

    fn closes(&self, content: &str) -> bool {
        let length = content
            .bytes()
            .take_while(|byte| *byte == self.character)
            .count();
        length >= self.length && content[length..].trim().is_empty()
    }
}

/// One line of a module's text, read for its heading.
enum BodyLine<'a> {
    Heading {
        indent: &'a str,
        level: usize,
        text: &'a str,
    },
    Other(&'a str),
}

impl<'a> BodyLine<'a> {
    /// A line outside fenced code, its indent at most three spaces.
    fn read(line: &'a str, indent: usize) -> Self {
        let (indent, content) = line.split_at(indent);
        let level = content.bytes().take_while(|byte| *byte == b'#').count();
        let text = &content[level..];
        let closed = text.is_empty() || text.starts_with([' ', '\t', '\r', '\n']);
        if (1..=DEEPEST_HEADING_LEVEL).contains(&level) && closed {
            Self::Heading {
                indent,
                level,
                text,
            }
        } else {
            Self::Other(line)
        }
    }

    fn level(&self) -> Option<usize> {
        match self {
            Self::Heading { level, .. } => Some(*level),
            Self::Other(_) => None,
        }
    }

    fn pushed(self, deeper: usize) -> String {
        match self {
            Self::Heading {
                indent,
                level,
                text,
            } => format!(
                "{indent}{}{text}",
                "#".repeat((level + deeper).min(DEEPEST_HEADING_LEVEL))
            ),
            Self::Other(line) => line.to_owned(),
        }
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
