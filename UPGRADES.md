# 0.17.0 to 0.17.1

Horizon 0.28.0 (`2d23e341`) removes the retired Intel throttling fix from
the hardware vocabulary. Use matched clients and Nexus with this Horizon;
older hardware definitions are interpreted before they enter a new Matrix.
The Home activation reports and operation layouts introduced in 0.17.0
are unchanged.

# 0.16.2 to 0.17.0

Lojix 0.30 activates the Homes a system closure embeds (j24k part 2), and the
ordinary contract carries what it did. These change the wire layout; the
daemon, the ordinary client and the owner client move together.

- `Generation` gains its `DeploymentEnvironment` after the node name, so a
  queried generation says whose environment it is: the host, or a user's
  Home.
- `GenerationListing` gains a vector of `DeploymentHomes` before the database
  marker: for each listed deployment whose closure embeds Homes, one
  `HomeReport.{ HomeActivation HomeComparison Option<HomeOutcome> }` per
  Home, in activation order.
  - `HomeComparison.[ Same Differs.CurrentHome ]` compares the entry with the
    user's Current Home on the node when the closure was read;
    `CurrentHome.{ Option<ClosurePath> }` is that Current, absent when the
    user had none.
  - `HomeOutcome.[ Activated.GenerationIdentifier Failed.HomeFailure ]` is
    what the Home step came to, absent until it ran;
    `HomeFailure.{ HomeActivationStage FailureEvidence }` names the step that
    failed, `HomeActivationStage.[ UnitStart ProfileSet ]`.
- `DeploymentFailureStage` gains `ReadHomes`, appended.
- `DeploymentTerminalReason` gains, appended in this order: `SystemctlUnset`,
  `RunuserUnset`, `NixEnvUnset`, `HomeActivationsPathUnset`,
  `HomeActivationFailed` and `HomeActivationsUnreadable`. Every earlier
  discriminant is unchanged.

No stored record of this contract changes its layout; Lojix keeps its own
records of these types.

# 0.16.1 to 0.16.2

The type of a system closure's `home-activations.datom` is added (j24k):
`HomeActivations`, every Home the closure embeds in the order they are
activated, each a `HomeActivation.{ UserName SystemdUnitName ClosurePath }`,
as in `[ { li home-manager-li.service /nix/store/…-home-manager-generation } ]`.
No request or reply carries it yet; a later Lojix reads it from the closure.
The Horizon dependency moves to 0.27.2 (`ebc68d4a`), which adds the user
capability `FlowHeartbeat`: a 0.16.1 peer cannot read a Horizon definition
that names it, and every other frame reads as before. No stored record
changes.

# 0.16.0 to 0.16.1

A query whose store cannot say which commit it stands at is refused without a
marker. `RejectedQuery` is now either `Marked.MarkedQueryRejection`, carrying
the reason and real database marker, or `CommitSequenceUnreadable`, carrying
nothing. No marker is invented. This changes the wire; all peers move together.
No stored record holds a query rejection. The Horizon dependency also moves to
0.27.1 (`87b1c18b`), which corrects the shipped hardware rules without
changing the archived Horizon types.

# 0.15.0 to 0.16.0

Horizon 0.27.0 (`e71cade16e257478f990919beac0efd5b3b1c1e0`) moves all installed parts
to individual machines; model identities no longer list them. Each machine's
parts vector is followed by an optional declared processor family. The nested
hardware fix enum also changes. This is a different positional Datom and rkyv
layout, not a change to Lojix operation heads, order, or refusal reasons.
Use the ordinary client, owner client and daemon of the same release.
Horizon 0.25 and 0.26 were staged only; production moves from 0.24 directly
to 0.27, without reading either preview as a production writer.

# 0.14.1 to 0.15.0

This contract embeds Horizon 0.26.0 (`a43bb0d8c112d20c5dae5c50e78830bb783c3dd9`).
A definition now carries a hardware catalogue, a machine carries its listed parts,
and an installation can name its resume device and optional swap-file offset.
These are new positional Datom fields and a different archive layout. The paired
operation order, heads and refusal reasons have not changed. Update the Lojix
daemon, ordinary client and owner client together; do not give old archives to
the new reader or the converse. The production upgrade is directly from Horizon
0.24.0; Horizon 0.25 was staged only, not a production store writer.

# 0.14.0 to 0.14.1

The ordinary Signal contract now uses the canonical paired input/output order:
each operation and its successful answer have the same ordinal, followed by rejection
reasons and the deployment-phase reaction. Query is split into generation,
test-run, and event-log inputs; watch operations have distinct answers. The
contract adds `StoreUnreadable` for unreadable stores and the three terminal
tool reasons `LoginctlUnset`, `SystemdRunUnset`, and `BashUnset`. The generated
contract is rebuilt with Ethos Zero 36 while retaining rooted Horizon imports,
vector heads, and distinct admission, transition, and terminal markers.
The operation and response discriminants changed: move clients and daemon
together; an old reader may interpret an ordinal as a different case.

# 0.13.2 to 0.14.0

Onto Ethos Zero 36.0.0, Datom Codec 0.40.0, Protos 0.37.0, Signal 13.0.0 and
Horizon 0.24.0. The build pins ethos-zero `e6081fccf52a60b8facd8f66b79f733f5e093689`,
datom-codec `740e59ca7f30ab6faa675537d896fb9a38f46d1c`, protos
`e1d7e966f5c2fbaa62c6fa543f1717f461eaa2a3`, signal
`5864ab82392be20e01708a01c92c2e3638c49461` and horizon-lib
`df4e4f5dec492496e901cd2c802f21878807a553`, one of each in `Cargo.lock`, and
build-base `a019d3d7daedec5f799fbd11ec85b432a36eb15a`. `ethos/signal.ethos`
writes `:horizon_lib:[ HorizonDefinition ]` and `⟦T⟧` for each vector;
`src/generated/signal.rs` is regenerated from it by the 36.0.0 CLI.

Breaking in the Rust API, not on the wire and not in text:

- The roots are `Input` and `Output`, where 0.13.2 generated `Query` and
  `Response` (Ethos Zero 26.0.0): `Input::Query(Selection)` for `Query::Query`,
  `Output::Queried(..)` for `Response::Queried(..)`, `Signal::<Input>`,
  `Potential::<Output>`. The variants keep their order and names.
- Every scalar head is a tuple newtype, not a type alias: `NodeName("zeus".into())`,
  `StateDigest(7)`, `.0` to read it. The generated heads have no `From`.
- `AdmissionMarker`, `TransitionMarker` and `TerminalMarker` are each their own
  struct `{ CommitSequence StateDigest }` (Code Lojix's option C), where they
  were three names for `DatabaseMarker`. `DeploymentRecord.admission_marker_option`,
  `DeploymentRecord.terminal_marker_option` and
  `DeploymentPhaseEvent.transition_marker` keep their names; a consumer builds
  each from its own type, and `DatabaseMarker` stays for the listings and
  rejections that carry it. Their text is unchanged: `{ 5 7 }`, and
  `Some.{ 5 7 }` inside a record. `a_marker_reads_and_prints_as_before` proves it.
- The datom printer is Ethos Zero 36's: a struct with a next layer prints its
  elements beneath, two spaces in, and a string needing no guillemets prints
  bare: the `ByNode` fixture's `«.state/cache»` now prints `.state/cache`. Both
  releases read both spellings, and a text written on one line still reads.
- Ethos Zero 36 also generates `Answering` and `impl Answerable for Input`,
  which pair the n-th output with the n-th input. This contract keeps its
  outputs in their wire order, which does not pair (a successful watch is
  `Watching`, not the positional `ConfigurationRejected`), so lojix does
  **not** implement `Answering` and goes on matching `Input` itself (Code
  Lojix's 8nff).
- The authored Ethos changed, so a digest computed from `ETHOS` changes.

The archived bytes of every signal-lojix type are unchanged by this move: the
markers keep their two fields, the newtypes archive as what they hold, and the
roots keep their variants. A probe over six fixtures (a node selection, a
configuration, a failed, a retired and a copy-failed deployment listing, and an
observed phase event) gave the same bytes on 0.13.2 and 0.14.0.

The one exception is every type that embeds horizon-lib's `HorizonDefinition`,
which Horizon 0.24.0 changed (`MotherBoard` and the `Hardware` position that
held it are gone; `DomainProvider`, `SiteRenderer` and `PersonaCapability` are
open enums with an `Added` arm). In signal-lojix those are `TestDefaults`
(through its `Option<HorizonDefinition>`) and, holding it, `TestDefaultsChoice`,
`LojixNexusConfiguration` and `ConfigurationReceipt`, hence `Input::Configure`
and `Output::Configured`. Their archived layout changes with it, so this is
part of the Lojix Matrix format change that lojix takes in its own version
after h19y, with a frozen writer for the 0.23.2 layout (`writer_021`) and an
upgrade that reads the old rows; do not read a configuration archived by 0.13.2
with this layout, and move every peer together. Every other type, and every row
of a deploy job (`DeploymentRecord`, `GenerationListing`, `EventLogPage` and the
rest), keeps its layout.

To deploy: pin signal-lojix 0.14.0 with the five pins above, write `Input` and
`Output` for `Query` and `Response`, construct each head with its newtype and
each marker from its own type, and match the `Added` arm of the four Horizon
open enums wherever they are named. A Nix check that runs the ethos-zero CLI
writes its budget file first (`{ 4096 4096 4096 }` at
`$XDG_CONFIG_HOME/nexus/ethos-zero.datom`); this crate's checks run only the
library, which reads none.

# 0.13.1 to 0.13.2

Pin Horizon 0.23.1 (`86bbd2134d5551308582b80f21e2159e8c7e3f01`). The ordinary
configuration can carry a node's `MemoryCeiling`, `BatteryCare` and
`MediaCenter`, and a user's `NexusDevelopment`, inside its existing Horizon
definition. The Signal schema and generated Rust are unchanged, but peers
must update together before transporting a definition that uses one of them.

The flake builds from build-base: the committed `Cargo.nix` and
`crate-hashes.json`, build-base's nixpkgs and toolchain, and one bare input.
`checks.default` holds the tests under `default` and `datom` (compiled by
clippy-driver under `-D warnings`), `test-default`, `doc`, `fmt`, `cargo-nix`
and the two law checks. `rust-toolchain.toml` is gone.

# 0.13.0 to 0.13.1

Pin Horizon 0.22.0 (`3da00e7e9febc2589bf1df54471c2a5adca68104`).
The ordinary configuration can carry a node's `Headroom.{ Low High }` in
its existing Horizon definition. Both watermarks are GiB. The Signal
schema and generated Rust are unchanged, but peers must update together
before transporting a definition that uses the new capability.

# 0.11.1 to 0.13.0

Pin the live-compatible Horizon 0.19.0 repair line. Its two appended
capabilities declare one exact router USB parent's runtime-power identity and
one preferred wired Internet interface. Horizon preserves the deployed
capability and archive footprint; existing definitions decode unchanged.
Signal-lojix's schema and generated Rust remain byte-identical, and its old
and new Horizon transport witnesses pass. Versions 0.12.0 and 0.13.0 were the
immutable staged producer revisions now integrated together.

# 0.11.0 to 0.11.1

Pin Horizon 0.17.2 replica-account synchronization validation. Contract schemas and generated Rust remain unchanged; this dependency child stays in the typed Unison archive cohort.

# Upgrades

# 0.10.1 to 0.11.0

`Response` gains `DeploymentPhaseObserved.DeploymentPhaseEvent`, appended
last: one committed deployment phase event, written by the daemon to a
`WatchDeployments` subscription whose `DeploymentWatch` it matches, after the
`Watching` reply. A `Response` archived with the new variant does not decode
under 0.10.1, so clients and daemon move together. No existing record changes
layout; `signal`, `horizon-lib`, `protos`, `datom-codec` and `ethos-zero` are
unchanged.

# 0.10.0 to 0.10.1

`horizon-lib` moves from 0.17.0 (`187b028a1c1ec6c8926a618a3ca435440d077ae7`)
to 0.17.1 (`e723ce117104557a6eb88555008a68627adae313`), a revision with no
type changes: the `isGitServer` gate no longer requires the node's base public
keys. No signal-lojix type changes, and `src/generated/signal.rs` is
byte-identical.

# 0.9.0 to 0.10.0

`horizon-lib` moves from 0.16.0 (`bd52627b24bf553de45eb639571c1127e44e7f1d`)
to 0.17.0 (`187b028a1c1ec6c8926a618a3ca435440d077ae7`).
`NodeCapability` gains `GitServer.NoSettings`, appended last:
`NodeCapability.[ … UsbDownlink.{ Ipv4Cidr } GitServer.NoSettings ]`.

Existing records decode unchanged; a cluster definition naming `GitServer` is
carried by any message holding a `HorizonDefinition` (`TestDefaults` carries
`Option<HorizonDefinition>`), so clients and daemon move together. `signal`,
`protos`, `datom-codec` and `ethos-zero` are unchanged, and
`src/generated/signal.rs` is byte-identical.

# 0.8.0 to 0.9.0

`horizon-lib` moves from 0.15.0 (`91abfd754fe09e296bb4de074204885b1e209b0d`)
to 0.16.0 (`bd52627b24bf553de45eb639571c1127e44e7f1d`).
`NodeCapability::OpenCodeTesting` carries a `UserName`, the server's owner,
where it carried `NoSettings`; `UserCapability` gains `StableCodex`:
`UserCapability.[ AgentStack CodexCandidate StableCodex ]`.

Any message holding a `HorizonDefinition` changes archive layout because a
`NodeCapability` payload changed and a `UserCapability` variant was added;
`TestDefaults` carries `Option<HorizonDefinition>`. Clients and daemon move
together. `signal`, `protos`, `datom-codec` and `ethos-zero` are unchanged, and
`src/generated/signal.rs` is byte-identical.

# 7.0.0 to 0.8.0

The numbering rule changes: the major number is only for a full rewrite, and
the past majors were wrong. A change to a stored or archived layout is a
subversion. This contract is now numbered in the 0.x scheme; 0.8.0 is the next
subversion after 7.0.0, and the next full rewrite is 1.0.0.

`horizon-lib` moves from 0.14.0 (`2e09ebbdc725f64fd9ee102b5758bab85be217e1`)
to 0.15.0 (`91abfd754fe09e296bb4de074204885b1e209b0d`). `UserPubKey` gains a
fourth position, `Vector<UserCapability>`, with
`UserCapability.[ AgentStack CodexCandidate ]`.

Any message holding a `HorizonDefinition` changes archive layout because
`UserPubKey` gained a position; `TestDefaults` carries
`Option<HorizonDefinition>`. Clients and daemon move together. `signal`,
`protos`, `datom-codec` and `ethos-zero` are unchanged, and
`src/generated/signal.rs` is byte-identical.

# 6.0.0 to 7.0.0

One step onto ethos-zero 16.0.0 and the 0.32.2 substrate:

- `signal` 3.0.2 (`8f9a0deb…`) to 8.0.0 (`f35460de930943ea1a8a972453ccf3a092a655b5`);
- `horizon-lib` 0.13.0 (`a3ddaf86…`) to 0.14.0 (`2e09ebbdc725f64fd9ee102b5758bab85be217e1`);
- `datom-codec` 0.31.0 (`09e2a9d5…`) to 0.32.2 (`4dff16b4f7412febc3b71aac8b49680cd20988cb`);
- `protos` 0.31.0 (`1febca78…`) to 0.32.2 (`15b41da8f2579e73ead59bc0c2b97529b8ac32d3`);
- `ethos-zero` 10.0.0 (`4bf73cae…`) to 16.0.0 (`c2653dd82adbdb1f1f2f654405c6620e0d06fd58`).

`src/generated/signal.rs` is regenerated (options as `std::option::Option`,
`#[rustfmt::skip]` on every item); no field, variant or archived layout of
this contract changed. What breaks is the trait identity under `datom`: every
type now implements datom-codec 0.32.2's `Datomizable` and `Composing`, and
`HorizonDefinition` comes from horizon-lib 0.14.0. A consumer (meta-signal-lojix,
Lojix) repins this revision together with signal 8.0.0, horizon-lib 0.14.0,
datom-codec and protos 0.32.2 in one step; `cargo tree -d` then shows one
datom-codec. The signal frame itself is whatever signal 8.0.0 defines; a
Nexus and its clients move together.

# 5.0.0 to 6.0.0

`horizon-lib` moves from 0.12.0 (`ee8d6f8d27eb6e200504807971ffdd26aaca7ed1`)
to 0.13.0 (`a3ddaf8685b920093a2328b85ba350a04e11477a`).

`HorizonDefinition` is part of this contract: `TestDefaults` carries
`Option<HorizonDefinition>` on the wire. Horizon 0.13.0 changes its archived
layout. `NodeCapability::TailnetClient` now carries a `SecretReference`,
`NodeCapability::TailnetController` carries the certificate authority and the
TLS certificate and key references, `NodeCapability` gains `UsbDownlink`, and
`RouterInterfaces` gains an eighth field, `country_code`.

Breaking: the rkyv archive of every message that can hold a
`HorizonDefinition` changes. Consumers repin and bump. `ethos-zero` and
`datom-codec` are unchanged, and `src/generated/signal.rs` is byte-identical.
The contract fixture now carries a router with a country, a tailnet
controller, a tailnet client and a USB downlink.

# 4.1.1 to 5.0.0

`DeploymentTerminalReason` gains `ClosureCopyFailed`.

A closure copy that fails was reported as `BuilderUnreachable`. A copy runs
`nix copy --substitute-on-destination --to <store-uri> <path>`: it engages no
builder at all, so that reason was false whatever the cause — an unreachable
target store, a refused signature, a full disk, or a malformed transport.
`BuilderUnreachable` and `SubstituterUnreachable` keep their own meanings; the
copy stage now names itself, exactly as `EvaluationFailed` and `BuildFailed`
were split out of `FlakeReferenceMalformed` in 3.0.0.

Breaking: the enum gains a variant, so its rkyv archive changes. Consumers
repin and add the arm.

# 4.1.0 to 4.1.1

A repin only. The producer chain settles on its final heads: `protos` 0.30.1
(`171b21f65337983ab624b7b906397a4f1f92c5a3`), `datom-codec` 0.26.3
(`627db67f2655efd9f786864009955005fd8ab2ad`), `ethos-zero` 8.0.1
(`de3d9928b156f2e1a92d060b7817af201abfdbef`), `signal` 3.0.2
(`8f9a0deb701cebbea518679548df4a795affc918`), `horizon-lib` 0.10.1
(`40d04d2504fee619e9b2b2564b8a769a3a9d6049`).

No type in this contract changed, and `src/generated/signal.rs` regenerates
byte-identical under ethos-zero 8.0.1 — `build.rs` asserts it on every build.
`Cargo.lock` carries exactly one revision of each of our crates.

Consumers repin the revision and change nothing else.

# 4.0.0 to 4.1.0

`horizon-lib` moves to 0.10.0 (`a56330451934d682ae15612acd49924356ec0205`),
which rehomes its free decode/compose/project functions onto traits. No type
in this crate changed, but `HorizonDefinition` is re-exported through the
contract, so a consumer pinning this crate pins that horizon-lib and must
import `DatomDecoding` and `Projecting` where it called the old free
functions. See horizon-rs UPGRADES.md.

# 2.0.0 to 4.0.0

Three changes to the ordinary contract, all breaking.

## A failure now carries the evidence a retry needs

`DeploymentFailure` gained a third field:

```
-DeploymentFailure.{ DeploymentFailureStage DeploymentTerminalReason }
+DeploymentFailure.{ DeploymentFailureStage DeploymentTerminalReason Option<FailureEvidence> }
+FailureEvidence.{ Option<FailedCommand> FailureDetail DetailTruncated }
+FailedCommand.{ CommandProgram Vector<CommandArgument> Option<ExitCode> }
```

Until now a failed deployment reported only a stage and one of eleven generic
reasons. The subprocess stderr that named the actual cause was captured by the
runtime and thrown away, so `Query.ByDeployment` could say *what phase* broke
and never *what broke*. `FailureEvidence` always carries the bounded tail of what the
failing stage printed, and `detail_truncated` says whether it was cut. The
command is optional within it: a stage that ran a subprocess names the
program, its arguments, and its exit code when the process reported one
(a process killed by a signal reports none); a stage that failed without
running one — a Horizon projection, an internal invariant — carries the
detail and no command.

The detail is redacted by the producer: any line containing a credential term
is dropped rather than stored. It is bounded, not a log stream — a Nexus does
not become a journal.

`None` for the whole evidence is the honest value where a failure carries
nothing to report — an admission rejection decided before any stage ran.

## The reason enum stops conflating evaluation with build

`DeploymentTerminalReason` gained `EvaluationFailed` and `BuildFailed`. Both
stages previously reported `FlakeReferenceMalformed`, which was true of
neither: a flake that evaluates and then fails to build is not a malformed
reference. Consumers matching exhaustively on the enum add the two arms.

## `CheckHostKeyMaterial` is gone

Removed from the request set, with `KeyMaterialChecked`,
`KeyMaterialCheckRejected`, `KeyMaterialQuery`, `KeyMaterialReport`,
`KeyMaterialMismatch`, `KeyMaterialConcern`, `MismatchValue`, `OperatorHint`,
`RejectedKeyMaterialCheck` and `KeyMaterialCheckRejectionReason`.

The verb was answered by a stub that reported an empty mismatch vector for
every node, and the adapter on the producing side discarded the vector
unconditionally. A security check that always answers "no mismatch" is worse
than no check: it can only mislead the operator who trusts it. Nothing
compared published key material against a live host, and nothing could — the
verb sat on the synchronous store-read path with no effect behind it.

If the check is wanted, it returns as an effect-backed verb with its own
pipeline stage, comparing the Horizon-published `ssh_public_key` and
Yggdrasil key view against the live host. That is a different contract from
this one, and it is not written yet.

# 1.2.0 to 2.0.0

The Signal frame type and its three kinds left this crate. `Signal<T>`,
`Signalizable`, `ByteViewable`, and `Restorable<T>` were defined here, in a
copy byte-identical to the one in every other contract crate. They now live
once, generically, in the `signal` repository, and this crate depends on it.

There is no compatibility path. A consumer changes its imports:

```rust
-use signal_lojix::{ByteViewable, Restorable, Signal, Signalizable, Query, Response};
+use signal::{ByteViewable, Restorable, Signal, Signalizable};
+use signal_lojix::{Query, Response};
```

and adds the dependency:

```toml
signal = { git = "https://github.com/LiGoldragon/signal", rev = "626e407be520a7a12f39b1d06c56ec423f3b3d09" }
```

The behavior is unchanged: the same rkyv bytes, the same validation on
restore. `Signalizable` and `Restorable<T>` are blanket implementations now,
so every contract type has them without the crate writing anything.
