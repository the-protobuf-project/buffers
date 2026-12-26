// buffers' hero: one .proto in, five targets out. Render it with:
//   node docs/assets/kit/render.ts docs/assets

import { box, INK, line, SOURCE, svg, zone } from "./kit/diagram.ts";

const targets: Array<[name: string, note: string, y: number]> = [
  [".fbs", "FlatBuffers", 30],
  [".capnp", "Cap'n Proto, with RPC", 110],
  [".thrift", "Apache Thrift, with services", 190],
  [".msg / .srv", "ROS 2", 270],
  ["wire.gradle.kts", "Square Wire", 350],
];

export default svg(
  1040,
  436,
  "One .proto goes into buffers, which pins every field to a slot that does not move, and five targets come out.",
  box(20, 190, 200, SOURCE, ".proto", "the schema you author") +
    line(220, 218, 278, 218) +
    zone(260, 130, 300, 240, "buffers") +
    box(280, 190, 260, INK, "graph", "kiln IR plus stable slots") +
    box(280, 300, 260, INK, "buffers.lock", "every field's slot") +
    line(410, 300, 410, 246, "slots", { dash: true, labelX: 440, labelY: 278 }) +
    targets
      .map(([name, note, y]) => line(540, 218, 778, y + 28) + box(780, y, 240, INK, name, note))
      .join(""),
);
