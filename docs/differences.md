# Differences from buffers v0.2.4

This file lists every difference between buffers v0.2.4 (the Go tool) and the Rust port on kiln 0.4.4, however small.

None of them is accepted. The status of every entry is "waiting for the user". Each stays open until the user accepts it, asks for a change, or confirms that it is gone.

The comparison scripts do not hide any of these differences. The only exemption is the generated file header, which is not compared byte for byte (see H1).

The "found" column says how an entry is known:

- ran: measured by running the old tool or the new one.
- read: read in the code or the release data.
- expected: a prediction, not yet measured. The port code does not exist yet for these. Each one is to be confirmed or removed when the code exists.

Entries marked "kept" are not differences. They are listed so that the user can see that they were checked.

## Installing and running the plugin

| id | where | before (v0.2.4) | after (the port) | reason | found | status |
|---|---|---|---|---|---|---|
| I1 | plugin under protoc and buf | Plugin is one Go binary. Nothing else is needed. | kiln 0.4.4 or newer must be installed. The plugin starts kiln itself and finds it through KILN or PATH. Without it the plugin stops with an error. | The port reads the compiled API through kiln. | read, ran with the kiln scaffold | waiting for the user |
| I2 | plugin under kiln | Plugin output only. | Users also see kiln's own AIP lint warnings on their protos. | kiln lints every run. | ran | waiting for the user |
| I3 | Go users | go install of the plugin path works. | go install of the plugin path at latest stops with Go's own message (module found, but does not contain the package), exit 1. The v0.2.4 version keeps working. Users install through the Homebrew cask or the release archive. | Both Go main packages are removed (plan D1). The exact message is not yet captured for this module. | ran for the message shape on another module; not run for this module | waiting for the user |
| I4 | Go stubs | Module path and package path of the stubs are as they are today. | Meant to stay the same (no difference intended). go.mod shrinks to the protobuf runtime. A nested module would give an "ambiguous import" error, so it is not used. | Plan D2. | expected, not yet measured | waiting for the user |
| I5 | version | v0.2.4 is the last Go release. | The port is planned as v0.3.0, with a release candidate first. | Output and lock do not change. The install requirement does. | read | waiting for the user |
| I6 | Windows arm64 | Archive is shipped. | The archive is still built, but kiln 0.4.4 has no windows-arm64 build (kiln issue 113). Whether kiln for amd64 runs under emulation is not tested. The README says so. | kiln release assets. | ran (release assets); emulation not run | waiting for the user |
| I7 | kiln distribution | Not applicable. | Bazel takes kiln-abi from the Bazel Central Registry (module tpp_kiln.abi 0.4.4, which the registry has since 2026-12-25); Cargo takes kiln-abi =0.4.4 from crates.io. One version in both. Unverified: no Bazel run yet. | Plan D10. | read | waiting for the user |
| I8 | plugin reads buffers.lock | Go read it once per run. | The plugin reads it twice in one run (once in the shell, once when the graph is built). The content used is the same. | Two readers in the port. | read | waiting for the user |

## Generated output

| id | where | before (v0.2.4) | after (the port) | reason | found | status |
|---|---|---|---|---|---|---|
| H1 | file header | Compiler line reads v7.37.0 under protoc, (unknown) under buf and kiln. Version line reads "dev" for dev builds. | The header is built with kiln_abi::header and rebuilds the header of all 1071 recorded files byte for byte when the compiler line is left as Go had it. The port adds an optional compiler value so that the line can name kiln. Which of the two the plugin prints is not decided. The compiler line and the version line may read differently. The header is the only part exempt from the byte comparison. | The header comes from kiln_abi::header. | ran | waiting for the user |
| H2 | editions in the plugin | Refuses editions. | Still refuses (no_editions). Kept. | Plan D7. | read | waiting for the user |
| H3 | oneof options and comment | Read from the descriptor. | Read from the request's descriptor, in one marked module. No output difference intended. kiln 0.4.4's IR also has no comment on a file (the comment above the syntax statement), so the same single module reads that too from the request. | kiln's IR has no oneof options, comment or span, and no file comment. Two kiln issues are drafted, not filed. A third kiln point (duplicate file names, see above) is drafted too. | ran (IR probe); the recorded Go model of all 26 cases is reproduced line for line | waiting for the user |
| H4 | quoting in messages | Go %q. | Quoting of private-use and unassigned characters is approximated. | Rust has no %q. | read (review of the ledger port) | waiting for the user |
| H5 | naming helpers | Own helpers (acronym list, snake case, Go file name, unique names). | kiln_abi::naming (go_name, snake, go_file, unique) gives protokit's results on protokit's own test tables; Pascal, Camel and ScreamingSnake are ported by hand. Known difference only for names with non-ASCII letters, which a .proto identifier cannot hold: Go cuts a byte there and makes invalid UTF-8, the port leaves the letter unchanged. | Plan R6. | ran (test tables) | waiting for the user |
| H6 | map entry and group names | As protoc names them. | Reproduced: for flatbuffers, capnp and thrift every recorded run under protoc, buf and kiln is equal, so the order holds under all three hosts. | Plan R5. | ran | waiting for the user |
| H7 | sort of enum aliases in the lock | Go sort.Slice, not stable. | The port carries a line-by-line port of Go's sort (pdqsort), which gives the same order. | Plan R4. | ran: 1600 random cases compared with the Go code, no mismatch | waiting for the user |
| H8 | Go-file rules of protogen | protogen swallows paths=, module= and M... parameters. It rejects a file with no go_package at a one-segment path. strict="a:error,b:warn" breaks on the comma. | Reproduced as they are. Kept. The last two are candidate fixes, not made. | Rule: reproduce v0.2.4. | read | waiting for the user |
| H9 | option bytes that do not decode | The Go plugin stops the whole request with "proto: cannot parse invalid wire-format data" or "string field contains invalid UTF-8". | The same two texts. Kept. | Rule: reproduce v0.2.4. | read | waiting for the user |
| H10 | known option field with the wrong wire type | Go skips it silently. | The port reports an error. protoc, buf and kiln never produce such bytes. | The port decodes options itself. | read | waiting for the user |
| H11 | capnp ids | Ids recorded in the baseline. | The port computes 31 file ids and 123 type ids, equal to the recorded ones. Kept. | Rule: reproduce v0.2.4. | ran | waiting for the user |
| H12 | editions file | Under protoc, buf and kiln the old plugin runs on an editions file, writes buffers.lock, and the host refuses afterwards because the plugin does not declare editions support. | The port does the same. Kept. | Rule: reproduce v0.2.4. | ran for before | waiting for the user |
| H13 | comments of imported types | Comments of imported messages and fields are printed. | Kept: the port prints them as Go did (a first version dropped them; corrected). Under kiln as host the built-in google/protobuf files carry no comments, under protoc they do; both as recorded. | Rule: reproduce v0.2.4. | ran | waiting for the user |
| H14 | option strings with a non-ASCII first letter (for example outer_classname) | Go cuts one byte and writes invalid UTF-8. | The port leaves the letter unchanged. | Rust handles text by characters. | read | waiting for the user |
| H15 | recorded runs reproduced so far | Recorded baseline. | Kept. Host protoc: flatbuffers 40 of 40, thrift 30 of 30, wire 30 of 30, capnp 90 of 91 (the one is the lock wording, L2), ros 32 of 34 before the last corrections (one is duplicate file names, E13). Under buf and kiln: every recorded run of flatbuffers, capnp and thrift equal but the three malformed-lock runs. | Listed so that the user can see what was checked. | ran | waiting for the user |

## Ledger (buffers.lock): reading, writing, verify

| id | where | before (v0.2.4) | after (the port) | reason | found | status |
|---|---|---|---|---|---|---|
| L1 | read: unknown keys | Reports the unknown key by Go type name ("field foo not found in type buffers.Lock"). | The YAML reader (serde-saphyr 3.2.0) reports only the first problem and in its own words: Go says 'yaml: line N: ...' or 'cannot unmarshal !!map into []buffers.X'; the port says 'yaml: ' followed by the reader's text. Both refuse the file. | The YAML library differs (yaml.v3 against serde-saphyr). | ran | waiting for the user |
| L2 | read: duplicate key, bad type, tab | yaml.v3 texts. | The YAML reader (serde-saphyr 3.2.0) reports only the first problem and in its own words: Go says 'yaml: line N: ...' or 'cannot unmarshal !!map into []buffers.X'; the port says 'yaml: ' followed by the reader's text. Both refuse the file. | As L1. | ran | waiting for the user |
| L3 | read: number forms | Version 1.0 and 0x1 are accepted (baseline cases lock-version-float and lock-version-hex exit 0). | Reproduced: 1.0, 0x1, 1e3 and octal 0777 are accepted as Go accepts them. | As L1. | ran | waiting for the user |
| L4 | read: other YAML forms | BOM, CRLF, anchors, flow style, a file with only comments, and name: 123 are handled by yaml.v3. | Unconfirmed for each. | As L1. | expected, not yet measured | waiting for the user |
| L5 | read: path errors | Go error text when a path component is a file (ENOTDIR). | Text may differ. | OS error wording from Rust. | expected, not yet measured | waiting for the user |
| L6 | read: empty or missing file | Missing file is an empty ledger. Empty file is an error ("parse P: EOF"). | Meant to stay the same, no difference intended. | Wrappers are ours. | read | waiting for the user |
| L7 | verify: missing key | Go Equal treats a missing key as ordinal 0. | The first Rust port was stricter. Corrected: behaves as Go (tests cover it). No difference. | Rule: reproduce quirks. | ran | waiting for the user |
| L8 | pin 0 | Pin 0 means no pin. | Corrected: behaves as Go (tests cover it). No difference. | As L7. | ran | waiting for the user |
| L9 | map entries and non-generated files | Skipped by the caller. | The ledger's entry point documents this duty; the graph builder must do it (not yet written). | As L7. | read | waiting for the user |
| L10 | write | Written by the plugin itself, not atomically, on every run, also on a run that then fails. | Same (kept). | Plan D11. An atomic write is a separate proposal. | read; ran for before | waiting for the user |
| L11 | lock writer | yaml.v3 encoder. | A hand-written emitter. Bytes are meant to be identical. Quoting is limited to 26 strings. | Plan D3. The Rust emitter is not yet measured on the whole baseline. | ran for before (Go probe); after expected. 367 recorded locks re-emitted by hand-transcription only. 1600 random cases: ledger bytes identical to Go | waiting for the user |
| L12 | ledger under cache | Not applicable. | Under kiln, buf and protoc the plugin always reads the current lock. A test is planned to pin this. | Plan section 3.3. | read; test not yet written | waiting for the user |
| L13 | read: integers 08, 1__0 and 1_ | yaml.v3 accepts them (as 8, 10 and 1). | The port refuses them. This is the only known input that Go accepts and the port refuses; the tool never writes such numbers, only a hand-edited lock can hold them. A test records it. | The YAML reader hands them over as text and a quoted "08" must stay refused. | ran | waiting for the user |
| L14 | read: version True | Go's error text shows `True`. | The port shows `true`. Both refuse. | The reader normalises booleans. | ran | waiting for the user |
| L15 | read: number 1e400 | Go's error says !!str. | The port's says !!float with .inf. Both refuse. | The reader resolves it as a float. | ran | waiting for the user |

## Errors and warnings

| id | where | before (v0.2.4) | after (the port) | reason | found | status |
|---|---|---|---|---|---|---|
| E1 | schema problem list | Wrapper "N schema problem(s):" and the checkROSPackages lint exist. | Ported: same wrapper, same lint, same prefix. | Belongs to later packages. | ran (137 recorded protoc runs agree on errors, warnings and the ledger) | waiting for the user |
| E2 | warning prefix | "protoc-gen-buffers: warning: " prefix. | Ported: same wrapper, same lint, same prefix. | As E1. | ran (137 recorded protoc runs agree on errors, warnings and the ledger) | waiting for the user |
| E3 | proto compile errors | Wording from protocompile. | Wording comes from kiln. | The compiler is kiln. | ran | waiting for the user |
| E4 | CLI compile errors | "Error: compile: FILE:1:11: edition value ..." and similar. | Rebuilt from kiln's JSON error format. Most cases should match. Some inner sentences will not. | Plan D8. | expected, not yet measured | waiting for the user |
| E5 | errors written by Go libraries | Texts from yaml.v3, protocompile, protogen and cobra. | Not part of the contract. Each difference is listed here. | Plan D8. | ran by scout | waiting for the user |
| E6 | generation error path | A generation error is response.error with exit 0. An early failure is stderr with exit 1. | Kept: a generation error is response.error with exit 0, an early failure is stderr with exit 1. | Plan R8. | ran (tests) | waiting for the user |
| E7 | kiln failures | Not applicable. | 23 baseline runs under kiln fail with kiln::generator-failed because the old plugin refuses. | Old plugin behaviour, listed so that the same runs are compared. | ran | waiting for the user |
| E8 | kiln stricter than protoc | Not applicable. | Inputs that protoc accepts could fail under kiln. | Plan R10. | expected, not yet measured | waiting for the user |
| E9 | request on stdin that does not decode | protoc-gen-buffers: parse CodeGeneratorRequest: ... | protoc-gen-buffers: stdin holds no CodeGeneratorRequest: ... | The text comes from kiln-abi. | ran | waiting for the user |
| E10 | Go package names that disagree inside one directory | Go names one pair; which one depends on map order and changes between runs. | The port names the first pair in sorted order. | Go map order is random. | read | waiting for the user |
| E11 | letters and digits in a synthesized Go package name | Judged by Go's Unicode tables. | Judged by Rust's Unicode tables. ASCII names are equal. | Different standard libraries. | read | waiting for the user |
| E12 | malformed lock (case lockerr) | yaml.v3 words. | The new YAML reader's words: see L1, L2. The three runs lockerr/lock-malformed under protoc, buf and kiln stay different. | The YAML library differs. | ran | waiting for the user |
| E13 | **Duplicate file names (most important entry of this table)**: a schema where two outputs get the same file name (recorded case ros-collide, target ros) | Go plugin handed both files back and the host decided. protoc refused, exit 1 ("probe_col_v1/srv/Do.srv: Tried to write the same file twice."). buf went on, exit 0, kept the first file and warned ("duplicate generated file name ... Generation will continue without error here and drop the second occurrence"). | kiln-abi refuses the second write inside the plugin, so every host gets a plugin error ("the plugin wrote probe_col_v1/srv/Do.srv twice") and exit 1. Under buf a run that passed with a warning now fails. | kiln-abi 0.4.4 cannot hand back two files of one name. Not worked around. A kiln issue is drafted, not filed. | ran (recorded baseline for before; port for after, protoc host); read (buf after) | waiting for the user |

## Command line (buffers)

| id | where | before (v0.2.4) | after (the port) | reason | found | status |
|---|---|---|---|---|---|---|
| C1 | help and completion | cobra layout. | clap layout: 12 help runs and 2 completion runs of the recorded case differ in layout only; every command, flag and description sentence is kept. Help shows <string> and --force[=<bool>] where cobra showed string and --force. | Different library. | ran | waiting for the user |
| C2 | bad flag | cobra exits 1. | clap exits 2. The port maps it to 1, so no difference is intended. | Plan R11. | ran (tests) | waiting for the user |
| C3 | editions | Accepts 2023, refuses 2024 with "edition value \"2024\" not recognized; should be one of [\"2023\"]". | Same (kept). | Plan D7. | ran for before | waiting for the user |
| C4 | google/api imports | Need proto.imports. | Resolve from kiln's built-in copy, even without proto.imports. A widening. | kiln ships google/api. | read | waiting for the user |
| C5 | kiln required | Not needed. | The CLI starts kiln once per run. It needs kiln 0.4.4 or newer and checks the version. | Plan section 3.7. | read | waiting for the user |
| C6 | BSR modules | Not resolved. | Not resolved (kept). buf build to a descriptor set stays the way. | Neither tool resolves them. | read | waiting for the user |
| C7 | version output | Dev builds print "dev". | Both binaries print dev unless BUFFERS_VERSION is set when they are built; the release workflow does not set it yet. | Not yet written. | read | waiting for the user |
| C8 | buffers.yaml: YAML syntax and shape errors (unknown key, duplicate key, wrong type, tab, bad YAML, version written as a list or a mapping) | "parse buffers.yaml: yaml: ..." in yaml.v3's words. Exit 1. | "parse buffers.yaml: " followed by the new reader's words. Exit 1. Both refuse. | The YAML library differs. | ran (v0.2.4 binary, buffers verify) | waiting for the user |
| C9 | buffers.yaml: version: !!int 1 | The file is read and refused with: version "1" is not supported. Exit 1. | Refused while parsing ("cannot deserialize tagged scalar into string"). Exit 1. | The YAML library differs. | ran (v0.2.4 binary, buffers verify) | waiting for the user |
| C10 | buffers.yaml: forms checked and kept | Empty, blank or comment-only file ("parse buffers.yaml: EOF"); null document; every form of version (1, "1", 1.0, 2, V1, yes, true, 0x1 refused with the same sentence; v1 accepted; absent refused); a second invalid YAML document ignored; UTF-16 file accepted; invalid UTF-8 refused; a directory in place of the file; a path component that is a file. | No difference measured. Kept. | Listed so that the user can see they were checked. | ran (v0.2.4 binary, buffers verify) | waiting for the user |
| C11 | completion scripts | Generated by cobra. | Generated by clap_complete; --no-descriptions is accepted and ignored. | Different library. | ran | waiting for the user |
| C12 | -t with malformed comma-separated text | cobra reports an error. | The port takes it as literal text for now; to be made equal. | Not yet ported. | ran | waiting for the user |

## Scripts

| id | where | before (v0.2.4) | after (the port) | reason | found | status |
|---|---|---|---|---|---|---|
| S1 | aip.sh | Uses buf and api-linter. | Uses kiln. | Plan WP3. | read | waiting for the user |
| S3 | audit.sh Go part | Discards errors. | Same (kept). audit.sh gained Rust checks (line limit, no unsafe, no unwrap or expect outside tests, doc comment on every pub item) next to the unchanged Go checks. scripts/docaudit is unchanged and still used for the Go code. | Old behaviour. | read | waiting for the user |
| S5 | baseline record | Not applicable. | The flaky run gopkg-none/buf-capnp is not recorded, because buf runs plugins per directory in parallel and the run fails at random on v0.2.4. | Flaky on the old tool. | ran | waiting for the user |
| S6 | baseline tamper test | Not applicable. | Detection was tested only by hand: exit 1, 4 of 4 named, a header-only change ignored. | The worker could not test it. | ran (by hand) | waiting for the user |
| S7 | scripts/same-output.sh | Not applicable. | Compares an old and a new build live. For buf it sets strategy: all, because with buf's default a failing plugin run is not deterministic (the lock is written or not). This is also why the run gopkg-none/buf-capnp is not in the baseline (S5). | Flaky on the old tool. | ran | waiting for the user |
| S8 | timing (docs/timing.md) | Not applicable. | The harness exists; nothing is measured yet. The permission system of the build session refused the old plugin's timing runs; it waits for the user. | Not measured. | not run | waiting for the user |

## CI, release and Bazel

| id | where | before (v0.2.4) | after (the port) | reason | found | status |
|---|---|---|---|---|---|---|
| R1 | setup-kiln action | Not applicable. | Pins kiln 0.4.4 with four checksums. It has no Windows branch. | Open follow-up. | read | waiting for the user |
| R2 | baseline job on Linux | Recorded on macOS. | Differs from the recording (protoc 37 against apt protoc, buf 1.76 against 1.72, md- runs). Needs an md skip and pinned hosts. | Not yet handled. | read; no workflow was run | waiting for the user |
| R3 | release build | GoReleaser Go build. | GitHub matrix on native runners. Cask layout is written from memory of GoReleaser output and must be compared before the first release. | Plan D13. | read; no workflow was run | waiting for the user |
| R4 | CI tools | Not applicable. | cargo-deny is unpinned. The actionlint v1.7.7 pin is not verified. There is no Rust cache. test.yaml changed by one line for actionlint SC2337. | Open items. | read | waiting for the user |
| R5 | Bazel | No Bazel files in the repository. | rules_rust files written and never run; the assumptions are listed in MODULE.bazel. | Bazel was not run (disk). | read | waiting for the user |
| R6 | TypeScript cells | Checked with tsc where present. | tsc is not installed on the build host, so those cells cannot be type-checked until it is. | Plan D12. | read | waiting for the user |
| R7 | Go-side checks | Not applicable. | Go install message on a real module, go get upgrade, and the nested-module case were not run (permission prompt unanswered). | Not run. | not run | waiting for the user |

## Notes

- The count of entries is not a promise that the list is complete. New differences found later are added here before any code is accepted.
- No entry is closed by this file. Closing needs a word from the user.
