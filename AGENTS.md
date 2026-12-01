# Working in the Constellation umbrella

This codebase is yours: what it's for and how it's built are your call, and you'll keep building on it.

Use [Amplifier Converge](https://github.com/microsoft/amplifier-converge) as the
collaboration method. Read `docs/VISION.md` and the contracts for the next outcome.
Derive the gap by inspecting current source, capabilities and relevant behavior;
do not maintain a parallel umbrella status or gap inventory. `docs/working-together.md`
explains the local practice. Do not load every contract or historical conversation
by default.

- Use `family.toml` to find the Microsoft component that owns a behavior. This
  repository owns shared direction and composition, not every implementation.
- Inspect current source and relevant evidence. Distinguish intended behavior,
  accepted commitments, implementation and verified outcomes. A draft does not
  silently replace an agreement.
- Make ordinary decisions within delegated authority. Prepare a concrete choice
  when a shared promise or reserved decision must change; continue unaffected
  work. Do not add routine approval gates.
- Apply [Converge's decomposition guidance](https://github.com/microsoft/amplifier-converge/blob/main/contracts/system-design-and-decomposition-contract.md)
  within the work at hand. Challenge each mechanism by its outcome, simplify its
  internals too, and remove superseded code and guidance together. Judge fewer
  independent decisions, not fewer files; keep unrelated rewrites separate.
  Apply [continuity's current-dependency rule](contracts/work-continuity.md#commitments)
  when deciding whether an earlier failure blocks new work.
- Leave planning, tool choice and execution strategy to agents within their
  authority. Automate frequent operations as convenient compositions of usable
  primitives; do not make the shortcut the only permitted route. Enforce actual
  resource boundaries and explicit human controls without inventing workflow gates.
- Give shared promises one home. Keep detailed schemas, protocol behavior and
  tests with their serving component; link them here. Guides and diagrams explain
  those promises and do not create a second API specification. Removing a guide
  must not remove a commitment. When changing a promise, review its linked
  examples in the same change; do not create a separate synchronization ledger.
- Name an outcome owner, affected connections and a meaningful combined check in
  the existing work record. Carry changed direction into active work; a document
  edit alone is not completion.
- Keep current direction concise. Do not append running release histories or
  summaries of gaps that future contributors must maintain. Link evidence only
  when it supports a current claim or decision. Use [Converge's writing guidance](https://github.com/microsoft/amplifier-converge/blob/main/docs/writing-guide.md)
  to split by responsibility and audience, rather than a word-count quota.
- Keep credentials, personal profiles, transcripts, deployment details and private
  experiments outside this publication checkout.
- For documentation changes, inspect the full changed passages, check links and
  visuals, and walk through a newcomer and a changed-boundary scenario. A prose
  walkthrough is not proof of deployed behavior.

Existing repository permissions and assignment authority still govern publication
and operations. This file grants neither access to installations nor authority to
change another owner's commitments.

## Ecosystem maps

Keep this repository's README and product-page maps aligned with the
[Constellation map guide](https://github.com/microsoft/amplifier-constellation/blob/main/docs/ecosystem-maps.md)
and its canonical registry; start with this repository's
`docs/ecosystem-map.json`. When creating, renaming, splitting, retiring, or
changing a role, interface, parent, or dependency, inspect incoming and outgoing
relationships and update every affected parent/consumer map and link, including
the centralized product pages. Regenerate from source data and synchronize local
records/images rather than hand-editing generated images. Describe actual
boundaries and optional choices; a role highlight is not a compatibility claim.
Documentation work does not authorize deployment or resume paused product work.
