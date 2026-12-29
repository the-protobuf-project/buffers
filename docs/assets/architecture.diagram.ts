// How a buffers run moves through the crates.

import { flow } from "./layout.ts";

export default flow("The protoc plugin and the CLI both read the request through kiln; buffers-core turns that graph into the seven targets, and only flatbuffers, capnp, thrift, nanopb and erpc go on to buffers-langs.", {
  nodes: {
    pl: [0, 0, "protoc plugin", ["emits schema,", "runs no compiler"]],
    cl: [1, 0, "buffers CLI", ["starts kiln, renders,", "drives toolchains"]],
    k: [1, 1, "kiln IR", ["the API graph", "of the request"]],
    o: [0, 2, "options", ["buffers.v1 to", "plain values"]],
    g: [1, 2, "graph", ["the IR to the message", "graph, plus stable slots"]],
    ld: [1, 3, "ledger", "buffers.lock"],
    ta: [2, 2, "targets", ["flatbuffers, capnp,", "thrift, nanopb, erpc"]],
    tb: [2, 3, "targets", "ros, wire"],
    lg: [3, 2, "buffers-langs", ["drives flatc, capnp,", "thrift, nanopb, erpcgen,", "reports what is missing"]],
  },
  edges: [
    ["pl", "k"],
    ["cl", "k"],
    ["k", "g"],
    ["o", "g", "", { dash: true }],
    ["ld", "g"],
    ["g", "ld"],
    ["g", "ta", "", { bend: "source" }],
    ["g", "tb", "", { bend: "source" }],
    ["ta", "lg"],
  ],
  zones: [
    ["entry points", "pl", "cl"],
    ["buffers-core", "o", "g", "ld", "ta", "tb"],
  ],
  rowGap: 52,
});
