# Cross-device execution capabilities — v1 (DRAFT)

- **Status:** `DRAFT` (candidate scope — **not** requesting `FROZEN` promotion yet; see [Conformance and Freeze Bar](#conformance-and-freeze-bar))
- **Clause prefix:** **EC**
- **Owner:** `amplifier-constellation` (shared cross-installation boundary; exact wire formats, transports, and UI remain with their serving owners per [Composition](composition.md#reading-the-minimal-interfaces) and [family.toml](../family.toml))
- **Parent:** [Constellation vision](../docs/VISION.md)
- **Builds on:** [Composition](composition.md), [Connection](connection.md), [Tool](tool.md), [Work authority](work-authority.md), [Work continuity](work-continuity.md), and [Managed installations](installations.md)
- **Related product contracts:** `microsoft/amplifier-unified` [`contracts/computers.v1.md`](https://github.com/microsoft/amplifier-unified/blob/main/contracts/computers.v1.md), [`contracts/device-connections.v1.md`](https://github.com/microsoft/amplifier-unified/blob/main/contracts/device-connections.v1.md), and [`contracts/execution-environments.v1.md`](https://github.com/microsoft/amplifier-unified/blob/main/contracts/execution-environments.v1.md) (`DRAFT`, published via `microsoft/amplifier-unified#3164`)

Proposed obligations only; no locked contract has been modified and no central Constellation provisioning, identity, or fleet service is required.

**Example:** A person working on a Mac has linked their Windows PC and Linux workstation. When asked to verify a Windows installer, Amplifier uses an authorized isolated Windows environment on the paired PC without exposing the PC's personal desktop or copying API keys; when the PC is offline or unlinked, Amplifier completes portable checks locally and states plainly that Windows-native installation was not verified.

## Evidence motivating this draft

### Observed in current source and merged checks

- **Installation linking currently exposes status only (`microsoft/amplifier-unified` at `5c1ebb4ce`, `amplifier_web/linked_instances.py:1,24-25,306-309`):**
  Opt-in installation links expose only `/api/linked-instances/v1/peer/{enroll,status}` with `scope: "status"` (`"Status is the only peer capability."`). No cross-device execution-capability advertisement or remote private-computer hosting grant exists yet.
- **Local placement currently has no peer routing (`microsoft/amplifier-unified` at `5c1ebb4ce`, `amplifier_web/execution_placement.py:1-18`):**
  The read-only placement seam resolves four local kinds (`separate_browser`, `host_docker`, `sandbox_vm`, `personal_computer`) and does not yet consume linked-peer capabilities.
- **Unified peer-link identity and boundary invariants already exist (`microsoft/amplifier-unified` at `5c1ebb4ce`, `contracts/computers.v1.md:34-46` and `contracts/device-connections.v1.md:64-66`):**
  One **Link computer** / **Manage access** journey already requires verified peer identity, explicit per-capability grants, no implicit control from linking (`"A linked Unified instance is not implicitly a control connection"`), no credential copying, no reverse control, and no identity merging on matching names.
- **Single-computer native baseline and honest OS claims are already required (`microsoft/amplifier-constellation` at `407c6a0`, `contracts/installations.md:94-118`):**
  Locally hosted installations must work on one computer (Windows 11, macOS, Linux; additional machines optional), and native support claims require actual execution on the named OS and architecture.
- **Observed HVF firmware boot and suspend/resume on bundled QEMU 11.1.4, while native cross-OS execution remains host-OS-bound (`bkrabach/amplifier-smart-tool-sandbox` at `ad62c4a`, pinned in `microsoft/amplifier-unified#3178` at `5c1ebb4ce`):**
  Observed HVF firmware boot and suspend/resume on bundled QEMU 11.1.4 — alongside host-tested fail-closed cross-platform `internet-only` networking (`getifaddrs` + connected-subnet `ifa_netmask` LAN blocking) — demonstrate local isolated Linux VM primitives on Apple Silicon macOS and Linux; end-to-end guest-Reach and cross-device execution remain feasibility/unqualified, and native Windows (e.g., Windows Sandbox) and native macOS checks still depend on matching host OS or hardware.

### Source-inspected as feasible (not yet demonstrated end-to-end)

- **Typed peer capability and hosting extensions:** `DirectTransport` (`microsoft/amplifier-unified` at `5c1ebb4ce`, `amplifier_web/linked_instances.py:129-137`) enforces typed peer calls without forwarding generic URLs or app actions, making typed capability advertisement and explicit hosting operations feasible without a central broker and consistent with [Connection](connection.md) and [Tool](tool.md).
- **Not yet demonstrated:** Cross-device capability advertisement, Link / Manage Access hosting-grant UX, remote isolated-environment lifecycle reconciliation across disconnect/restart, and cross-OS placement (such as a Mac invoking a hosted Windows Sandbox or Linux KVM guest on a linked peer) have not yet been implemented or verified end-to-end.

## Scope and seam

### Who builds against this

Owners of linked Amplifier installations, peer-connection and capability-advertisement layers, execution placement resolvers, remote isolated-environment hosts, and client **Link computer** / **Manage access** experiences.

### What it governs

Optional peer-to-peer **execution capability advertisement** and **isolated private-computer / clean-room hosting** among linked installations belonging to the same owner:

1. **Capability advertisement** — sharing observed host OS, architecture, relevant hardware resources, available isolated execution substrates, readiness, and freshness with verified linked peers that have explicit capability-advertisement consent or an active hosting grant.
2. **Remote isolated hosting** — optionally hosting disposable clean-rooms, disposable internet-only rooms, resumable isolated private computers, or isolated container/OS environments on one linked installation for work originating on another.

### Minimal logical interface

Read these operations under [Composition](composition.md#reading-the-minimal-interfaces); exact wire schemas, transports, and UI stay with serving owners.

| Operation | What callers can rely on |
| --- | --- |
| Advertise / Inspect capabilities | Observed `os`, `arch`, `hardware`, `substrates`, readiness state, and observation freshness for a verified peer with explicit capability-advertisement consent or an active hosting grant; strictly descriptive and never an execution grant. |
| Grant / Manage hosting access | Explicit, directional, revocable hosting authorization bound to verified peer identity in the existing Link / Manage Access journey, distinct from status and personal-desktop control. |
| Provision / Invoke / Observe / Cancel hosted environment | Peer- and operation-bound isolated execution reusing [Tool](tool.md), [Work authority](work-authority.md), and [Work continuity](work-continuity.md), with bounded named input/artifact transfer, host-owner stop/wipe control, and explicit cleanup or retention of unresolved ownership / unconfirmed settlement. |

### Canonical ownership seam

- **`execution-capabilities` (this draft)** is the single canonical home for cross-installation capability advertisement semantics, the separation between remote hosting grants and personal-desktop control, cross-peer credential non-migration, peer-bound work continuity, and single-device non-degradation / honest fidelity reporting.
- **[Work authority](work-authority.md) and [Work continuity](work-continuity.md)** retain canonical ownership of acceptance, limits, Stop/Cancel/Pause/Resume, revocation, and unknown-effect reconciliation; this draft links to them rather than redefining them.
- **[Managed installations](installations.md)** retains canonical ownership of native single-computer setup, saved connections, updates, and verified restoration.
- **Product-local execution contracts** (such as `amplifier-unified`'s `execution-environments.v1` `DRAFT` and `computers.v1.md`) own single-installation execution classes, local VM/network isolation mechanisms, and local verification receipt states. While this document remains `DRAFT`, no locked contract normatively delegates to it. Cross-device capability advertisement and isolated hosting operate at the installation and connection boundaries and require no changes to `amplifier-core`.

## Normative promises

1. **EC1 — Capability advertisement is descriptive, never an authority grant.**
   An installation advertises observed execution capabilities only to verified linked peers with explicit link consent for capability advertisement or an active `EC2` hosting grant — never implicitly over a minimal status-only link. Advertised capabilities may include `os`, `arch`, relevant `hardware` (such as virtualization acceleration or GPU), and available `substrates` (such as isolated VM, disposable offline clean-room, disposable internet-only room, container engine, or Windows Sandbox), together with observed readiness and observation freshness.
   - Advertising a capability, being linked, or being reachable **never** grants execution permission, automatic workload placement authority, data-transfer permission, or personal desktop/browser control (consistent with [Composition](composition.md) and [Connection](connection.md)).
   - Advertised state distinguishes saved configuration from observed readiness; stale, expired, or missing observations stay unknown rather than assumed ready (consistent with [Managed installations](installations.md) #7–#8).

2. **EC2 — Explicit hosting grant, distinct from desktop control.**
   Hosting isolated private computers, disposable clean-rooms, or isolated container/OS environments for another linked installation requires an **explicit, directional, revocable hosting grant** authorized by the hosting device's owner inside the existing Link / Manage Access journey.
   - A hosting grant is strictly scoped to isolated guest environments and **never** implies or confers access to the host device's personal desktop, open personal applications, personal browser sessions, arbitrary host files, arbitrary host-shell access, or reverse control of the calling installation — never through hosting authority; independently granted desktop authority remains separate and is governed by `computers.v1.md` (preserving its peer-link invariants).
   - Conversely, linking for status/monitoring or granting personal-desktop control never implicitly enables remote isolated-environment hosting.
   - Grants bind to verified cryptographic peer identity, direction, and explicit capability scope; matching device names never merge identities. Declining or revoking the hosting grant leaves other approved capabilities (such as status or single-device operation) intact.
   - **Host-side visibility, owner stop/wipe control, and explicit capacity bound:** The hosting installation makes active and resumable hosted guests visible to the hosting device's owner in local controls and provides unconditional local **Stop** (terminate running guest) and **Wipe / Forget** (destroy guest-local state) controls regardless of whether the calling peer is online or cooperative. Hosted execution obeys an explicit, finite host-side capacity bound (such as concurrent guest count and host resource ceilings) enforced at the hosting device; requests exceeding capacity are rejected explicitly rather than silently evicting local work or overloading the host ([Work authority](work-authority.md), [Work continuity](work-continuity.md)).
   - **Containment and guest-data handling on disconnect, revoke, or unlink:** Hosted isolated environments enforce their own isolation boundaries on the hosting device: disposable offline clean-rooms block all external egress; hosted internet-only rooms and resumable private computers enforce host-loopback and local-network (LAN) blocking outside the guest; input copies and exported artifacts are explicitly named, path-safe, and size-bounded without exposing arbitrary host folders. Disconnect, hosting revocation, or unlinking halts new admission immediately and **never** weakens containment — existing guest isolation, bounded I/O, and lifecycle enforcement remain active until confirmed teardown or settlement. On revoke or unlink, disposable clean-rooms and internet-only rooms are torn down and their guest-local data purged once settled, while any resumable hosted private computer is frozen from remote access and remains locally visible to the host owner for immediate wipe/forget (or purged per the host's disclosed revocation policy, never left accessible to the revoked peer). Destructive reset/forget of a hosted resumable private computer initiated remotely requires explicit confirmation and wipes its guest-local state.

3. **EC3 — No credential migration and strict work-authority binding.**
   Linking installations or authorizing remote hosting **never** copies, syncs, replicates, roams, or migrates provider API keys, host account tokens, owner credentials, or personal browser sessions/cookies onto the peer or into a hosted guest.
   - Model inference used by tools driving a hosted environment remains caller-side / host-brokered under the originating installation's authority and revocable on Stop or Cancel. Explicitly authorized website sign-ins entered by the user inside a resumable hosted private computer stay confined to that guest's persistent state and are destroyed by confirmed reset/forget or host-owner wipe.
   - Every remotely hosted operation durably binds to its verified peer identity, active hosting grant, and operation identity before acceptance ([Work authority](work-authority.md) "Accept once" and "Enforce at the resource"). Accepted work **never** silently migrates to a different peer or falls back to an unisolated host surface on disconnect, latency, or peer unavailability.
   - Revocation, Stop, Cancel, Pause/Resume, timeout, and disconnect honor [Work authority](work-authority.md) and [Work continuity](work-continuity.md): revocation halts new admission and settles or cancels started operations under their cancellation contract; disconnect or lost acknowledgment leaves in-flight remote effects `unknown/unresolved` until reconciled with the owning peer, never replaying uncertain work blindly and never discarding records of unresolved ownership / unconfirmed settlement prior to confirmed terminal settlement.

4. **EC4 — Single-device non-degradation and honest fidelity reporting.**
   Linked peers and cross-device hosting are strictly optional; no mandatory central Constellation scheduler, fleet registry, relay, cloud-hosted paid compute provisioning, secondary machine, or change to `amplifier-core` is required ([Composition](composition.md), [Managed installations](installations.md)).
   - Every single-device workflow remains fully functional with zero additional setup steps, prompts, or regressions when no peer is linked, when linked peers are offline, or when remote hosting is declined.
   - When work calls for OS- or hardware-exact execution or verification (for example, testing a Windows installer from a Mac, or running a GPU or native Linux KVM workload) and an authorized eligible peer is ready, automatic placement may select that peer with zero routine user strokes and without expanding granted authority.
   - When no eligible authorized peer is ready, the caller runs whatever portable checks remain valid locally (or declines an OS-exclusive action cleanly) and states plainly in one line what was verified locally and what exact OS or hardware fidelity remains unverified (`not checked`). A caller **never** claims native Windows, macOS, or Linux verification from a different OS or an emulated substitute. Subjective tie-breaking preferences among equally compliant authorized peers are **`NOT-ASSERTABLE`** (Converge §3.3).

## Surface conformance matrix

Legend: **REQUIRED** (must satisfy full clause), **IDIOM** (satisfies clause using a surface-native mechanism with an explicit disclosed boundary; implementations may not offer more than the contract permits for that surface), **EXCLUDED** (not applicable to this surface; attempting to claim or exercise it is a conformance violation).

| Clause / Requirement | Single-device (no linked peers) | Status-only link | Isolated hosting only (hosting-granted peer) | Personal-desktop link (Reach control) | Offline / revoked peer |
| --- | --- | --- | --- | --- | --- |
| **EC1 — Descriptive capability advertisement (`os`, `arch`, `hardware`, `substrates`, freshness)** | EXCLUDED (local-only observation) | EXCLUDED (minimal status-only link exposes status only; requires explicit link consent or an active hosting grant) | REQUIRED | IDIOM (peer readiness or explicitly consented capability advertisement only; never implies hosting grant) | REQUIRED (stale/unavailable/revoked state stays unknown or revoked; never assumed ready) |
| **EC1 — Advertising or linking confers execution authority** | EXCLUDED | EXCLUDED | EXCLUDED (requires explicit EC2 grant) | EXCLUDED (requires explicit desktop-control grant) | EXCLUDED |
| **EC2 — Remote isolated guest hosting (clean-room / private computer / isolated substrate, host visibility, local stop/wipe, capacity bound)** | EXCLUDED | EXCLUDED | REQUIRED | EXCLUDED (never through desktop-control authority; independently granted EC2 hosting authority remains separate) | EXCLUDED (new admission); REQUIRED (existing guest isolation, bounded I/O, local host-owner stop/wipe, and lifecycle enforcement until confirmed teardown or settlement) |
| **EC2 — Access to peer's personal desktop, open apps, personal browser, arbitrary host files, or host shell** | EXCLUDED | EXCLUDED | EXCLUDED (never through hosting authority; independently granted desktop authority remains separate) | IDIOM (never through hosting authority; independently granted desktop authority remains separate, governed exclusively by `computers.v1.md`) | EXCLUDED |
| **EC2 — Host loopback/LAN block (internet-only) or offline block + bounded named I/O** | EXCLUDED (governed by local product contract) | EXCLUDED | REQUIRED | EXCLUDED | EXCLUDED (new admission); REQUIRED (existing guest isolation, bounded I/O, and lifecycle enforcement until confirmed teardown or settlement — disconnect or revocation never weakens containment) |
| **EC3 — Zero migration/roaming of host/provider credentials or personal browser sessions/cookies** | REQUIRED | REQUIRED | REQUIRED (inference stays caller-brokered) | REQUIRED | REQUIRED |
| **EC3 — Peer-bound work identity (no silent migration on disconnect/unavailability)** | EXCLUDED | EXCLUDED | REQUIRED | REQUIRED | REQUIRED |
| **EC3 — Revocation, Stop/Cancel & `unknown/unresolved` reconciliation (no blind replay)** | REQUIRED (local continuity) | IDIOM (status read fails cleanly on revocation) | REQUIRED | REQUIRED | REQUIRED (unresolved ownership / unconfirmed settlement retained until reconciled) |
| **EC4 — Full single-device operation without peers & honest 1-line fidelity reporting** | REQUIRED | REQUIRED | REQUIRED | REQUIRED | REQUIRED |

## Backlogged

Items intentionally excluded from active `DRAFT` scope until their named promotion triggers are met:

1. **Multi-hop / transitive peer delegation (`A → B → C`):**
   - **Promotion trigger:** Ratified single-hop `execution-capabilities.v1` (`FROZEN`) **and** an explicit multi-hop provenance, revocation-propagation, and authorization-chain threat model.
2. **Multi-owner or shared team compute pools (linking devices across different owners or organizations):**
   - **Promotion trigger:** Separate multi-tenant authorization, accounting, and resource-isolation contract verified end-to-end.
3. **Automatic WAN discovery or relay brokers for peers behind strict NAT:**
   - **Promotion trigger:** Separate relay transport and end-to-end peer-authentication contract that keeps any relay optional and preserves the no-central-service invariant.

## Reserved

None reserved yet. *(This section is strictly for intentionally held-back contract, capability, or interface names; behavioral prohibitions and out-of-scope architectural boundaries — including no implicit personal-desktop/host-shell access, no credential or browser-cookie roaming, no mandatory central scheduler/fleet registry or paid cloud compute requirement, and no `amplifier-core` changes — live directly in [Scope and seam](#scope-and-seam) and [Normative promises](#normative-promises) `EC1`–`EC4`.)*

## Conformance and Freeze Bar

This document is **`DRAFT`** and does **not** request promotion to `FROZEN`. Per Converge Protocol §5 (*From draft to locked: the lock bar (Freeze Bar)*), all four conditions below must hold — nothing substitutes for any of them — and only the intent steward marks a document locked (`FROZEN`):

1. **The spec is written.**
2. **A machine-checkable conformance kit exists, with at least one discriminating good/bad fixture pair.** *(Covering every `EC1`–`EC4` clause and every `REQUIRED`/`EXCLUDED` cell in the surface conformance matrix, with subjective peer tie-breakers explicitly marked `NOT-ASSERTABLE`.)*
3. **At least one real implementation passes it.**
4. **A worked example exists end-to-end.**

Only after all four conditions hold does the intent steward issue an explicit `FROZEN` ratification decision.

### Additional cross-device qualification (additive; does not substitute for §5 Freeze Bar)

Beyond the four §5 Freeze Bar conditions required to lock this contract, combined cross-device qualification verifies:

- **Authority separation, host controls & credential hygiene:** Attempting remote execution or implicit capability scraping over a minimal status-only link fails closed; an isolated-hosting-only peer refuses personal-desktop, personal-browser, arbitrary host-path, and host-shell access; the hosting device displays active/resumable hosted guests, enforces its capacity bound explicitly, and lets the host owner stop or wipe guests locally even when the caller is offline; inspection of peer process environment, guest filesystem, and logs during caller-brokered inference confirms zero copied provider API keys or owner tokens.
- **Peer-bound continuity, containment & revocation:** Disconnecting mid-run or revoking/unlinking the hosting grant halts new admission, keeps existing guest isolation and bounded I/O strictly enforced until confirmed teardown or settlement, tears down and purges disposable guests once settled, freezes resumable hosted guests from remote access while exposing host-owner wipe/forget, prevents silent migration to another peer or unisolated fallback, leaves uncertain in-flight effects `unknown/unresolved` without blind replay, and preserves records of unresolved ownership / unconfirmed settlement across host restart until reconciled.
- **Single-device baseline & honest fidelity:** Running the same OS-specific verification workflow with no peers, an offline peer, and an authorized cross-OS peer (e.g., macOS calling a paired Windows or Linux host) verifies zero degradation when single-device, zero routine user strokes when an authorized peer is ready, and a plain one-line `not checked` fidelity disclosure when exact OS/hardware is unavailable.
- **Downstream promotion alignment:** `DRAFT` scope ratification of this contract together with a demonstrated end-to-end single-device vertical slice for `EE1`–`EE5` satisfies the promotion trigger to admit linked-device placement into `DRAFT` scope in `microsoft/amplifier-unified`'s `execution-environments.v1` (`DRAFT`, Backlogged #1). Locking (`FROZEN`) any linked-device placement promises in `execution-environments.v1` requires `FROZEN` ratification of this contract (all four Converge §5 Freeze Bar conditions satisfied).

## Decision

- **Decision requested from intent steward (DRAFT review):** **ratify DRAFT scope**, **ratify as edited**, or **decline (with reason)**.
- **Publication gate:** Candidate draft only; remains `DRAFT` until all four Freeze Bar conditions above are demonstrated and promoted separately.

## Changelog

| Date | Change | Evidence |
| --- | --- | --- |
| 2026-12-18 | Initial `EC1`–`EC4` candidate proposal (`Status: DRAFT`) covering optional cross-device execution capability advertisement, explicit isolated-hosting grants distinct from desktop control, caller-brokered credentials and peer-bound continuity, and single-device non-degradation with honest fidelity reporting. | Source inspection of `microsoft/amplifier-unified` at `5c1ebb4ce` (`amplifier_web/linked_instances.py`, `amplifier_web/execution_placement.py`, `contracts/computers.v1.md`, `contracts/device-connections.v1.md`), `microsoft/amplifier-constellation` at `407c6a0` (`contracts/installations.md`, `contracts/work-authority.md`, `contracts/work-continuity.md`), and `bkrabach/amplifier-smart-tool-sandbox` at `ad62c4a`; proposed checks are acceptance obligations, not yet cross-device implementation evidence. |
| 2026-12-18 | Review polish on `microsoft/amplifier-constellation#98`: tightened offline/revoked matrix rows so disconnect/revocation excludes new admission while requiring existing guest containment and lifecycle enforcement until confirmed teardown/settlement; renamed hosting matrix column to `Isolated hosting only` and clarified separate personal-desktop authority; replaced `"proven"` with observed QEMU 11.1.4 HVF firmware boot and suspend/resume evidence; restored Converge §3.2 IDIOM ceiling; limited `Reserved` to held-back names while moving behavioral prohibitions into Core `EC1`–`EC4`; tied `EC1` advertisement to explicit link consent or hosting grant (not implicit on status-only links); added `EC2` host-side guest visibility, local owner stop/wipe, capacity bound, and revoke/unlink guest-data handling; aligned terminology with Constellation (`unresolved ownership / unconfirmed settlement`); and distinguished `DRAFT` vs `FROZEN` ratification for downstream `execution-environments.v1` promotion. | Astra 6.3, Fable 5.2, and `converge:protocol-authority` review findings on `microsoft/amplifier-constellation#98`; `microsoft/amplifier-unified#3164` published `contracts/execution-environments.v1.md` (`DRAFT`). |
