// One .proto through the buffers graph and its ledger, into five targets, three of which a compiler turns into code.

import { flow } from "./layout.ts";
import { SOURCE } from "./kit/diagram.ts";

export default flow("One .proto goes through the buffers graph, with buffers.lock holding every field's slot, into five outputs; flatc, capnp and thrift then turn the first three into code.", {
  nodes: {
    proto: [0, 2, ".proto + AIP", undefined, SOURCE],
    graph: [1, 2, "graph", "kiln IR plus stable slots"],
    lock: [1, 3.5, "buffers.lock"],
    fbs: [2, 0, ".fbs"],
    capnp: [2, 1, ".capnp + RPC"],
    thrift: [2, 2, ".thrift + services"],
    ros: [2, 3, ".msg / .srv"],
    wire: [2, 4, "wire.gradle.kts"],
    flatc: [3, 0, "flatc: 15 backends"],
    capnpc: [3, 1, "capnp: 8 backends"],
    thriftc: [3, 2, "thrift: 30 backends"],
  },
  edges: [
    ["proto", "graph"],
    ["graph", "lock"],
    ["lock", "graph"],
    ["graph", "fbs"],
    ["graph", "capnp"],
    ["graph", "thrift"],
    ["graph", "ros"],
    ["graph", "wire"],
    ["fbs", "flatc"],
    ["capnp", "capnpc"],
    ["thrift", "thriftc"],
  ],
  zones: [["buffers", "graph", "lock"]],
  rowGap: 20,
});
