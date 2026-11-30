//! Domain entity: hexagonal-architecture role.
//!
//! Pure: no framework, no IO, no allocation beyond `&'static str`.

use crate::remediation::Remediation;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RoleTag {
    Current(Role),
    Deprecated { alias: &'static str, role: Role },
}

impl RoleTag {
    pub fn parse(s: &str) -> Option<Self> {
        Role::parse(s).map(Self::Current).or_else(|| {
            Role::DEPRECATED_ALIASES
                .iter()
                .find(|(alias, _): &&(&'static str, Role)| *alias == s)
                .map(|&(alias, role): &(&'static str, Role)| Self::Deprecated { alias, role })
        })
    }

    pub fn role(self) -> Role {
        match self {
            Self::Current(role) | Self::Deprecated { role, .. } => role,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Role {
    Kernel,
    Domain,
    Usecase,
    Port,
    DrivenKit,
    DrivenAdapter,
    DrivingKit,
    DrivingAdapter,
    Infra,
    CompositionRoot,
    Tool,
}

impl Role {
    /// Every role, in outward order, then `tool`, which stands outside that
    /// order: it is no part of the running system. The single enumeration: the JSON matrix,
    /// `explain`'s role listing, and the matrix property tests all read this,
    /// so a role added to the enum cannot be silently missing from any of them.
    pub const ALL: &'static [Self] = &[
        Self::Kernel,
        Self::Domain,
        Self::Usecase,
        Self::Port,
        Self::DrivenKit,
        Self::DrivenAdapter,
        Self::DrivingKit,
        Self::DrivingAdapter,
        Self::Infra,
        Self::CompositionRoot,
        Self::Tool,
    ];

    pub const DEPRECATED_ALIASES: &'static [(&'static str, Self)] =
        &[("port-and-adapter", Self::Port)];

    /// Every role name, comma-separated, in the order of [`Self::ALL`].
    ///
    /// For error messages that offer the valid set. Generated from [`Self::ALL`]
    /// so a role added to the enum cannot go missing from the message that is
    /// supposed to list it — the same reason [`Self::allowed_clause`] exists.
    pub fn all_names() -> String {
        Self::ALL
            .iter()
            .map(|r: &Role| r.as_str())
            .collect::<Vec<&'static str>>()
            .join(", ")
    }

    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "kernel" => Self::Kernel,
            "domain" => Self::Domain,
            "usecase" => Self::Usecase,
            "port" => Self::Port,
            "driven-kit" => Self::DrivenKit,
            "driven-adapter" => Self::DrivenAdapter,
            "driving-kit" => Self::DrivingKit,
            "driving-adapter" => Self::DrivingAdapter,
            "infra" => Self::Infra,
            "composition-root" => Self::CompositionRoot,
            "tool" => Self::Tool,
            _ => return None,
        })
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Kernel => "kernel",
            Self::Domain => "domain",
            Self::Usecase => "usecase",
            Self::Port => "port",
            Self::DrivenKit => "driven-kit",
            Self::DrivenAdapter => "driven-adapter",
            Self::DrivingKit => "driving-kit",
            Self::DrivingAdapter => "driving-adapter",
            Self::Infra => "infra",
            Self::CompositionRoot => "composition-root",
            Self::Tool => "tool",
        }
    }

    /// Roles a consumer with `self` may legally depend on. Strict hex matrix.
    pub fn allowed_deps(self) -> &'static [Self] {
        use Role::{
            CompositionRoot, Domain, DrivenAdapter, DrivenKit, DrivingAdapter, DrivingKit, Infra,
            Kernel, Port, Tool, Usecase,
        };
        match self {
            Kernel => &[Kernel],
            Domain => &[Kernel, Domain],
            Usecase => &[Kernel, Domain, Usecase, Port],
            Port => &[Kernel, Domain, Port],
            DrivenKit => &[Kernel, Domain, Port, Infra, DrivenKit],
            DrivenAdapter => &[Kernel, Domain, Port, Infra, DrivenKit],
            DrivingKit => &[Kernel, Domain, Usecase, Port, DrivingKit],
            DrivingAdapter => &[Kernel, Domain, Usecase, Port, DrivingKit],
            Infra => &[Infra],
            CompositionRoot => &[
                Kernel,
                Domain,
                Usecase,
                Port,
                DrivenKit,
                DrivenAdapter,
                DrivingKit,
                DrivingAdapter,
                Infra,
                CompositionRoot,
            ],
            Tool => &[Tool],
        }
    }

    /// This role's matrix row, rendered as a comma-separated list.
    ///
    /// The single place the allowed set becomes words. Every surface that
    /// shows a user which roles are permitted — `explain`, the violation
    /// diagnostic, the JSON report, the published contract — reads this, so
    /// none of them can disagree with the matrix they are describing.
    pub fn allowed_clause(self) -> String {
        let names: Vec<&'static str> = self
            .allowed_deps()
            .iter()
            .map(|r: &Role| r.as_str())
            .collect();
        names.join(", ")
    }

    /// This role's complete contract in one string: the generated allowed set,
    /// then the hand-written rationale. For callers that want the whole rule as
    /// a single sentence — the JSON report and the published contract — instead
    /// of the two-line layout the text output uses.
    pub fn contract(self) -> String {
        format!(
            "may depend on: {} — and nothing else. {}",
            self.allowed_clause(),
            self.remediation().rationale
        )
    }

    /// Recovery guidance for a forbidden dependency *out of* a crate with this
    /// role. Pure static advice; total over every role.
    ///
    /// The rationale says *why*; it never enumerates the allowed set. See
    /// [`Remediation::rationale`] and [`Role::allowed_clause`].
    pub fn remediation(self) -> Remediation {
        match self {
            Self::Kernel => Remediation {
                rationale: "kernel is the floor of the system: the shared vocabulary every layer above speaks. It cannot name anything above it — not even domain.",
                fixes: &[
                    "If this crate needs a domain type, the dependency is upside down: the kernel cannot know its consumers. Move the shared type down into the kernel, or retag this crate `domain`.",
                    "If you need behavior rather than vocabulary, declare it as a port (trait) here and let a layer above implement it — the kernel names the abstraction, never the implementation.",
                ],
            },
            Self::Domain => Remediation {
                rationale: "domain is the pure heart of the system: no frameworks, no I/O, no adapters.",
                fixes: &[
                    "If this crate isn't really pure domain, it's mislabeled — give it the role it actually plays (usecase, infra, or an adapter).",
                    "If domain genuinely needs a behavior from outside, invert it: declare a port (trait) in a port crate and depend on the trait, never the implementation.",
                ],
            },
            Self::Usecase => Remediation {
                rationale: "a usecase orchestrates application behavior and reaches the outside world only through ports — never an adapter or infra crate directly.",
                fixes: &[
                    "Declare the capability you need as a port (trait) in a port crate and depend on that; a driven-adapter implements it.",
                    "Let the composition-root inject the concrete implementation — the usecase only ever names the trait.",
                ],
            },
            Self::Port => Remediation {
                rationale: "a port crate holds the trait definitions — the ports — and the plain types they speak in. It cannot reach up into a usecase, an adapter, or infra.",
                fixes: &[
                    "If you're reaching for a usecase or an adapter, this crate is mis-scoped — split the offending code out into the layer that owns it.",
                    "If the type you need is a plain data type, it belongs in domain — move it there and depend on domain.",
                ],
            },
            Self::DrivenKit => Remediation {
                rationale: "a driven-kit holds the machinery every driven adapter of one technology shares in a workspace cut by feature — the connection, the transaction, the row mapping. It knows port types, so it is not infra, and it is no adapter, so adapters stay leaves. It cannot reach up into a usecase, across to the driving side, or into an adapter.",
                fixes: &[
                    "If you reached for an adapter, the edge is upside down: a driven adapter depends on its kit, never the other way round. Move the shared part down into the kit.",
                    "If you reached for a usecase or the driving side, the kit is doing an application's job: the driven side implements ports and never calls up.",
                    "If this crate knows no port or domain type, it isn't a kit — tag it infra.",
                ],
            },
            Self::DrivenAdapter => Remediation {
                rationale: "a driven-adapter implements a port against real infrastructure. It cannot reach up into a usecase, and it cannot reach sideways into another adapter: adapters are leaves.",
                fixes: &[
                    "If two adapters need to share code, extract it into an infra crate they both depend on.",
                    "If the shared code knows port or domain types, extract it into a driven-kit both adapters depend on.",
                    "If this is genuine wiring between collaborators, it belongs in the composition-root, not inside the adapter.",
                ],
            },
            Self::DrivingKit => Remediation {
                rationale: "a driving-kit holds the machinery every driving adapter of one technology shares in a workspace cut by feature — router assembly, the one error mapping, idempotency, request tracing. It knows usecase and port types, so it is not infra, and it is no adapter, so adapters stay leaves. Like a driving adapter it cannot name infra or the driven side, and it cannot reach into an adapter.",
                fixes: &[
                    "If you reached for an adapter, the edge is upside down: a driving adapter depends on its kit, never the other way round. Move the shared part down into the kit.",
                    "Whatever infra or driven-side crate you're reaching for should be injected by the composition-root, already wired.",
                ],
            },
            Self::DrivingAdapter => Remediation {
                rationale: "a driving-adapter turns external input into a usecase call. It cannot depend on a driven-adapter or on infra directly, and it cannot reach sideways into another adapter: adapters are leaves.",
                fixes: &[
                    "If two driving adapters share code — argument parsing, rendering, a transport helper — extract it into an infra crate they both depend on.",
                    "If the shared code knows usecase or port types — router assembly, the one error mapping — extract it into a driving-kit both adapters depend on.",
                    "Whatever infra or driven-adapter you're reaching for should be injected by the composition-root, already wired.",
                    "If you're tempted to instantiate an adapter here, that construction belongs in the composition-root.",
                ],
            },
            Self::Infra => Remediation {
                rationale: "infra is framework, runtime, and glue with zero domain knowledge.",
                fixes: &[
                    "If this crate needs a domain or adapter type, it isn't infra — retag it for the layer it actually serves.",
                    "If it's domain-aware wiring, move that glue up to the composition-root, which is allowed to know every part of the running system.",
                ],
            },
            Self::CompositionRoot => Remediation {
                rationale: "the composition-root is where wiring lives: it assembles every part of the running system. A tool is no part of that system, so the root cannot name one — the shipped binary would carry the checker.",
                fixes: &[
                    "If the root needs what a tool does — a check, a generated file — run the tool beside the build and consume its output; never link it.",
                    "If the crate you reached for is code the running system needs, it isn't a tool — retag it for the role it plays at runtime.",
                ],
            },
            Self::Tool => Remediation {
                rationale: "a tool checks or generates from the workspace — a gate runner, a view generator, an xtask — and is no part of the running system. It reads the other crates as source and cargo metadata instead of linking them, so it still builds when the code it checks is broken.",
                fixes: &[
                    "If you need another crate's types or behaviour, read its source or `cargo metadata` instead of linking it: a tool that links a crate cannot run while that crate fails to build.",
                    "If two tools share code, extract it into a third tool crate they both depend on.",
                    "If this crate is part of what the system runs, it isn't a tool — retag it for the role it plays there.",
                ],
            },
        }
    }
}

#[cfg(test)]
mod tests;
