# Out of scope for the Rust port

The port of buffers to Rust on kiln 0.4.4 reproduces v0.2.4 and adds nothing. Three
pieces of work are NOT part of it. This file writes down what each would need.

Every statement about current code names its file; a path under `plugin/factory` is in
the Go tool, at the tag v0.2.4, and line numbers are from the day this was written. "Not checked" means nobody ran
or read it. The proposals are in the private repository the-protobuf-project/proposals
(commit dff3e76): `embedded/0027-bounded-schemas.md` and
`embedded/0029-embedded-codegen.md`, both Draft. A draft is a plan, not a promise. A last section is not a piece of work but a limit of the thrift output, written down so that nobody expects more of it.
No other proposal text was found in kiln's docs or in protokit. DDS has no proposal
of its own: it is work package WP5 of 0029.

## What all three have in common

- The baseline under testdata/_baseline/ is v0.2.4's output. Any difference from it
  needs the user's yes. New target output adds new files and needs it too.
- buffers.lock holds one slot per field, enum value and method, keyed by number
  (README.md, section "The ordinal ledger"). Bounds are not slots.
- Free option numbers: `FieldOptions` uses 1 to 9 and has no `reserved` statement
  (protobuf/buffers/v1/schema.proto:115-178), so 10 and up are free. The extensions
  use 53000 to 53007 (protobuf/buffers/v1/annotations.proto:52-95). This file picks
  no number. Never reuse one; add `reserved` for anything removed.

## 1. Size bounds from aip.bounds (proposal 0027)

What it is: sizes are written twice today, as `max_len` and `fixed_len` in
`(buffers.v1.field)` and as `buf.validate` for everyone else. buffers would read the
fact `aip.bounds` that kiln derives, and the two options become deprecated aliases
(0027, item 1). kiln documents the fact as `{length?, bytes?, items?, value?, each?}`
(kiln docs/facts.md:84-96): characters, bytes, list items, a number range, and the
bounds of each element.

What the code does today:
- The options are `int32 max_len = 5` and `int32 fixed_len = 6`
  (protobuf/buffers/v1/schema.proto:153, :161). They are read in
  plugin/factory/vocab/vocab.go:69-70. protokit turns a negative value into 0
  (protokit buffers/helpers.go, `nonNegative`), so 0 means "no bound".
- Only the ROS target prints them (plugin/factory/target/ros/types.go:69-80). A
  non-repeated string with `max_len` is `string<=N`. A repeated field is `T[N]` for
  `fixed_len`, else `T[<=N]` for `max_len`, else `T[]`; `fixed_len` wins. A repeated
  field with neither gets a comment (ros/msg.go:116-118).
- A non-repeated `bytes` field stays `uint8[]`: the check is for strings only
  (ros/types.go:69). Read, not run.
- The layout pass refuses `LAYOUT_STRUCT` for a repeated field without `fixed_len`
  (protokit buffers/layout.go:118).
- FlatBuffers, Cap'n Proto, Thrift and Wire print no bounds; Thrift says so
  (plugin/factory/target/thrift/thrift.go:29).
- Users: examples/proto/sensors/v1/sensors.proto:40 and :83, output
  examples/generated/ros/sensors_msgs/msg/Sensor.msg:23 (`string<=24`), README.md, section "What each target has to decide".

Why it is not in this job: it is a new feature. A value comes from a new place and
output can change. The port reproduces v0.2.4.

What it would need:
1. Proto: nothing to read the fact. To deprecate the options, mark 5 and 6
   `[deprecated = true]` in schema.proto; do not renumber or remove them.
2. Graph (buffers-core): a bounds member on the field, filled from the fact, and a
   rule for when option and fact disagree. That rule is the user's decision.
3. Plugin: the fact must arrive. kiln's request carries facts (kiln docs/plugins.md:33)
   and kiln-abi has `Gen::facts_file` (kiln abi/rust/src/plugin/decode.rs:56). Not
   checked: that 0.4.4 puts `aip.bounds` in the request for a `buf.validate` field.
4. Targets: ROS and the layout rule, with a written mapping from the fact's members
   to `string<=N` and `T[<=N]`. Not checked: whether ROS counts characters or bytes.
5. Ledger: no slot moves. Test that buffers.lock is byte-identical for every case.
6. Tests: all baseline cases unchanged; new cases with only `buf.validate`, only
   `max_len`, both, and a conflict. 0027's acceptance: ROS output is unchanged when
   `max_len` is replaced by the `buf.validate` equivalent.
7. Baseline: new cases are new files; a case that differs from v0.2.4 needs the
   user's yes before anything in testdata/_baseline/ changes.

Unknown:
- What a disagreement between option and fact should do: warn, error, pick one.
- A gap of v0.2.4 that the port keeps: the comment on `fixed_len` promises a
  FlatBuffers fixed array in a struct (schema.proto:155-161), but the FlatBuffers
  target prints a repeated field as `[T]` (plugin/factory/target/flatbuffers/types.go:69-70)
  and nothing there reads `FixedLen`. Fixing it is a separate decision.
- 0027 also wants a size calculator, an `embedded` lint profile and `sizes.json`.
  Those belong to protokit and kiln and are not described here.

## 2. A C target through nanopb options (proposal 0029)

What it is: 0029, item 1. A C target without an encoder of its own: it writes the
nanopb option data (`max_size`, `max_count`, `fixed_length`) from the bounds of part 1
and drives nanopb to get the C code. Acceptance: no hand-written `.options` file.
0029 depends on 0027 and 0028, so part 1 comes first.

What exists today:
- No C target and no nanopb code: "nanopb" is not in README.md, plugin/, protobuf/
  or scripts/.
- The five targets are directories under plugin/factory/target (flatbuffers, capnp,
  thrift, ros, wire), each with a `Target` and a `Languages` list.
- The ROS target lists `c` among the languages rosidl can produce
  (plugin/factory/target/ros/ros.go:63). That is ROS C code, not nanopb.

Why it is not in this job: new target, and it depends on part 1.

What it would need:
1. Proto: `targets` is a list of strings (schema.proto:176), so naming `c` needs no
   change. Options for a nanopb package or output name, if wanted, take new numbers.
2. Graph: bounds from part 1. A field with no bound has no `max_size`; what the
   target does then (error, warning, nanopb callback) is a decision.
3. Target: a new directory in buffers-core with tests, and a driver for nanopb in
   buffers-langs with an install hint.
4. Ledger: nanopb uses proto field numbers, so probably no slots. 0029 item 2 says
   the ledger and `LAYOUT_STRUCT` "apply as is" for packed layouts. Not checked what
   that means in code.
5. Tests: a golden for the option text; a build of a telemetry example with a C
   compiler; a round trip against a Go or Rust encoder (0029, item 7).
6. Baseline: new files only, with the user's yes.

Unknown: the nanopb version and how the toolchain finds it; whether this is a
target of buffers or a separate plugin. The rest of 0029 (heapless Rust, publish
and subscribe over a wire layer, conformance vectors) is not this target.

## 3. A DDS IDL target

What it is: 0029, item 6: "buffers gains DDS IDL output and quality-of-service
fields in `topics.yaml` for micro-ROS, building on the ROS 2 target". The work
package is WP5, with no further text. That is all the proposal says.

What exists today:
- The ROS target writes `topics.yaml`, the topic-to-message binding
  (plugin/factory/target/ros/srv.go:129-147; README.md, section "What it does not do"). It has no quality
  of service.
- rosidl turns `.msg` and `.srv` into DDS types; buffers writes no DDS IDL.
- Thrift is the nearest example of "another IDL out"; what it cannot hold is listed
  in plugin/factory/target/thrift/thrift.go:22-30.

Why it is not in this job: new target, and the last step of a chain (0027, 0028,
0029).

What it would need:
1. Proto: possibly quality-of-service options. Whether they sit on the method (as
   `transport` and `topic` do), in a config file, or only in `topics.yaml` is not
   decided. New numbers left open.
2. Graph: nothing known. The ROS target's choice of topics may be reused.
3. Target: a new directory, a mapping table (oneof, map, optional, enum, bounds,
   well-known types) and a list of what is lost, as the other targets keep.
4. Ledger: not checked whether DDS needs explicit member ids here. If it does, new
   slots would enter buffers.lock, which touches every user: the user decides first.
5. Tests: goldens, and a run of the chosen vendor's IDL compiler.
6. Baseline: new files only, with the user's yes.

Unknown: the DDS IDL version and vendor tools; how micro-ROS fits; whether it
replaces or sits beside the ROS `.msg` output; any design beyond the lines quoted
above, because the proposal has none.

## A limit of the thrift output: cycles

Since H16 (see [differences.md](differences.md)) a thrift declaration moves up when an earlier declaration holds it, so the generated C++ no longer needs a type that comes later. A cycle has no such order, and the port keeps proto order there. Nothing is emitted for it. Measured with thrift 0.25.0 and clang++:

- A type that holds itself through list, set or map compiles.
- A type that holds itself as optional or required by value, or a union that holds itself, fails with "incomplete type".
- The annotations cpp.ref and cpp.ref_type do not help.
- A forward declaration such as "struct B;" is a Thrift syntax error.
- "optional B& b" compiles (it becomes a shared_ptr), but only on the field of the struct declared first in the cycle.
- "list<A&>" is a syntax error.

Of the recorded cases, oneofs, proto3 and recursion still do not compile as C++ for this reason. A fix would change the output, so it is decided separately and is not part of this port.
