---
name: bigip-traffic-map
description: Explain BIG-IP traffic through a virtual server using per-side profiles, HUD filter attachments and iRules event evidence. Use for clientside and serverside stacks, event eligibility and order, PCAP correlation, or a proposed change to the shared traffic map.
---

# BIG-IP traffic map

Use the [shared traffic map](https://github.com/bitwisecook/bigip-traffic-map) for profile relationships and event rules. Use the configuration and traffic evidence to establish what applies to a particular virtual server.

1. Identify the virtual server by its full path. Record the BIG-IP version and build, configuration source, and traffic or capture scope. Keep a saved configuration tied to its capture time.
2. Resolve each attached profile to its type, configured context and parent settings where relevant. Build separate clientside and serverside stacks. Keep the profile type's allowed side separate from the attachment's context. Apply an all-context attachment only where the profile type permits it.
3. Match the stacks to event side, transport, profile gates and setup conditions in the pinned map. Identify the attached iRule and its handler. Account for the branch and connection reuse when they affect the trace.
4. Label each conclusion as configured, predicted, simulated or observed. Report which source supports it, which traffic leg it describes and any missing evidence. Require trace evidence before you report that a handler fired.

Treat a HUD filter in the virtual-server view as a configured profile attachment. Obtain layer, side and event facts from the shared map. Keep virtual-server paths, handler instances and observations in their own evidence source.

Read [Evidence and worked examples](references/evidence.md) when you need CLI syntax, capture or counter interpretation, or the boundary for a map change.
