// buffers' hero: one .proto in, six targets out. Render it with:
//   node docs/assets/kit/render.ts docs/assets

import { box, INK, line, SOURCE, svg, zone } from "./kit/diagram.ts";

const targets: Array<[name: string, note: string, y: number]> = [
  [".fbs", "FlatBuffers", 30],
  [".capnp", "Cap'n Proto, with RPC", 110],
  [".thrift", "Apache Thrift, with services", 190],
  [".msg / .srv", "ROS 2", 270],
  ["wire.gradle.kts", "Square Wire", 350],
  [".options", "nanopb, for microcontrollers", 430],
];

export default svg(
  1040,
  516,
  "One .proto goes into buffers, which pins every field to a slot that does not move, and six targets come out.",
  box(20, 230, 200, SOURCE, ".proto", "the schema you author") +
    zone(260, 170, 300, 240, "buffers") +
    line(220, 258, 278, 258) +
    box(280, 230, 260, INK, "graph", "kiln IR plus stable slots") +
    box(280, 340, 260, INK, "buffers.lock", "every field's slot") +
    line(410, 340, 410, 286, "slots", { dash: true, labelX: 440, labelY: 318 }) +
    targets
      .map(([name, note, y]) => line(540, 258, 778, y + 28) + box(780, y, 240, INK, name, note))
      .join(""),
);
