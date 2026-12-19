# Cross-device execution capabilities

For linked installations, capability-advertisement layers, placement resolvers and optional
remote isolated-environment hosts. Linked installations of the same owner can optionally
share what isolated environments they host and run isolated work for one another without
exposing personal desktops, roaming credentials or degrading single-device use.

**Example:** One linked computer has a different operating system or hardware from the
caller. To verify an OS-specific installer, the caller uses an authorized isolated
environment on the peer without exposing its personal desktop or copying credentials; when
that peer is offline or unlinked, the caller runs portable checks locally and states
plainly what remains unverified.

## Minimal interface

Read these operations under [composition](composition.md#reading-the-minimal-interfaces);
exact wire schemas, transports and user interfaces remain with serving owners.

| Operation | What callers can rely on |
| --- | --- |
| Advertise / Inspect capabilities | Observed `os`, `arch`, `hardware`, `substrates`, readiness and freshness for a verified peer with explicit advertisement consent or an active hosting grant; strictly descriptive. |
| Grant / Manage hosting access | Explicit, directional, revocable isolated-hosting grant authorized by the hosting installation's owner and bound to cryptographically verified peer identity, separate from status and personal-desktop control. |
| Provision / Invoke / Observe / Cancel hosted environment | Peer- and operation-bound isolated execution reusing [Tool](tool.md), [work authority](work-authority.md) and [continuity](work-continuity.md), with bounded named I/O, local host stop/wipe and explicit settlement or retention. |

## Commitments

- **Describe capabilities without granting use.** Advertise `os`, `arch`, `hardware`,
  `substrates`, readiness and freshness only to verified peers with explicit advertisement
  consent or an active hosting grant—never implicitly over a status-only link. Describing
  capabilities, being linked or being reachable never grants use, placement, data transfer
  or personal-device control. Saved configuration and observed readiness stay distinct;
  stale, expired or missing observations stay unknown.
- **Require an explicit, separate hosting grant.** Remote isolated hosting requires an
  explicit, directional, revocable grant authorized by the hosting installation's owner
  and bound to cryptographically verified peer identity and scope; matching names never
  merge identities. It is strictly separate from status/monitoring and personal desktop or
  browser control—never implying personal apps, browser sessions, arbitrary host files, a
  host shell or reverse control—and declining or revoking it leaves other approved
  capabilities intact.
- **Keep the host owner in charge and containment intact.** Show active and resumable
  hosted guests locally, provide unconditional local **Stop** and **Wipe / Forget**
  regardless of peer availability, and enforce an explicit finite capacity bound rather
  than evicting local work or overloading the host. The hosting installation enforces each
  guest's advertised isolation from outside the guest, where the guest cannot change it: a
  guest advertised as offline has no external egress; a guest with internet access cannot
  reach the host's loopback or local networks. Input and output are named, path-safe and
  size-bounded and never expose arbitrary host folders. Disconnect, revocation or
  unlinking halts new admission immediately and never weakens containment before confirmed
  teardown or settlement. After revocation or unlinking, disposable guests are torn down
  and purged once settled; resumable guests are closed to remote access and stay locally
  wipeable (or are purged per the host's disclosed policy). Remote destructive reset or
  forget requires explicit confirmation and wipes guest-local state.
- **Never roam credentials or personal sessions.** Linking or remote hosting never copies,
  syncs or migrates provider API keys, host tokens, owner credentials or personal browser
  sessions/cookies onto a peer or into a guest. Model inference stays caller-brokered and
  revocable on Stop/Cancel. User-entered sign-ins inside a resumable hosted guest stay
  confined there and are destroyed on confirmed reset, forget or host wipe.
- **Bind work to its peer and reconcile honestly.** Durably bind each hosted operation to
  verified peer, active grant and operation identity before acceptance under
  [work authority](work-authority.md); never silently migrate it to another peer or fall
  back to an unisolated host surface. Revocation, Stop, Cancel, Pause, Resume, timeout and
  disconnect honor [work authority](work-authority.md) and [continuity](work-continuity.md):
  revocation halts admission and settles or cancels started work; disconnect or lost
  acknowledgments leave uncertain effects unknown without blind replay, retaining
  unresolved ownership and unconfirmed settlement until reconciled with the peer.
- **Preserve single-device use and honest OS/hardware claims.** Linked peers and remote
  hosting are optional—no central service, fleet registry, relay, paid cloud compute or
  secondary machine is required—with zero extra setup, prompts or regressions when peers
  are absent, offline or declined. Eligible authorized ready peers may be selected
  automatically for OS- or hardware-exact work with zero routine user actions and without
  expanding authority; otherwise run portable checks locally (or decline OS-exclusive
  actions cleanly) and state in one line both what was verified locally and what remains
  `not checked`. Native OS/architecture claims require actual execution on that OS and
  architecture per [installations](installations.md).

## Reuse and addition

**Reuse:** [Composition](composition.md), [Connection](connection.md), [Tool](tool.md),
[work authority](work-authority.md), [continuity](work-continuity.md) and
[installations](installations.md) own identity, authorized bridges, operation lifecycles,
authority, continuity/reconciliation and the single-computer baseline.

**Constellation addition:** A shared seam separating descriptive capability advertisement
from remote isolated-hosting grants and personal-desktop control, keeping credentials
caller-side and binding hosted work to its verified peer without a central service.

**Check:** Probe a status-only link for capability scraping or remote execution (both fail
closed) and a hosting-only peer for personal desktop, browser, host paths and shell;
confirm local host visibility, capacity-bound rejection and offline local Stop/Wipe.
Inspect peer environment, guest filesystem and logs during caller-brokered inference for
leaked credentials. Disconnect and revoke mid-run; confirm admission halts, containment
holds through settlement, disposable data purges and resumable remote access closes on
revocation, no silent migration or blind replay occurs, and unresolved
ownership/settlement survives restart. Run the same OS-specific check with no peers, an
offline peer and an authorized peer to confirm zero single-device degradation, zero
routine user actions when an authorized peer is ready, and an honest one-line report of
local checks and what remains `not checked`.

**Left open:** Wire formats, transports, enrollment/management UI, hypervisor, container
or isolation engines, and tie-breaking among equally compliant peers.

**Not covered:** Multi-hop delegation, multi-owner compute pools and relay brokers each
need their own agreement.
