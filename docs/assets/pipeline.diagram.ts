// One .proto through the buffers graph and its ledger, into six targets, four of which a compiler turns into code.

import { flow } from "./layout.ts";
import { SOURCE } from "./kit/diagram.ts";

export default flow("One .proto goes through the buffers graph, with buffers.lock holding every field's slot, into seven outputs; flatc, capnp and thrift then turn the first three into code, nanopb turns the .options into C, and erpcgen turns the .erpc into clients and servers.", {
  nodes: {
    proto: [0, 2, ".proto + AIP", undefined, SOURCE],
    graph: [1, 2, "graph", "kiln IR plus stable slots"],
    lock: [1, 3.5, "buffers.lock"],
    fbs: [2, 0, ".fbs"],
    capnp: [2, 1, ".capnp + RPC"],
    thrift: [2, 2, ".thrift + services"],
    nanopb: [2, 3, ".options"],
    erpc: [2, 4, ".erpc"],
    ros: [2, 5, ".msg / .srv"],
    wire: [2, 6, "wire.gradle.kts"],
    flatc: [3, 0, "flatc: 15 backends"],
    capnpc: [3, 1, "capnp: 8 backends"],
    thriftc: [3, 2, "thrift: 30 backends"],
    nanopbc: [3, 3, "nanopb: C"],
    erpcc: [3, 4, "erpcgen: 3 languages"],
  },
  edges: [
    ["proto", "graph"],
    ["graph", "lock"],
    ["lock", "graph"],
    ["graph", "fbs"],
    ["graph", "capnp"],
    ["graph", "thrift"],
    ["graph", "nanopb"],
    ["graph", "erpc"],
    ["graph", "ros"],
    ["graph", "wire"],
    ["fbs", "flatc"],
    ["capnp", "capnpc"],
    ["thrift", "thriftc"],
    ["nanopb", "nanopbc"],
    ["erpc", "erpcc"],
  ],
  zones: [["buffers", "graph", "lock"]],
  rowGap: 20,
});
