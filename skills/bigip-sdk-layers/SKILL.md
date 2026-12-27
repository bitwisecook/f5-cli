---
name: bigip-sdk-layers
description: Choose and use the native bigip-control-rs SDK for an application or agent. Route BIG-IP configuration, observation, qualification, estate execution and recovery to the right layer and language binding.
---

# BIG-IP SDK layers

Choose the API for the programme's task and its installed SDK release. A file query, a checked device change and an estate rollout need different evidence. Read [Choose a programme API](references/choose-api.md) before selecting a binding or a raw driver.

- A host supplies intent, policy and the worker environment. The application defines the workload. The estate owns placement, dependencies and the order of work across authorities.
- The model defines object identities, values, links and observation states. A view holds evidence from one load. Select the authority through its adaptor to obtain a device handle.
- The device uses the configured driver tree to read or carry checked operations. Each driver handles a native protocol or format. A transport carries its requests or supplies its bytes. The catalogue defines the typed shape and scope that the SDK supports.
- A draft records intended edits. Preview uses the evidence already held. Qualification checks fresh evidence and the exact operation, driver and authority. The executor records admission, attempts and readback in the journal.

Check each method's call style. Selecting a device, creating a key and editing a draft are local calls. An asynchronous read or outcome wait must be awaited where the binding specifies it. Keep a caller timeout separate from a stop request.

For a mutation or an uncertain result, read [Checked execution and recovery](references/checked-execution.md). Use the existing request and run identity to resolve a possible submission before trying another mutation.
