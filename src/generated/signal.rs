#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    unused_extern_crates,
    clippy::type_complexity
)]
#[rustfmt::skip]
extern crate alloc;
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct ModuleKind(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for ModuleKind {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Version(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Subversion(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Revision(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Number {
    pub version: Version,
    pub subversion: Subversion,
    pub revision: Revision,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ModuleIdentity {
    pub module_kind: ModuleKind,
    pub module_subject: ModuleSubject,
    pub number: Number,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ModuleReference {
    pub module_kind: ModuleKind,
    pub module_subject: ModuleSubject,
    pub reference_version: ReferenceVersion,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum ReferenceVersion {
    Single(Version),
    Pair(SubversionPrefix),
    Exact(Number),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct SubversionPrefix {
    pub version: Version,
    pub subversion: Subversion,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct ModuleFile(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for ModuleFile {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Module {
    pub module_identity: ModuleIdentity,
    pub module_file: ModuleFile,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ModuleDescription {
    pub module: Module,
    pub description_text: DescriptionText,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct RepositoryName(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for RepositoryName {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct SourceRevision(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for SourceRevision {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct SourceRoot(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for SourceRoot {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct SourceRelativePath(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for SourceRelativePath {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct ModuleSubject(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for ModuleSubject {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct DeclaredPlacement(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for DeclaredPlacement {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct SourceSha256(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for SourceSha256 {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct BodySha256(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for BodySha256 {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct RenderedSha256(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for RenderedSha256 {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct RenderedDescription(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for RenderedDescription {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct SegmentByteLength(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct SegmentSha256(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for SegmentSha256 {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct MarkdownSegment {
    pub rendered_description_option: core::option::Option<RenderedDescription>,
    pub segment_byte_length: SegmentByteLength,
    pub segment_sha256: SegmentSha256,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum ContextRendering {
    SeparateDescription,
    Markdown(MarkdownSegment),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Target {
    Claude,
    Codex,
    Pi,
    OpenCode,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct FacultyRole(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for FacultyRole {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct FacultyDomain(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for FacultyDomain {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct CallerFaculty {
    pub faculty_role: FacultyRole,
    pub faculty_domain: FacultyDomain,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum StartupPlacement {
    System,
    User,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct SystemModules(pub alloc::vec::Vec<ModuleReference>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct UserModules(pub alloc::vec::Vec<ModuleReference>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct FlowId(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for FlowId {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct SystemText(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for SystemText {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct UserText(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for UserText {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct RecordsText(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for RecordsText {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct SystemPayloadSha256(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for SystemPayloadSha256 {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct UserPayloadSha256(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for UserPayloadSha256 {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct RecordsPayloadSha256(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for RecordsPayloadSha256 {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct StartupSelection {
    pub caller_faculty: CallerFaculty,
    pub target: Target,
    pub system_modules: SystemModules,
    pub user_modules: UserModules,
    pub flow_id_vector: alloc::vec::Vec<FlowId>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ContextProvenance {
    pub module_identity: ModuleIdentity,
    pub repository_name: RepositoryName,
    pub source_revision: SourceRevision,
    pub source_relative_path: SourceRelativePath,
    pub source_sha256: SourceSha256,
    pub body_sha256: BodySha256,
    pub rendered_sha256: RenderedSha256,
    pub startup_placement: StartupPlacement,
    pub integer: i64,
    pub context_rendering: ContextRendering,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct StartupComposition {
    pub system_text: SystemText,
    pub user_text: UserText,
    pub records_text: RecordsText,
    pub system_payload_sha256: SystemPayloadSha256,
    pub user_payload_sha256: UserPayloadSha256,
    pub records_payload_sha256: RecordsPayloadSha256,
    pub context_provenance_vector: alloc::vec::Vec<ContextProvenance>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ResolvedModule {
    pub module_identity: ModuleIdentity,
    pub repository_name: RepositoryName,
    pub source_revision: SourceRevision,
    pub source_root: SourceRoot,
    pub source_relative_path: SourceRelativePath,
    pub declared_placement: DeclaredPlacement,
    pub source_sha256: SourceSha256,
    pub body_sha256: BodySha256,
    pub string: alloc::string::String,
    pub string_vector: alloc::vec::Vec<alloc::string::String>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct RoleName(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for RoleName {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct ModelId(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for ModelId {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct ModelName(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for ModelName {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct WorkRole(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for WorkRole {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct DescriptionText(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for DescriptionText {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct ContextText(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for ContextText {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct DescriptionPayloadSha256(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for DescriptionPayloadSha256 {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct ContextPayloadSha256(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for ContextPayloadSha256 {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Permission {
    Restricted,
    Unrestricted,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Effort {
    Low,
    Medium,
    High,
    Xhigh,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Surface {
    ClaudeAgent,
    CodexAgent,
    PiAgent,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum RoleTools {
    Inherit,
    Explicit(alloc::vec::Vec<alloc::string::String>),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum RoleCallers {
    Any,
    Only(alloc::vec::Vec<CallerFaculty>),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct RoleSelection {
    pub role_name: RoleName,
    pub surface: Surface,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct RoleComposition {
    pub role_name: RoleName,
    pub surface: Surface,
    pub model_id: ModelId,
    pub effort: Effort,
    pub permission: Permission,
    pub description_text: DescriptionText,
    pub context_text: ContextText,
    pub role_tools: RoleTools,
    pub role_callers: RoleCallers,
    pub context_provenance_vector: alloc::vec::Vec<ContextProvenance>,
    pub description_payload_sha256: DescriptionPayloadSha256,
    pub context_payload_sha256: ContextPayloadSha256,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct ModuleSelector(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for ModuleSelector {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct DeclaredSelector {
    pub module_selector: ModuleSelector,
    pub startup_placement: StartupPlacement,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct MatchedStartupSelection {
    pub caller_faculty: CallerFaculty,
    pub target: Target,
    pub declared_selector_vector: alloc::vec::Vec<DeclaredSelector>,
    pub flow_id_vector: alloc::vec::Vec<FlowId>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct SelectorOrdinal(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct PlacementOrdinal(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct CompositionOrdinal(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct SelectorMapping {
    pub selector_ordinal: SelectorOrdinal,
    pub startup_placement: StartupPlacement,
    pub placement_ordinal: PlacementOrdinal,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct NativePartText(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for NativePartText {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct NativePartSha256(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for NativePartSha256 {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct NativePart {
    pub native_part_text: NativePartText,
    pub native_part_sha256: NativePartSha256,
    pub composition_ordinal: CompositionOrdinal,
    pub context_provenance: ContextProvenance,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct SystemParts(pub alloc::vec::Vec<NativePart>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct UserParts(pub alloc::vec::Vec<NativePart>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct MatchedStartupComposition {
    pub matched_startup_selection: MatchedStartupSelection,
    pub system_parts: SystemParts,
    pub user_parts: UserParts,
    pub selector_mapping_vector: alloc::vec::Vec<SelectorMapping>,
    pub records_text: RecordsText,
    pub system_payload_sha256: SystemPayloadSha256,
    pub user_payload_sha256: UserPayloadSha256,
    pub records_payload_sha256: RecordsPayloadSha256,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Unheld_Data {
    pub role_selection: RoleSelection,
    pub work_role: WorkRole,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Unrunnable_Data {
    pub role_selection: RoleSelection,
    pub model_name: ModelName,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Refusal {
    RegistryUnavailable(RegistryFailure),
    InvalidRequest(RequestFault),
    UnknownModule(ModuleReference),
    UnknownRole(RoleSelection),
    Unheld(Unheld_Data),
    Unrunnable(Unrunnable_Data),
    RecordMissing(RecordFailure),
    SourceIntegrity(IntegrityFailure),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct SourcePath(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for SourcePath {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Diagnostic(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for Diagnostic {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct FrontmatterKey(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for FrontmatterKey {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct VisibilityValue(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for VisibilityValue {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum RegistryFailure {
    InvalidRoles(RoleFault),
    Unreadable(SourceFailure),
    RolesUndeclared,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct InvalidSource_Data {
    pub source_path: SourcePath,
    pub source_fault: SourceFault,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct UnheldDependency_Data {
    pub module_identity: ModuleIdentity,
    pub module_selector: ModuleSelector,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum SourceFailure {
    InvalidSource(InvalidSource_Data),
    DuplicateModule(ModuleIdentity),
    UnheldDependency(UnheldDependency_Data),
    DependencyCycle(ModuleIdentity),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct SharedSourceFile_Data {
    pub first_module_selector: ModuleSelector,
    pub second_module_selector: ModuleSelector,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct MisnamedFile_Data {
    pub module_selector: ModuleSelector,
    pub module_file: ModuleFile,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum SourceFault {
    Unreadable(Diagnostic),
    RefreshFailed,
    RefreshUnstartable(Diagnostic),
    RefreshUnobserved(nexus::Unobserved),
    DetachedHead,
    UnbornBranch,
    InvalidRevision,
    OverlappingRoots,
    DeclarationsNotFile,
    DeclarationsUnparsable(Diagnostic),
    DeclarationsUnsupported,
    NegativeVersion(ReferenceVersion),
    SharedSourceFile(SharedSourceFile_Data),
    MisnamedFile(MisnamedFile_Data),
    Authored(ModuleFault),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct HeldModule_Data {
    pub module_identity: ModuleIdentity,
    pub module_fault: ModuleFault,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum IntegrityFailure {
    HeldModule(HeldModule_Data),
    Closure(SourceFailure),
    TooManyModules,
    SelectorOmitted(ModuleSelector),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum ModuleFault {
    Unreadable(Diagnostic),
    SourceChanged,
    OutsideRoots,
    Frontmatter(FrontmatterFault),
    Description(DescriptionFault),
    Template(TemplateFault),
    NameMismatch(SourceRelativePath),
    InvalidMarkdownDescription,
    SegmentTooLarge,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum FrontmatterFault {
    Unterminated,
    EmptyBody,
    DuplicateVisibility,
    InvalidVisibility(VisibilityValue),
    UnsupportedContinuation,
    UnsupportedSyntax,
    DuplicateKey,
    UnsupportedKey(FrontmatterKey),
    OrphanContinuation,
    DuplicateDescription,
    DependenciesNotList,
    InvalidDependency,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum DescriptionFault {
    BlockOrCollection,
    TrailingTokens,
    UnterminatedEscape,
    ShortUnicodeEscape,
    InvalidUnicodeEscape,
    InvalidUnicodeScalar,
    UnsupportedEscape,
    UnterminatedQuote,
    ContinuedQuote,
    BlockStyle,
    BlockHeaderSuffix,
    BlockHeader,
    InsufficientIndentation,
    OverindentedFirstLine,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum TemplateFault {
    ElseWithoutCondition,
    DuplicateElse,
    EndifWithoutCondition,
    UnsupportedDirective,
    UnresolvedVariable,
    Unterminated,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum RequestFault {
    InvalidCallerFaculty,
    InvalidReference(ModuleReference),
    InvalidSelector(ModuleSelector),
    Duplicate(ModuleSelector),
    WrongPlacement(ModuleSelector),
    NothingSelected,
    NoSystemModule,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Flow_Data {
    pub flow_id: FlowId,
    pub record_fault: RecordFault,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum RecordFailure {
    RootUnavailable,
    Flow(Flow_Data),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum RecordFault {
    InvalidFlowId,
    NoFlowDirectory,
    OutsideRoot,
    TopicUnreadable,
    TopicNotDirectory,
    FileUnreadable,
    FileNotRegular,
    FileChanged,
    FileNotText,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum RoleFault {
    InvalidMetadata,
    InvalidModuleId,
    DuplicateModuleId,
    EmptyContext,
    InvalidTool,
    EmptyCallers,
    InvalidCaller,
    UnresolvedDescription,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Input {
    Modules,
    ModulesVerbose,
    ResolveSkills(alloc::vec::Vec<ModuleReference>),
    ResolveSources(alloc::vec::Vec<ModuleReference>),
    ComposeStartup(StartupSelection),
    ComposeRole(RoleSelection),
    ComposeMatchedStartup(MatchedStartupSelection),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Output {
    Modules(alloc::vec::Vec<Module>),
    ModulesVerbose(alloc::vec::Vec<ModuleDescription>),
    SkillsResolved(alloc::vec::Vec<ModuleIdentity>),
    SourcesResolved(alloc::vec::Vec<ResolvedModule>),
    StartupComposed(StartupComposition),
    RoleComposed(RoleComposition),
    MatchedStartupComposed(MatchedStartupComposition),
    Rejected(Refusal),
}
#[rustfmt::skip]
#[allow(clippy::result_large_err, clippy::ptr_arg, clippy::borrowed_box)]
pub trait Answering {
    fn modules(&self) -> core::result::Result<alloc::vec::Vec<Module>, Output>;
    fn modules_verbose(
        &self,
    ) -> core::result::Result<alloc::vec::Vec<ModuleDescription>, Output>;
    fn resolve_skills(
        &self,
        module_reference_vector: &alloc::vec::Vec<ModuleReference>,
    ) -> core::result::Result<alloc::vec::Vec<ModuleIdentity>, Output>;
    fn resolve_sources(
        &self,
        module_reference_vector: &alloc::vec::Vec<ModuleReference>,
    ) -> core::result::Result<alloc::vec::Vec<ResolvedModule>, Output>;
    fn compose_startup(
        &self,
        startup_selection: &StartupSelection,
    ) -> core::result::Result<StartupComposition, Output>;
    fn compose_role(
        &self,
        role_selection: &RoleSelection,
    ) -> core::result::Result<RoleComposition, Output>;
    fn compose_matched_startup(
        &self,
        matched_startup_selection: &MatchedStartupSelection,
    ) -> core::result::Result<MatchedStartupComposition, Output>;
}
#[rustfmt::skip]
pub trait Answerable {
    type Answer;
    fn answer<Nexus: Answering>(&self, nexus: &Nexus) -> Self::Answer;
}
#[rustfmt::skip]
impl Answerable for Input {
    type Answer = Output;
    fn answer<Nexus: Answering>(&self, nexus: &Nexus) -> Output {
        match self {
            Input::Modules => {
                nexus.modules().map_or_else(|refusal| refusal, Output::Modules)
            }
            Input::ModulesVerbose => {
                nexus
                    .modules_verbose()
                    .map_or_else(|refusal| refusal, Output::ModulesVerbose)
            }
            Input::ResolveSkills(carried) => {
                nexus
                    .resolve_skills(carried)
                    .map_or_else(|refusal| refusal, Output::SkillsResolved)
            }
            Input::ResolveSources(carried) => {
                nexus
                    .resolve_sources(carried)
                    .map_or_else(|refusal| refusal, Output::SourcesResolved)
            }
            Input::ComposeStartup(carried) => {
                nexus
                    .compose_startup(carried)
                    .map_or_else(|refusal| refusal, Output::StartupComposed)
            }
            Input::ComposeRole(carried) => {
                nexus
                    .compose_role(carried)
                    .map_or_else(|refusal| refusal, Output::RoleComposed)
            }
            Input::ComposeMatchedStartup(carried) => {
                nexus
                    .compose_matched_startup(carried)
                    .map_or_else(|refusal| refusal, Output::MatchedStartupComposed)
            }
        }
    }
}
#[rustfmt::skip]
impl ::signal::Contracted for ModuleKind {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-5298590554553998433i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Version {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-3428985692477899196i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Subversion {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(7031321725252144352i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Revision {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(4292311678592339809i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Number {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-979714331489042116i64),
        &[
            <Version as ::signal::Contracted>::CONTRACT_DIGEST,
            <Subversion as ::signal::Contracted>::CONTRACT_DIGEST,
            <Revision as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for ModuleIdentity {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-7983640250039335927i64),
        &[
            <ModuleKind as ::signal::Contracted>::CONTRACT_DIGEST,
            <ModuleSubject as ::signal::Contracted>::CONTRACT_DIGEST,
            <Number as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for ModuleReference {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(6904342028925002940i64),
        &[
            <ModuleKind as ::signal::Contracted>::CONTRACT_DIGEST,
            <ModuleSubject as ::signal::Contracted>::CONTRACT_DIGEST,
            <ReferenceVersion as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for ReferenceVersion {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(7186132677668901121i64),
        &[
            <Version as ::signal::Contracted>::CONTRACT_DIGEST,
            <SubversionPrefix as ::signal::Contracted>::CONTRACT_DIGEST,
            <Number as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for SubversionPrefix {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(7034794099018939182i64),
        &[
            <Version as ::signal::Contracted>::CONTRACT_DIGEST,
            <Subversion as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for ModuleFile {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-702928150829281717i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Module {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(3763828260869519302i64),
        &[
            <ModuleIdentity as ::signal::Contracted>::CONTRACT_DIGEST,
            <ModuleFile as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for ModuleDescription {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(7566000972823509153i64),
        &[
            <Module as ::signal::Contracted>::CONTRACT_DIGEST,
            <DescriptionText as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for RepositoryName {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-6791247950413747582i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for SourceRevision {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-2261316941103507063i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for SourceRoot {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-3583127636311442560i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for SourceRelativePath {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-5977139944813042937i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for ModuleSubject {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-3710889253322425049i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for DeclaredPlacement {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(944721111842639890i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for SourceSha256 {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-6731648277003102741i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for BodySha256 {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-3384899211667413758i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for RenderedSha256 {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(1806426187503962051i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for RenderedDescription {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-7456601603814157546i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for SegmentByteLength {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-7039378179918744895i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for SegmentSha256 {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(2373740002637826453i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for MarkdownSegment {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-982781392125046185i64),
        &[
            <RenderedDescription as ::signal::Contracted>::CONTRACT_DIGEST,
            <SegmentByteLength as ::signal::Contracted>::CONTRACT_DIGEST,
            <SegmentSha256 as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for ContextRendering {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(4763306537550294433i64),
        &[<MarkdownSegment as ::signal::Contracted>::CONTRACT_DIGEST],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Target {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(2105339968020016540i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for FacultyRole {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-7017372949693387241i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for FacultyDomain {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(2746105156541168255i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for CallerFaculty {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-2705323741251129113i64),
        &[
            <FacultyRole as ::signal::Contracted>::CONTRACT_DIGEST,
            <FacultyDomain as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for StartupPlacement {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(8143218895942692446i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for SystemModules {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-9091445728429716720i64),
        &[<ModuleReference as ::signal::Contracted>::CONTRACT_DIGEST],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for UserModules {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(5588281970745709790i64),
        &[<ModuleReference as ::signal::Contracted>::CONTRACT_DIGEST],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for FlowId {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-2191781729270862728i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for SystemText {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(4320296030408843411i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for UserText {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-6344971837616710575i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for RecordsText {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-8325237817577794542i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for SystemPayloadSha256 {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-5854781014115469391i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for UserPayloadSha256 {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(3938905235135698811i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for RecordsPayloadSha256 {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-5614816745567736230i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for StartupSelection {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(4862930517463074445i64),
        &[
            <CallerFaculty as ::signal::Contracted>::CONTRACT_DIGEST,
            <Target as ::signal::Contracted>::CONTRACT_DIGEST,
            <SystemModules as ::signal::Contracted>::CONTRACT_DIGEST,
            <UserModules as ::signal::Contracted>::CONTRACT_DIGEST,
            <FlowId as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for ContextProvenance {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-7638243404503867471i64),
        &[
            <ModuleIdentity as ::signal::Contracted>::CONTRACT_DIGEST,
            <RepositoryName as ::signal::Contracted>::CONTRACT_DIGEST,
            <SourceRevision as ::signal::Contracted>::CONTRACT_DIGEST,
            <SourceRelativePath as ::signal::Contracted>::CONTRACT_DIGEST,
            <SourceSha256 as ::signal::Contracted>::CONTRACT_DIGEST,
            <BodySha256 as ::signal::Contracted>::CONTRACT_DIGEST,
            <RenderedSha256 as ::signal::Contracted>::CONTRACT_DIGEST,
            <StartupPlacement as ::signal::Contracted>::CONTRACT_DIGEST,
            <ContextRendering as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for StartupComposition {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(4925382187428604128i64),
        &[
            <SystemText as ::signal::Contracted>::CONTRACT_DIGEST,
            <UserText as ::signal::Contracted>::CONTRACT_DIGEST,
            <RecordsText as ::signal::Contracted>::CONTRACT_DIGEST,
            <SystemPayloadSha256 as ::signal::Contracted>::CONTRACT_DIGEST,
            <UserPayloadSha256 as ::signal::Contracted>::CONTRACT_DIGEST,
            <RecordsPayloadSha256 as ::signal::Contracted>::CONTRACT_DIGEST,
            <ContextProvenance as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for ResolvedModule {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-5305273024764294633i64),
        &[
            <ModuleIdentity as ::signal::Contracted>::CONTRACT_DIGEST,
            <RepositoryName as ::signal::Contracted>::CONTRACT_DIGEST,
            <SourceRevision as ::signal::Contracted>::CONTRACT_DIGEST,
            <SourceRoot as ::signal::Contracted>::CONTRACT_DIGEST,
            <SourceRelativePath as ::signal::Contracted>::CONTRACT_DIGEST,
            <DeclaredPlacement as ::signal::Contracted>::CONTRACT_DIGEST,
            <SourceSha256 as ::signal::Contracted>::CONTRACT_DIGEST,
            <BodySha256 as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for RoleName {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-3153300178906505158i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for ModelId {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(5024151111350522495i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for ModelName {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-206687694602719947i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for WorkRole {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-7392807470994789196i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for DescriptionText {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(8676769698584518342i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for ContextText {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(3533025759327547i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for DescriptionPayloadSha256 {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(1818021752730129862i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for ContextPayloadSha256 {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-1742892173204505287i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Permission {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-8274342976376636048i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Effort {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-7616153478540493815i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Surface {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-7334909726874478684i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for RoleTools {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-5648403621006353212i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for RoleCallers {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-4606220720044998286i64),
        &[<CallerFaculty as ::signal::Contracted>::CONTRACT_DIGEST],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for RoleSelection {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-8123888433642912874i64),
        &[
            <RoleName as ::signal::Contracted>::CONTRACT_DIGEST,
            <Surface as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for RoleComposition {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-2719579134593375807i64),
        &[
            <RoleName as ::signal::Contracted>::CONTRACT_DIGEST,
            <Surface as ::signal::Contracted>::CONTRACT_DIGEST,
            <ModelId as ::signal::Contracted>::CONTRACT_DIGEST,
            <Effort as ::signal::Contracted>::CONTRACT_DIGEST,
            <Permission as ::signal::Contracted>::CONTRACT_DIGEST,
            <DescriptionText as ::signal::Contracted>::CONTRACT_DIGEST,
            <ContextText as ::signal::Contracted>::CONTRACT_DIGEST,
            <RoleTools as ::signal::Contracted>::CONTRACT_DIGEST,
            <RoleCallers as ::signal::Contracted>::CONTRACT_DIGEST,
            <ContextProvenance as ::signal::Contracted>::CONTRACT_DIGEST,
            <DescriptionPayloadSha256 as ::signal::Contracted>::CONTRACT_DIGEST,
            <ContextPayloadSha256 as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for ModuleSelector {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(7201430187120423924i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for DeclaredSelector {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-3880849794367796530i64),
        &[
            <ModuleSelector as ::signal::Contracted>::CONTRACT_DIGEST,
            <StartupPlacement as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for MatchedStartupSelection {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(5451296594720252077i64),
        &[
            <CallerFaculty as ::signal::Contracted>::CONTRACT_DIGEST,
            <Target as ::signal::Contracted>::CONTRACT_DIGEST,
            <DeclaredSelector as ::signal::Contracted>::CONTRACT_DIGEST,
            <FlowId as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for SelectorOrdinal {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(4307006066837544870i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for PlacementOrdinal {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(7608933108002899214i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for CompositionOrdinal {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(625572723061454871i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for SelectorMapping {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-3778854167762438883i64),
        &[
            <SelectorOrdinal as ::signal::Contracted>::CONTRACT_DIGEST,
            <StartupPlacement as ::signal::Contracted>::CONTRACT_DIGEST,
            <PlacementOrdinal as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for NativePartText {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-2114739071789917212i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for NativePartSha256 {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(7304819644231090064i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for NativePart {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-1431655981299289541i64),
        &[
            <NativePartText as ::signal::Contracted>::CONTRACT_DIGEST,
            <NativePartSha256 as ::signal::Contracted>::CONTRACT_DIGEST,
            <CompositionOrdinal as ::signal::Contracted>::CONTRACT_DIGEST,
            <ContextProvenance as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for SystemParts {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(4856407101285405200i64),
        &[<NativePart as ::signal::Contracted>::CONTRACT_DIGEST],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for UserParts {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(1000404564311891286i64),
        &[<NativePart as ::signal::Contracted>::CONTRACT_DIGEST],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for MatchedStartupComposition {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(8020227038799883024i64),
        &[
            <MatchedStartupSelection as ::signal::Contracted>::CONTRACT_DIGEST,
            <SystemParts as ::signal::Contracted>::CONTRACT_DIGEST,
            <UserParts as ::signal::Contracted>::CONTRACT_DIGEST,
            <SelectorMapping as ::signal::Contracted>::CONTRACT_DIGEST,
            <RecordsText as ::signal::Contracted>::CONTRACT_DIGEST,
            <SystemPayloadSha256 as ::signal::Contracted>::CONTRACT_DIGEST,
            <UserPayloadSha256 as ::signal::Contracted>::CONTRACT_DIGEST,
            <RecordsPayloadSha256 as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Refusal {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-6847266193502942458i64),
        &[
            <RegistryFailure as ::signal::Contracted>::CONTRACT_DIGEST,
            <RequestFault as ::signal::Contracted>::CONTRACT_DIGEST,
            <ModuleReference as ::signal::Contracted>::CONTRACT_DIGEST,
            <RoleSelection as ::signal::Contracted>::CONTRACT_DIGEST,
            <RoleSelection as ::signal::Contracted>::CONTRACT_DIGEST,
            <WorkRole as ::signal::Contracted>::CONTRACT_DIGEST,
            <RoleSelection as ::signal::Contracted>::CONTRACT_DIGEST,
            <ModelName as ::signal::Contracted>::CONTRACT_DIGEST,
            <RecordFailure as ::signal::Contracted>::CONTRACT_DIGEST,
            <IntegrityFailure as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for SourcePath {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(1292716696934813303i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Diagnostic {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-8379050075522371402i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for FrontmatterKey {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-4271210951050551464i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for VisibilityValue {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(4742842632478958994i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for RegistryFailure {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-7243391353944900855i64),
        &[
            <RoleFault as ::signal::Contracted>::CONTRACT_DIGEST,
            <SourceFailure as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for SourceFailure {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(6216642908456209572i64),
        &[
            <SourcePath as ::signal::Contracted>::CONTRACT_DIGEST,
            <SourceFault as ::signal::Contracted>::CONTRACT_DIGEST,
            <ModuleIdentity as ::signal::Contracted>::CONTRACT_DIGEST,
            <ModuleIdentity as ::signal::Contracted>::CONTRACT_DIGEST,
            <ModuleSelector as ::signal::Contracted>::CONTRACT_DIGEST,
            <ModuleIdentity as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for SourceFault {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(7590392311496742801i64),
        &[
            <Diagnostic as ::signal::Contracted>::CONTRACT_DIGEST,
            <Diagnostic as ::signal::Contracted>::CONTRACT_DIGEST,
            <::nexus::Unobserved as ::signal::Contracted>::CONTRACT_DIGEST,
            <Diagnostic as ::signal::Contracted>::CONTRACT_DIGEST,
            <ReferenceVersion as ::signal::Contracted>::CONTRACT_DIGEST,
            <ModuleSelector as ::signal::Contracted>::CONTRACT_DIGEST,
            <ModuleSelector as ::signal::Contracted>::CONTRACT_DIGEST,
            <ModuleSelector as ::signal::Contracted>::CONTRACT_DIGEST,
            <ModuleFile as ::signal::Contracted>::CONTRACT_DIGEST,
            <ModuleFault as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for IntegrityFailure {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(2096542520231003276i64),
        &[
            <ModuleIdentity as ::signal::Contracted>::CONTRACT_DIGEST,
            <ModuleFault as ::signal::Contracted>::CONTRACT_DIGEST,
            <SourceFailure as ::signal::Contracted>::CONTRACT_DIGEST,
            <ModuleSelector as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for ModuleFault {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-279889409324932186i64),
        &[
            <Diagnostic as ::signal::Contracted>::CONTRACT_DIGEST,
            <FrontmatterFault as ::signal::Contracted>::CONTRACT_DIGEST,
            <DescriptionFault as ::signal::Contracted>::CONTRACT_DIGEST,
            <TemplateFault as ::signal::Contracted>::CONTRACT_DIGEST,
            <SourceRelativePath as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for FrontmatterFault {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(894432554826933835i64),
        &[
            <VisibilityValue as ::signal::Contracted>::CONTRACT_DIGEST,
            <FrontmatterKey as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for DescriptionFault {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(7330331222508071283i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for TemplateFault {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-8635558654933087580i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for RequestFault {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-2630676353700498770i64),
        &[
            <ModuleReference as ::signal::Contracted>::CONTRACT_DIGEST,
            <ModuleSelector as ::signal::Contracted>::CONTRACT_DIGEST,
            <ModuleSelector as ::signal::Contracted>::CONTRACT_DIGEST,
            <ModuleSelector as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for RecordFailure {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-5422187023741051155i64),
        &[
            <FlowId as ::signal::Contracted>::CONTRACT_DIGEST,
            <RecordFault as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for RecordFault {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-3003778212107587655i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for RoleFault {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(252458187076025761i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Input {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(7107688973908476530i64),
        &[
            <ModuleReference as ::signal::Contracted>::CONTRACT_DIGEST,
            <ModuleReference as ::signal::Contracted>::CONTRACT_DIGEST,
            <StartupSelection as ::signal::Contracted>::CONTRACT_DIGEST,
            <RoleSelection as ::signal::Contracted>::CONTRACT_DIGEST,
            <MatchedStartupSelection as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Greeting for Input {
    const GREETING: ::signal::ContractDigest = ::signal::Handshake::composed(
        <Input as ::signal::Contracted>::CONTRACT_DIGEST,
        &[<Output as ::signal::Contracted>::CONTRACT_DIGEST],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Output {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-3050207346739696485i64),
        &[
            <Module as ::signal::Contracted>::CONTRACT_DIGEST,
            <ModuleDescription as ::signal::Contracted>::CONTRACT_DIGEST,
            <ModuleIdentity as ::signal::Contracted>::CONTRACT_DIGEST,
            <ResolvedModule as ::signal::Contracted>::CONTRACT_DIGEST,
            <StartupComposition as ::signal::Contracted>::CONTRACT_DIGEST,
            <RoleComposition as ::signal::Contracted>::CONTRACT_DIGEST,
            <MatchedStartupComposition as ::signal::Contracted>::CONTRACT_DIGEST,
            <Refusal as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
