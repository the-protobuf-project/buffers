// Which slot a field gets when the pin, the ledger and the proto number disagree.

import { flow } from "./layout.ts";

export default flow("A field takes its pinned ordinal if it has one, else the slot recorded in buffers.lock, else a slot derived from its proto field number.", {
  nodes: {
    pinned: [0, 0, "pinned ordinal?"],
    pin: [1, 0, "yes: use the pin,", ["and report it if it contradicts", "the ledger"]],
    recorded: [0, 1, "no: recorded in", "buffers.lock?"],
    ledger: [1, 1, "yes: use the ledger,", ["because a consumer is already", "reading that slot"]],
    derive: [0, 2, "no: derive from the", "proto field number"],
  },
  edges: [
    ["pinned", "pin"],
    ["pinned", "recorded"],
    ["recorded", "ledger"],
    ["recorded", "derive"],
  ],
  rowGap: 24,
});
