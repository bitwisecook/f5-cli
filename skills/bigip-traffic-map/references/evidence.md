# Evidence and worked examples

## Select evidence for the question

| Question | Source | What it establishes |
| --- | --- | --- |
| What virtual and profiles were configured? | Saved SCF, archive or authorised read for that authority | Attachment paths, contexts and settings in the available configuration. Resolve profile inheritance and any missing objects. |
| Which events could run? | Pinned profile, event and category tables, plus attached iRule source | Profile prerequisites, event properties, possible ordering and the declared handlers. A static trace is a prediction. |
| What did the test harness do? | iRule simulation or fixture replay | The path taken for those fixture inputs. Record the simulator and inputs so another person can repeat it. |
| What happened to one connection? | Capture correlated with the virtual, both legs and existing handler trace | Packets on the captured leg and events present in the trace. An unseen event stays unknown if the handler or capture was missing. |
| How often did an event run? | Cumulative event counters over a known interval, with the deployed rule identity | Counts and timing for the sampled rule. Correlate with a trace before assigning an event to a specific request. |

Obtain the canonical source from the [map tables](https://github.com/bitwisecook/bigip-traffic-map/tree/7c3e8494cdb112b413f45801376494491c4caf23f20660163c87c8c765f378fd/maps). Record the same revision for profiles, events and event categories. The profile type can imply a prerequisite. The event properties and the selected flow chain give the event conditions. Check the registry for the target release. The inverse mapping from a profile to events comes from the event requirements. Keep this relationship in the shared tables when proposing corrections.

Follow the client-side destination and route domain to its virtual server.
Correlate the other leg with capture metadata or a connection tuple from the
appliance. Load balancing and address translation can change the tuple.
Mark the server leg unknown when you cannot correlate it.

## Examine saved data

Use `f5-query` from the f5-cli repository or a compatible installed release. From the repository root, run these offline examples against committed fixtures.

```sh
f5-query explain virtual /Common/www_vs crates/f5q-cli/tests/fixtures/bigip.conf --json
f5-query irule event-info CLIENTSSL_HANDSHAKE --bigip-version 21.1.0 --json
f5-query explain-flow crates/f5q-cli/tests/fixtures/explain-flow-matched.pcap \
  crates/f5q-cli/tests/fixtures/explain-flow-matched.conf --no-event-bodies --json
```

The first report identifies the virtual, profiles and iRules. Inspect the input to obtain each profile attachment context. The event lookup reports `client-side`. The capture example matches one session to a configured virtual server. Its report combines packets with the supplied configuration. If you use `--simulate`, label the simulated pool choice and handler output separately. If you request `--tshark` enrichment, check the `used_tshark` result before interpreting enrichment fields.

Use `f5-query registry-dump --section profiles` or `--section events` to inspect the installed registry. On an installation that differs from the source checkout, check the local command help and record the CLI version. [F5 CLI manual](https://github.com/bitwisecook/f5-cli/blob/main/docs/manual.md) · [Flow command fixture](https://github.com/bitwisecook/f5-cli/blob/main/crates/f5q-cli/tests/explain_flow.rs)

## Compare the HTTPS legs

When the client uses HTTPS and the backend uses HTTP, the client can complete TLS without a server-side TLS handshake. If the backend uses HTTPS, check the Server SSL attachment and the actual server-side negotiation independently. An event map shows the possible handler conditions. A capture or an instrumented handler trace establishes what happened in its scope.

In the published comparison for BIG-IP 21.1.0.4 build 0.0.3, both requests reached `HTTP_RESPONSE`. Only the TLS backend case recorded `SERVERSSL_HANDSHAKE` between `SERVER_CONNECTED` and `HTTP_RESPONSE`. The clear-backend rule omitted that handler. Attribute the result to those two fresh connections and use the backend evidence to identify their protocols. [Published HTTPS comparison](https://github.com/bitwisecook/bigip-traffic-map/blob/7c3e8494cdb112b413f45801376494491c4caf23f20660163c87c8c765f378fd/observations/trafficmap-lab-019.md)
