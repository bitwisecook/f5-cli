# Choose a programme API

| Need | Use |
| --- | --- |
| Inspect a configuration file or archive from a script | Use `f5-query query` with that saved source. For a programme that needs typed loaded views, use an SDK archive connection and driver. |
| Read or change one configured authority | Use its managed adaptor and device. Load typed observations. Use a checked transaction for a change. |
| Inspect an uncovered native route or command | Use the binding's raw REST or tmsh driver only if it supports the operation. Native output needs its own interpretation and evidence. Keep checked configuration changes on the managed path. |
| Coordinate application placement, traffic gates or several authorities | Use the application and estate APIs that the installed binding supports. Review participant dependencies and decide how to verify the serving path before publication. |
| Pass versioned JSON between components in a programme | Use the installed binding's in-process protocol entry for supported operations. Check the envelope and error contract of that release. |
| Work in a browser | Check the WebAssembly manual for the available archive, fixture and planning entry points. Connected appliance execution needs a native host or an authorised service. |

The SDK belongs in the programme. Use its native binding and corresponding native library from the same release. The [binding entry points and coverage matrix](https://github.com/bitwisecook/bigip-control-rs/blob/main/bindings/coverage.md#native-binding-entry-points) describe the supported surfaces. Consult the [language manuals](https://bitwisecook.github.io/bigip-control-rs/) for exact signatures and lifetime rules.

## Resolve the source and ownership

- Supply one driver per authority. If the binding offers an ordered list, give it only drivers for that authority. A later driver can fill missing read evidence. Fallback after a failed send requires evidence that the earlier request did not send. Check ordered write groups separately when the preview proposes them.
- Use fresh data for a decision that protects a change. Where the binding supports a configuration cache, opt in only for a query that tolerates an older observation. An archive describes saved data. Request a connected read when you need current appliance state.
- Keep a model link, a typed observation and a claim separate. A missing object can mean absent, unread or outside the view. Report the authority, key and source before treating a result as absence.
- Choose native typed configuration or the supported engine workload form before you choose a write API. Classic iApps, iApps LX blocks, Declarative API folders and AS3 tenants have distinct identities and readback. Parsing a declaration checks its input. Use the form's supported preview and readback to establish effects.

Read the [layer and carrier contracts](https://github.com/bitwisecook/bigip-control-rs/blob/main/docs/design/layers.md) and [workflows across bindings](https://github.com/bitwisecook/bigip-control-rs/blob/main/docs/guides/binding-workflows.md#give-the-estate-evidence-for-the-selected-workload). Check the [checkout workload comparison](https://github.com/bitwisecook/bigip-control-rs/blob/main/docs/design/checkout-workload.md#choose-a-workload-form) before using an engine workload.
