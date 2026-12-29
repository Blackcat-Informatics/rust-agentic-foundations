// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! The closed RDF 1.2 vocabulary of census reports.

/// Layout version of the vocabulary, shape and canonical spelling.
pub const REPORT_FORM: u32 = 6;
/// Census class and property namespace.
pub const CENSUS: &str = raf_rdf::vocab::REPORT;
/// Named hexadecimal table namespace.
pub const TABLE: &str = "https://blackcatinformatics.ca/raf/census/table/";
/// Snapshot base namespace, followed by a BLAKE3-256 hexadecimal digest.
pub const BASE: &str = raf_rdf::vocab::BASE;
/// RDF structural vocabulary.
pub use raf_rdf::vocab::RDF;

/// The version-qualified namespace of a body or shim fingerprint.
#[must_use]
pub fn fingerprint_namespace(normal_form: u32, kind: crate::GroupKind) -> String {
    let kind = match kind {
        crate::GroupKind::Body => "body",
        crate::GroupKind::Shim => "shim",
    };
    format!("https://blackcatinformatics.ca/raf/census/nf/{normal_form}/{kind}/")
}

/// One property in a report class's closed shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shape {
    /// Report kind: baseline, index, both, debt or a named query family.
    pub report: &'static str,
    /// Class local name.
    pub class: &'static str,
    /// Property local name (reifies is in the RDF namespace).
    pub property: &'static str,
    /// Minimum occurrences.
    pub min: usize,
    /// Maximum occurrences; `usize::MAX` means unbounded.
    pub max: usize,
    /// Object type and range.
    pub object: &'static str,
}
impl Shape {
    /// Whether the reader of report kind `report` admits this row. A row
    /// applies to its own kind; a `both` row applies to the baseline and the
    /// index, and its Unit rows to the job, fingerprint and reference
    /// projections. The index Unit, `ReferenceSource` and `ReferenceWitness` rows
    /// also apply to those projections, and its Job, Match, `SourceItem` and
    /// `MatchFinding` rows to the job query. The provider report admits the
    /// `ReferenceSource` rows alone.
    #[must_use]
    pub fn applies_to(&self, report: &str) -> bool {
        let projects_units = matches!(
            report,
            "job-query" | "fingerprint-query" | "reference-matches"
        );
        self.report == report
            || (self.report == "both"
                && (matches!(report, "baseline" | "index")
                    || (projects_units && self.class == "Unit")))
            || (self.report == "index"
                && ((projects_units
                    && matches!(self.class, "Unit" | "ReferenceSource" | "ReferenceWitness"))
                    || (self.class == "ReferenceSource" && report == "reference-providers")
                    || (matches!(self.class, "Job" | "Match" | "SourceItem" | "MatchFinding")
                        && report == "job-query")))
    }
}
macro_rules! shapes {
    ($(($r:literal,$c:literal,$p:literal,$min:expr,$max:expr,$o:literal)),* $(,)?) => {
        /// All permitted report properties; rdf:type is required once per node.
        pub const SHAPES: &[Shape] = &[$(Shape {report:$r,class:$c,property:$p,min:$min,max:$max,object:$o}),*];
    };
}
shapes! {
    ("baseline","Baseline","minTokens",1,1,"positive integer"),
    ("baseline","Baseline","normalForm",1,1,"u32"),
    ("baseline","Baseline","reportForm",1,1,"report version"),
    ("baseline","Baseline","unitCount",1,1,"integer"),
    ("baseline","Baseline","excludeTestItems",0,1,"boolean"),
    ("baseline","Baseline","excludeDir",0,usize::MAX,"string"),
    ("index","Index","normalForm",1,1,"u32"),
    ("index","Index","reportForm",1,1,"report version"),
    ("index","Index","referenceSource",0,usize::MAX,"reference source"),
    ("index","Index","excludeTestItems",0,1,"boolean"),
    ("index","Index","excludeDir",0,usize::MAX,"string"),
    ("job-query","JobQuery","normalForm",1,1,"u32"),
    ("job-query","JobQuery","reportForm",1,1,"report version"),
    ("job-query","JobQuery","jobId",1,1,"string"),
    ("job-query","JobQuery","job",1,1,"job"),
    ("count-query","CountQuery","normalForm",1,1,"u32"),
    ("count-query","CountQuery","reportForm",1,1,"report version"),
    ("count-query","CountQuery","jobId",1,1,"string"),
    ("count-query","CountQuery","copies",1,1,"integer"),
    ("fingerprint-query","FingerprintQuery","normalForm",1,1,"u32"),
    ("fingerprint-query","FingerprintQuery","reportForm",1,1,"report version"),
    ("fingerprint-query","FingerprintQuery","symbol",1,1,"string"),
    ("fingerprint-query","FingerprintQuery","member",1,usize::MAX,"unit"),
    ("reference-matches","ReferenceMatches","normalForm",1,1,"u32"),
    ("reference-matches","ReferenceMatches","reportForm",1,1,"report version"),
    ("reference-matches","ReferenceMatches","witness",0,usize::MAX,"reference witness"),
    ("reference-matches","ReferenceMatches","matchRole",0,usize::MAX,"reference match role"),
    ("reference-matches","ReferenceMatchRole","jobId",1,1,"string"),
    ("reference-matches","ReferenceMatchRole","member",1,1,"unit"),
    ("reference-matches","ReferenceMatchRole","matchClass",1,1,"match class"),
    ("reference-providers","ReferenceProviders","normalForm",1,1,"u32"),
    ("reference-providers","ReferenceProviders","reportForm",1,1,"report version"),
    ("reference-providers","ReferenceProviders","provider",0,usize::MAX,"reference provider"),
    ("reference-providers","ReferenceProvider","referenceSource",1,1,"reference source"),
    ("reference-providers","ReferenceProvider","comparableUnits",1,1,"integer"),
    ("both","BodyGroup","fingerprint",1,1,"body fingerprint"),
    ("both","BodyGroup","member",2,usize::MAX,"unit"),
    ("both","BodyGroup","tokens",1,1,"integer"),
    ("both","ShimGroup","fingerprint",1,1,"shim fingerprint"),
    ("both","ShimGroup","member",2,usize::MAX,"unit"),
    ("both","ShimGroup","tokens",1,1,"integer"),
    ("baseline","SharedConstant","value",1,1,"large integer"),
    ("baseline","SharedConstant","packageCount",1,1,"package count"),
    ("baseline","SharedConstant","member",2,usize::MAX,"unit"),
    ("both","Unit","symbol",1,1,"string"),
    ("both","Unit","file",1,1,"string"),
    ("both","Unit","line",1,1,"positive integer"),
    ("both","Unit","startByte",1,1,"integer"),
    ("baseline","Unit","holds",0,2,"table"),
    ("index","Unit","package",1,1,"string"),
    ("index","Unit","shipping",1,1,"boolean"),
    ("index","Unit","tokens",1,1,"integer"),
    ("index","Unit","body",0,1,"body fingerprint"),
    ("index","Unit","shim",0,1,"shim fingerprint"),
    ("index","Unit","referenceSource",0,1,"reference source"),
    ("index","ReferenceSource","package",1,1,"string"),
    ("index","ReferenceSource","version",1,1,"string"),
    ("index","ReferenceSource","sourceKind",1,1,"string"),
    ("index","ReferenceSource","repository",1,1,"string"),
    ("index","ReferenceSource","selector",1,1,"string"),
    ("index","ReferenceSource","revision",1,1,"string"),
    ("index","ReferenceSource","manifest",1,1,"string"),
    ("index","ReferenceSource","checksum",1,1,"string"),
    ("index","ReferenceSource","observation",1,1,"string"),
    ("index","ReferenceWitness","consumer",1,1,"unit"),
    ("index","ReferenceWitness","reference",1,1,"unit"),
    ("index","ReferenceWitness","fingerprint",1,1,"reference fingerprint"),
    ("index","ReferenceConstant","value",1,1,"large integer"),
    ("index","ReferenceConstant","firstPartyMember",1,usize::MAX,"unit"),
    ("index","ReferenceConstant","referenceMember",1,usize::MAX,"unit"),
    ("index","Job","jobId",1,1,"string"),
    ("index","Job","homeSymbol",1,1,"string"),
    ("index","Job","copies",1,1,"integer"),
    ("index","Job","match",0,usize::MAX,"unit or source item"),
    ("index","Match","reifies",1,1,"triple term"),
    ("index","Match","matchClass",1,1,"match class"),
    ("index","Match","finding",0,usize::MAX,"match finding"),
    ("index","SourceItem","symbol",1,1,"string"),
    ("index","SourceItem","file",1,1,"string"),
    ("index","SourceItem","line",1,1,"positive integer"),
    ("index","SourceItem","startByte",1,1,"integer"),
    ("index","MatchFinding","ruleId",1,1,"string"),
    ("index","MatchFinding","line",1,1,"positive integer"),
    ("debt","DebtRecord","normalForm",1,1,"u32"),
    ("debt","DebtRecord","reportForm",1,1,"report version"),
    ("debt","DebtRecord","excludeTestItems",0,1,"boolean"),
    ("debt","DebtRecord","excludeDir",0,usize::MAX,"string"),
    ("debt","DebtRecord","ratchetedRule",0,usize::MAX,"string"),
    ("debt","BodyDebt","memberSymbol",1,usize::MAX,"string"),
    ("debt","ShimDebt","memberSymbol",1,usize::MAX,"string"),
    ("debt","BodyDebt","multiplicity",0,usize::MAX,"multiplicity"),
    ("debt","ShimDebt","multiplicity",0,usize::MAX,"multiplicity"),
    ("debt","MemberMultiplicity","symbol",1,1,"string"),
    ("debt","MemberMultiplicity","copies",1,1,"package count"),
    ("debt","JobDebt","jobId",1,1,"string"),
    ("debt","JobDebt","copies",1,1,"positive integer"),
    ("debt","SiteDebt","file",1,1,"string"),
    ("debt","SiteDebt","ruleId",1,1,"string"),
    ("debt","SiteDebt","siteKey",1,1,"site key"),
    ("debt","SiteDebt","copies",1,1,"positive integer"),
}

/// The closed property set of each engine-owned Ledger class; `rdf:type` is
/// required once per node. An `Extension` root and the nodes it reaches are
/// absent: that content belongs to the consumer and passes unchanged to the
/// consumer's validator.
pub const LEDGER_FIELDS: &[(&str, &[&str])] = &[
    (
        "Ledger",
        &[
            "normalForm",
            "reportForm",
            "minTokens",
            "maxFileBytes",
            "excludeTestItems",
            "excludeDir",
            "root",
            "reference",
            "job",
            "distinct",
            "pattern",
            "numericBounds",
            "enumUsage",
        ],
    ),
    (
        "LedgerJob",
        &[
            "jobId",
            "summary",
            "homeSymbol",
            "entryPoint",
            "enforced",
            "forbiddenName",
            "forbiddenConstant",
            "forbiddenFingerprint",
            "forbiddenPattern",
            "ratchetedRule",
            "variant",
            "extension",
            "preferredProvider",
            "vectorPath",
            "benchTarget",
            "specRef",
        ],
    ),
    (
        "Variant",
        &[
            "symbol",
            "file",
            "detector",
            "criterion",
            "anchor",
            "reason",
        ],
    ),
    (
        "Distinct",
        &[
            "memberSymbol",
            "multiplicity",
            "kind",
            "criterion",
            "anchor",
            "reason",
        ],
    ),
    ("NumericBounds", &["mode", "bound"]),
    ("EnumUsage", &["symbol", "retainedVariant"]),
    ("EnumVariantRetention", &["variantName", "reason"]),
    (
        "NumericBound",
        &["file", "siteKey", "classification", "reason", "anchor"],
    ),
    ("MemberMultiplicity", &["symbol", "copies"]),
    ("PreferredProvider", &["package", "entryPoint", "consumer"]),
    (
        "Pattern",
        &[
            "patternId",
            "summary",
            "call",
            "path",
            "macro",
            "typePath",
            "methodOn",
            "literalRegex",
            "tokens",
            "targetKind",
            "excludeTargetKind",
            "shippingOnly",
            "ratcheted",
            "includePath",
            "excludePath",
        ],
    ),
];
