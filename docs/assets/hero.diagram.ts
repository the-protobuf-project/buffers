// buffers' hero: one .proto in, seven targets out. Render it with:
//   node docs/assets/kit/render.ts docs/assets

import { box, INK, line, SOURCE, svg, zone } from "./kit/diagram.ts";

const targets: Array<[name: string, note: string, y: number]> = [
  [".fbs", "FlatBuffers", 30],
  [".capnp", "Cap'n Proto, with RPC", 110],
  [".thrift", "Apache Thrift, with services", 190],
  [".msg / .srv", "ROS 2", 270],
  ["wire.gradle.kts", "Square Wire", 350],
  [".options", "nanopb, for microcontrollers", 430],
  [".erpc", "eRPC, calls between chips", 510],
];

export default svg(
  1040,
  596,
  "One .proto goes into buffers, which pins every field to a slot that does not move, and seven targets come out.",
  box(20, 270, 200, SOURCE, ".proto", "the schema you author") +
    zone(260, 210, 300, 240, "buffers") +
    line(220, 298, 278, 298) +
    box(280, 270, 260, INK, "graph", "kiln IR plus stable slots") +
    box(280, 380, 260, INK, "buffers.lock", "every field's slot") +
    line(410, 380, 410, 326, "slots", { dash: true, labelX: 440, labelY: 358 }) +
    targets
      .map(([name, note, y]) => line(540, 298, 778, y + 28) + box(780, y, 240, INK, name, note))
      .join(""),
);
