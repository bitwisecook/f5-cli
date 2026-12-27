# Checked execution and recovery

## Plan and admit a change

1. Select the authority and stable request ID. For execution that must survive a process restart, use a durable journal that cooperating writers share for the same authority.
2. Create the local transaction and give it the intended fields and ownership scope. Read the baseline it requires. Inspect the preview's blockers, footprint, effects and guarantees. A prepared operation can acquire locks or stage work before its switch, where the binding supports preparation.
3. Qualify against fresh evidence and the current capability of the device, account and driver. If the baseline changed, refresh it and inspect the new plan. Check any weaker ordered guarantee or irreversible effect before accepting it.
4. Admit the checked change through the transaction when authorised. Record its request ID and run ID. Keep the participant and stage IDs for an estate operation. Check the outcome and its recorded readback before advancing.

Shared journals coordinate cooperating SDK writers. Include direct or independently journalled writers in the operational ownership check. For a DNS publication, establish the required LTM revision and serving readiness first. [Execution contracts](https://github.com/bitwisecook/bigip-control-rs/blob/main/docs/design/execution-contracts.md) · [Estate placement and gates](https://github.com/bitwisecook/bigip-control-rs/blob/main/docs/design/checkout-workload.md#preview-and-prepare)

## Choose the next action after a refusal or wait

| Evidence | Action |
| --- | --- |
| A stale blocker or retry advice to refresh | Load current evidence. Build and review the new preview before admission. |
| A failure marked `not-sent` | Read the phase and retry advice. Use the supported retry or refresh path for that operation. |
| A reply marked `answered` | Check the structured outcome and readback before you report a commit. |
| A caller timeout, lost admission reply or `maybe-delivered` attempt | Consult the original request or run in the same journal. Use status for recorded evidence. Use the documented outcome or recovery call if verification or completion is required. |
| Partial application or uncertain effect after a possible switch | Read each participant's recorded outcome. Keep unresolved effects open. Apply only a checked, supported inverse of an owned change when current evidence permits it. |

Cancellation can stop a caller's wait after admission while the run continues. A safe stop is a separate operation. Reopen the original authority and journal to recover in another process. Keep status, outcome and stop distinct. Status reads the record. Outcome or recovery can contact the appliance. A stop cannot undo a possibly submitted switch.

Report a stable error code, delivery, retry advice, scope and record identity. Keep secret values, authentication headers and protected input out of logs. [Delivery and errors](https://github.com/bitwisecook/bigip-control-rs/blob/main/docs/design/errors.md#use-delivery-evidence-to-choose-the-next-action) · [Caller waits and recovery](https://github.com/bitwisecook/bigip-control-rs/blob/main/docs/design/async-calls.md#run-admission-and-caller-waits)

## Run an offline fixture

From the SDK source tree with its Python binding installed, run the shared examples.

```sh
python3 bindings/python/examples/adaptor/qualify_pool.py
python3 bindings/python/examples/adaptor/async_commit.py
```

The first runs both call forms and qualifies a pool edit with zero commits. The second cancels an asyncio wait after admission and reads the committed outcome of the same simulated run. Both use in-memory fixtures. For another language, choose the [matching recovery example](https://github.com/bitwisecook/bigip-control-rs/blob/main/docs/guides/binding-workflows.md#recover-after-a-lost-reply).
