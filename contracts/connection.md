# Connection

For integrations between agents and working environments. A Connection makes
supported participation, context and domain operations available through an
authorized bridge.

## Minimal interface

Read these operations under [composition](composition.md#reading-the-minimal-interfaces).

| Operation | What callers can rely on |
| --- | --- |
| Describe | Connection identity, participating ends and authorized scope, with supported profiles and references to available conversations, context, tools and controls. |
| Inspect | Observed availability and freshness, limitations and remedies; where controls are offered, the outcome of a referenced control operation. |

Use the [Conversation](conversation.md) interface for participation and
[Tool](tool.md) interfaces for callable capabilities, rather than adding a generic
dispatch operation. The Connection owns platform setup, credentials, renewal,
translation, routing and delivery bookkeeping. Sources retain conversation records;
agents retain accepted work; domain resources retain action enforcement under
[work authority](work-authority.md).

Follow [continuity](work-continuity.md) for delivery and uncertainty and
[interaction](interaction.md) for shared participation. Optional shared attention
uses the single-decision responsibility in [ACP hosting](profiles/acp-hosting.md).

A Connection may offer a **requested return**: an agent asks for a later turn in
the same conversation, after a delay or at a time, for a stated purpose. The
Connection states its limits, people in the conversation can see and cancel a
pending return, and the agent learns what became of it. [Work authority](work-authority.md)
applies when it comes due, as for any turn.

## Reuse and addition

**Reuse:** Native platform authorization and APIs, existing Conversation/Tool
surfaces and supported connection controls. Installable connections expose setup,
configure, connect/disconnect, renewal, revocation and recovery as supported by
[installations](installations.md). The supplied
[saved-connection interface](https://github.com/microsoft/amplifier-constellation-instance/blob/main/docs/service-connections.md)
is one reusable management profile, not a required host or provisioning service.
Disconnect, credential revocation and removal are distinct operations.

**Constellation addition:** A common descriptor of the participating ends,
available interfaces and observed state. Being reachable or ready to supply
context does not establish permission for effects. Consumers need no knowledge of
the agent's engine, execution sessions or routing arrangement.

**Turn facts:** Each turn carries its facts as data, not only as prose: the place
and any thread, whether the audience is private or shared, who is speaking and what
kind of participant they are, who else is present, and whether the turn is addressed,
ambient or continuing accepted work. An engine new to a Connection can tell where it
is, who is speaking and who can hear without reading the prompt's wording. Serving
owners keep the keys and schema.

**Location-independent hosting:** Platform sign-in, OS-native apps or signed-in
workstation sessions need not share a host with the Agent Instance or its compute
engine. Keep platform credentials on their authorized host rather than roaming
them to the agent host. A Connection may advertise optional remote attachment
rather than requiring it under [installations](installations.md); when attaching
across hosts, use the serving owner's declared attach boundary rather than
inventing a connector-specific relay protocol. A remote connector authenticates
and verifies the agent host's identity before sending a credential. Host location
does not change [Conversation](conversation.md), [work authority](work-authority.md)
or [continuity](work-continuity.md) promises. Automatic recovery applies only to
unexpected loss while enabled and authorized—deliberate disconnect, pause or
maintenance stays stopped under [installations](installations.md)—and
reconciliation after loss follows [continuity](work-continuity.md).

**Check:** Connect to a workspace or game server, exchange input, return a result,
lose an acknowledgment, and revoke access. Can both sides establish what crossed
and what remains unavailable or uncertain without inspecting private files? Where
a connection attaches across hosts, verify that an unverified host identity or
missing authentication fails before credentials are sent, platform credentials
stay on their authorized host, unexpected loss reconciles under
[continuity](work-continuity.md), and a deliberate disconnect, pause or shutdown
stays stopped.

Transport, packaging and the arrangement of routing, context and tools remain
open. A connection is a logical bridge, not a required separate process or a new
intermediary where a supported path already exists. A Minecraft connection may
provide world tools as well as conversation participation.
