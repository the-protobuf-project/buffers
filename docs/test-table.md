# Old tests to new tests

The aim of the port is to carry the behaviour of the old tests, not only their number. This table maps each old test file to the new one.

Every Go test function of the repository (`grep "^func Test"` in `plugin/**/*_test.go`: 33 files, 116 tests) and every test of the part of protokit that this port replaces (`buffers/*_test.go` at protokit v1.4.6: 4 files, 19 tests) is listed once, with the Rust test that checks the same behaviour. Each pair was matched by reading both bodies: the inputs, the expected values and what is asserted. A name alone was never taken as a match. Where the Rust test is stricter or adds a case, the last column says so. Tests that exist only in Rust (the recordings of the Go tool, the Wire target, which had no Go tests, and the CLI shell) are not listed.

Paths are relative to the repository root. A function name alone is in the file of the row; `golden.rs` has one module for each target, so `capnp::golden` is the test `golden` in module `capnp`.

The Go tree is removed. The rows name the Go tests as they were at v0.2.4 (and protokit v1.4.6): `git show v0.2.4:PATH` prints one. The golden files moved, unchanged, from `plugin/factory/registry/testdata/golden` to `testdata/golden`.

## plugin/factory/config

2 files, 12 tests. The Rust tests build the same configs and assert the same outcome; `load_err` and `write` are the Go helpers `loadErr` and `write`.

| Go test | Rust file | Rust test | What was compared |
|---|---|---|---|
| `config_test.go: TestLoadMinimal` | `crates/buffers/tests/config_load.rs` | `load_minimal` | A minimal config loads and has one capnp entry. |
| `config_test.go: TestVersionIsRequiredAndChecked` | `crates/buffers/tests/config_load.rs` | `version_is_required_and_checked` | Missing `version` and `version: v99` both fail. |
| `config_test.go: TestProtoSourceMustBeUnambiguous` | `crates/buffers/tests/config_load.rs` | `proto_source_must_be_unambiguous` | No source fails; `paths` plus `descriptor_set` fails and names `descriptor_set`. |
| `config_test.go: TestTwoEntriesCannotClaimOneDirectory` | `crates/buffers/tests/config_load.rs` | `two_entries_cannot_claim_one_directory` | Two entries with `out: shared` fail. |
| `config_test.go: TestUnknownFieldIsRejected` | `crates/buffers/tests/config_load.rs` | `unknown_field_is_rejected` | The error names `strictt`. A second test, `unknown_field_in_nested_blocks_is_rejected`, is new. |
| `config_test.go: TestValidationReportsEveryProblemAtOnce` | `crates/buffers/tests/config_load.rs` | `validation_reports_every_problem_at_once` | `version`, `proto` and `generate` all appear in one error. |
| `config_test.go: TestMissingFileIsAnError` | `crates/buffers/tests/config_load.rs` | `missing_file_is_an_error` | A missing file is a read error, not an empty config. |
| `paths_test.go: TestPathsResolveAgainstTheConfigFile` | `crates/buffers/tests/config_paths.rs` | `paths_resolve_against_the_config_file` | `proto.paths`, `proto.imports`, `out` and `lock` resolve against the config directory. |
| `paths_test.go: TestEmptyLockStaysEmpty` | `crates/buffers/tests/config_paths.rs` | `empty_lock_stays_empty` | An unset `lock` stays empty. |
| `paths_test.go: TestOmittedOutMeansTheConfigDirectory` | `crates/buffers/tests/config_paths.rs` | `omitted_out_means_the_config_directory` | `out` defaults to the config directory; the entry directory is `capnp` below it. |
| `paths_test.go: TestOutputDirectories` | `crates/buffers/tests/config_paths.rs` | `output_directories` | `out_dir` and `lang_dir`, with and without the overrides. |
| `paths_test.go: TestModuleForPrefersTheEntry` | `crates/buffers/tests/config_paths.rs` | `module_for_prefers_the_entry` | The entry `go_module` wins over the top-level one. |

## plugin/factory/registry

8 files with tests (15 tests) and 3 helper files with none (`compare_test.go`, `harness_test.go`, `toolchain_harness_test.go`). The Rust tests run the built plugin under kiln, in `crates/protoc-gen-buffers/tests/e2e`. A toolchain that is missing skips the test with one line, as in Go, unless `BUFFERS_REQUIRE_TOOLCHAINS=1` makes it a failure (the Go tests had no such switch). The Go `-update` flag has no counterpart: no Rust test rewrites a golden.

| Go test | Rust file | Rust test | What was compared |
|---|---|---|---|
| `agreement_test.go: TestOrdinalsAgreeAcrossTargets` | `crates/protoc-gen-buffers/tests/e2e/agreement.rs` | `ordinals_agree_across_builds_and_never_clash` | Two builds give equal ledgers; the ledger is not empty; no two fields of a message share an ordinal. The Rust file adds `the_ledger_is_the_same_whichever_target_writes_it`. |
| `agreement_test.go: TestLedgerRoundTrips` | `crates/protoc-gen-buffers/tests/e2e/agreement.rs` | `a_ledger_round_trips` | A marshalled ledger parses back to an equal one. |
| `generated_test.go: TestGeneratedCppCompilesFromAMirroredTree` | `crates/protoc-gen-buffers/tests/e2e/generated.rs` | `generated_cpp_compiles_from_a_mirrored_tree` | flatc output for a mirrored tree compiles with `c++ -std=c++17 -fsyntax-only`. Like the Go test it needs the flatbuffers headers from `brew --prefix`. |
| `generated_test.go: TestGeneratedGoCompiles` | `crates/protoc-gen-buffers/tests/e2e/generated.rs` | `generated_go_compiles` | flatc Go output builds with `go build`; skips on a flatc without `--go-module-name`. |
| `generated_thrift_test.go: TestGeneratedThriftGoCompiles` | `crates/protoc-gen-buffers/tests/e2e/generated_thrift.rs` | `generated_thrift_go_compiles` | Thrift Go output builds with `go build`. |
| `generated_ts_test.go: TestGeneratedTypeScriptCompiles` | `crates/protoc-gen-buffers/tests/e2e/generated_ts.rs` | `generated_typescript_compiles` | flatc TypeScript is type-checked with a pinned `tsc` under `strict`; installed by npm into a temporary directory, so it needs the network. |
| `generatedstyle_test.go: TestGeneratedStyle` | `crates/protoc-gen-buffers/tests/e2e/style.rs` | `generated_files_have_no_separators_and_no_todo_markers` | No separator comment and no TODO, FIXME or XXX in the goldens or in `examples/generated`. `the_style_checks_see_what_they_are_for` is new. |
| `golden_test.go: TestGolden (5 subtests)` | `crates/protoc-gen-buffers/tests/e2e/golden.rs` | `capnp::golden, flatbuffers::golden, ros::golden, thrift::golden, wire::golden` | Each target against its recorded files below the header; the Go goldens are used as they are. |
| `golden_test.go: TestDeterminism (5 subtests)` | `crates/protoc-gen-buffers/tests/e2e/golden.rs` | `capnp::determinism, flatbuffers::determinism, ros::determinism, thrift::determinism, wire::determinism` | Two renders of one target give the same files and bytes. |
| `nullvalue_test.go: TestANullValueNeverReferencesStructProto (4 subtests)` | `crates/protoc-gen-buffers/tests/e2e/nullvalue.rs` | `a_null_value_never_references_struct_proto_capnp, _flatbuffers, _thrift, _ros` | The same list of forbidden references, per target. |
| `nullvalue_test.go: TestCapnpRendersANullArmAsVoidAndCompiles` | `crates/protoc-gen-buffers/tests/e2e/nullvalue.rs` | `capnp_renders_a_null_arm_as_void_and_compiles` | The arm is `:Void;` and `capnp compile -o-` accepts the schema. |
| `nullvalue_test.go: TestFlatcAcceptsANullArm` | `crates/protoc-gen-buffers/tests/e2e/nullvalue.rs` | `flatc_accepts_a_null_arm` | `flatc --cpp` accepts the schema. |
| `toolchain_test.go: TestFlatcAcceptsTheSchema` | `crates/protoc-gen-buffers/tests/e2e/toolchain.rs` | `flatc_accepts_the_schema` | Every emitted `.fbs` goes through `flatc --cpp`. |
| `toolchain_test.go: TestCapnpAcceptsTheSchema` | `crates/protoc-gen-buffers/tests/e2e/toolchain.rs` | `capnp_accepts_the_schema` | Every emitted `.capnp` goes through `capnp compile -o-`. |
| `toolchain_test.go: TestThriftAcceptsTheSchema` | `crates/protoc-gen-buffers/tests/e2e/toolchain.rs` | `thrift_accepts_the_schema` | Every emitted `.thrift` goes through `thrift --gen cpp`, one file per call. |

## plugin/factory/source/protofile

3 files, 16 tests. This package compiled protos with protocompile; the port asks kiln. The rows that name `crates/buffers/tests/pipeline_*.rs` are tests of the CLI pipeline (the part of `buffers` that runs kiln).

| Go test | Rust file | Rust test | What was compared |
|---|---|---|---|
| `descriptorset_test.go: TestFromDescriptorSetSelectsOnlyTheUsersFiles` | `crates/buffers/tests/pipeline_inputs.rs` | `a_descriptor_set_selects_only_the_users_files` | Only the user's files are picked for generation and the dependencies stay in the set. |
| `descriptorset_test.go: TestExplicitGenerateNarrowsTheSet` | `crates/buffers/tests/pipeline_inputs.rs` | `an_explicit_generate_list_narrows_the_set` | `proto.generate` narrows the set to exactly the named file; a name that is not in the set is an error (new). |
| `descriptorset_test.go: TestMissingDescriptorSetIsAnError` | `crates/buffers/tests/pipeline_inputs.rs` | `a_missing_malformed_or_empty_descriptor_set_is_an_error` | One Rust test for the three: a missing file fails. |
| `descriptorset_test.go: TestMalformedDescriptorSetIsAnError` | `crates/buffers/tests/pipeline_inputs.rs` | `a_missing_malformed_or_empty_descriptor_set_is_an_error` | Same test: a file that is not a descriptor set fails, and an empty one (new) fails. |
| `descriptorset_test.go: TestFromSourceCompilesAndCarriesComments` | `crates/buffers/tests/pipeline_source.rs` | `source_compiles_and_carries_comments` | The comment of a message and of a field survive the compile. |
| `descriptorset_test.go: TestProtosWithoutGoPackageAreUsable` | `crates/buffers/tests/pipeline_source.rs` | `a_proto_without_go_package_is_usable_and_a_declared_one_is_kept` | A proto with no `go_package` is processed and reports none. The Go test also checked that the made-up import path did not leak into the descriptor; the port makes none up for kiln, so that half has nothing to check. |
| `descriptorset_test.go: TestSynthesizeGoPackagesLeavesDeclaredOnesAlone` | `crates/buffers/tests/pipeline_source.rs` | `a_proto_without_go_package_is_usable_and_a_declared_one_is_kept` | The second half of the same Rust test: a declared `go_package` is kept as written. |
| `descriptorset_test.go: TestFromSourceReportsACompileError` | `crates/buffers/tests/pipeline_source.rs` | `a_compile_error_has_the_shape_of_the_old_one` | A malformed proto and a missing import fail with `compile: FILE:LINE:COL: ...`. The words after the position come from kiln ([differences.md](differences.md), E3). |
| `descriptorset_test.go: TestFromSourceWithNoProtosIsAnError` | `crates/buffers/tests/pipeline_inputs.rs` | `a_plan_needs_paths_and_protos_and_findable_generate_names` | An empty proto tree fails with `no .proto files under PATH`. |
| `options_test.go: TestAnAnnotationFromAnImportedProtoIsReadNotPanickedOn` | `crates/buffers-core/tests/options_import.rs` | `an_annotation_from_an_imported_proto_is_read_not_panicked_on` | `google.api.resource` of an imported annotation proto is read: type, singular, plural, pattern. |
| `options_test.go: TestAWellKnownTypeNeedsNoImportRoot` | `crates/buffers-core/tests/options_import.rs` | `a_well_known_type_needs_no_import_root` | A use of `google.protobuf.Timestamp` needs no import root; the dependency file is in the graph. |
| `protofile_test.go: TestIsDependencyOnly` | `crates/buffers/tests/pipeline_inputs.rs` | `dependency_only_paths_are_never_generated_from` | The same prefixes are dependencies; `googleapis_local/`, `my/google/` and the like are the user's. |
| `protofile_test.go: TestDiscoverReturnsRootRelativePaths` | `crates/buffers/tests/pipeline_inputs.rs` | `discover_returns_sorted_root_relative_proto_paths` | Sorted, root-relative, `.proto` files only. |
| `protofile_test.go: TestDiscoverAcrossRootsDoesNotDuplicate` | `crates/buffers/tests/pipeline_inputs.rs` | `discover_across_roots_lists_a_path_once` | A path in two roots is listed once. |
| `protofile_test.go: TestDiscoverMissingRootIsAnError` | `crates/buffers/tests/pipeline_inputs.rs` | `a_missing_root_is_an_error_with_the_go_sentence` | A missing root fails, with the sentence Go used. |
| `protofile_test.go: TestLoadRequiresASource` | `crates/buffers/tests/pipeline_inputs.rs` | `a_plan_needs_paths_and_protos_and_findable_generate_names` | No paths and no descriptor set fails with `no proto paths given`. |

## plugin/factory/target/capnp

1 file, 4 tests.

| Go test | Rust file | Rust test | What was compared |
|---|---|---|---|
| `names_test.go: TestMember` | `crates/buffers-core/tests/capnp_names.rs` | `member_names` | Same 13 inputs and outputs. |
| `names_test.go: TestTypeName` | `crates/buffers-core/tests/capnp_names.rs` | `type_names` | Same 7. |
| `names_test.go: TestEnumerant` | `crates/buffers-core/tests/capnp_names.rs` | `enumerants` | Same 10. |
| `names_test.go: TestCxxNamespace` | `crates/buffers-core/tests/capnp_names.rs` | `cxx_namespaces` | Same 3. |

## plugin/factory/target/emit

1 file, 6 tests. The Go `In`, `Out`, `Raw` are `indent`, `outdent`, `raw`.

| Go test | Rust file | Rust test | What was compared |
|---|---|---|---|
| `emit_test.go: TestBlockIndentsAndCloses` | `crates/buffers-core/tests/emit_buf.rs` | `block_indents_and_closes` | Nested blocks indent by two spaces and close. |
| `emit_test.go: TestUnbalancedOutIsClampedRatherThanPanicking` | `crates/buffers-core/tests/emit_buf.rs` | `unbalanced_out_is_clamped_rather_than_panicking` | Depth clamps at zero. |
| `emit_test.go: TestEmptyLineCarriesNoTrailingWhitespace` | `crates/buffers-core/tests/emit_buf.rs` | `empty_line_carries_no_trailing_whitespace` | No trailing blanks on an empty line. |
| `emit_test.go: TestDocSkipsEmptyDescriptions` | `crates/buffers-core/tests/emit_buf.rs` | `doc_skips_empty_descriptions` | Empty docs write nothing; a blank doc line keeps the marker. |
| `emit_test.go: TestBytesEndsInExactlyOneNewline` | `crates/buffers-core/tests/emit_buf.rs` | `bytes_ends_in_exactly_one_newline` | None, one and several newlines give one. |
| `emit_test.go: TestCustomIndentUnit` | `crates/buffers-core/tests/emit_buf.rs` | `custom_indent_unit` | A tab as indent unit. |

## plugin/factory/target/flatbuffers

2 files, 8 tests. The Go tests built `buffers.Message` values; the Rust ones build `graph::Field` and `graph::Oneof` values and call `plan_slots` and `union_arms`.

| Go test | Rust file | Rust test | What was compared |
|---|---|---|---|
| `plan_test.go: TestPlainFieldsTakeConsecutiveIds` | `crates/buffers-core/tests/flatbuffers_plan.rs` | `plain_fields_take_consecutive_ids` | Ids 0, 1, 2. |
| `plan_test.go: TestUnionConsumesTwoIdsAndNamesTheSecond` | `crates/buffers-core/tests/flatbuffers_plan.rs` | `union_consumes_two_ids_and_names_the_second` | Three slots; the union is at id 2; the next field is at id 3. |
| `plan_test.go: TestReservedHoldsAnIdOpen` | `crates/buffers-core/tests/flatbuffers_plan.rs` | `reserved_holds_an_id_open` | A placeholder at id 1 with an explanation; the Rust test also asserts the explanation text. |
| `plan_test.go: TestSkippedFieldStillConsumesItsId` | `crates/buffers-core/tests/flatbuffers_plan.rs` | `skipped_field_still_consumes_its_id` | A placeholder; the next id is 2. |
| `plan_union_test.go: TestArmsInterleavedWithPlainFields` | `crates/buffers-core/tests/flatbuffers_plan.rs` | `arms_interleaved_with_plain_fields` | The union takes the first arm's place; the field between the arms is at id 3. |
| `plan_union_test.go: TestSkippedOneofHoldsOneId` | `crates/buffers-core/tests/flatbuffers_plan.rs` | `skipped_oneof_holds_one_id` | One placeholder; the next id is 2. |
| `plan_union_test.go: TestUnionArmsAreOrderedByOrdinal` | `crates/buffers-core/tests/flatbuffers_plan.rs` | `union_arms_are_ordered_by_ordinal` | `early` before `late`. |
| `plan_union_test.go: TestUnionArmsSkipExcluded` | `crates/buffers-core/tests/flatbuffers_plan.rs` | `union_arms_skip_excluded` | A skipped arm is left out. |

## plugin/factory/target/langs

6 files, 27 tests. The Rust tests are in the unit tests of `crates/buffers-langs`. The tests that run `go` skip when it is not installed, as in Go.

| Go test | Rust file | Rust test | What was compared |
|---|---|---|---|
| `gofiles_test.go: TestRenameLowercasesAndSnakes` | `crates/buffers-langs/src/tests/gofiles.rs` | `rename_lowercases_and_snakes` | Four files renamed to snake_case, one below `sensors/v1`. |
| `gofiles_test.go: TestBuildConstrainedNamesAreGuarded` | `crates/buffers-langs/src/tests/gofiles.rs` | `build_constrained_names_are_guarded` | No name ends in `_test`, `_linux`, `_windows` or `_amd64`. |
| `gofiles_test.go: TestGuardedNamesStillCompileAsOnePackage` | `crates/buffers-langs/src/tests/gofiles.rs` | `guarded_names_still_compile_as_one_package` | `go build ./...` accepts the renamed package. |
| `gofiles_test.go: TestOnlyGoOutputIsRenamed` | `crates/buffers-langs/src/tests/gofiles.rs` | `only_go_output_is_renamed` | flatbuffers/java no, capnp/go no, flatbuffers/go yes. |
| `gostage_test.go: TestRenamingNeverOverwritesAnExistingFile` | `crates/buffers-langs/src/tests/gostage.rs` | `renaming_never_overwrites_an_existing_file` | The pre-existing file keeps its content. |
| `gostage_test.go: TestRunWithGoRenameIsIdempotent` | `crates/buffers-langs/src/tests/gostage.rs` | `run_with_go_rename_is_idempotent` | Two staged runs leave one file. |
| `gostage_test.go: TestRenameIsIdempotent` | `crates/buffers-langs/src/tests/gostage.rs` | `rename_is_idempotent` | The second pass renames nothing. |
| `install_test.go: TestInstallLinePrefersTheDetectedManager` | `crates/buffers-langs/src/tests/install.rs` | `install_line_prefers_the_detected_manager` | The detected manager's command; skips with no manager. |
| `install_test.go: TestInstallLineFallsBackToDocs` | `crates/buffers-langs/src/tests/install.rs` | `install_line_falls_back_to_docs` | The docs URL. |
| `install_test.go: TestInstallDetailCarriesNotes` | `crates/buffers-langs/src/tests/install.rs` | `install_detail_carries_notes` | Notes appear and every line is indented. |
| `install_test.go: TestEveryToolHasARecipeForEveryManagerWeDetect` | `crates/buffers-langs/src/tests/install.rs` | `every_tool_has_a_recipe_for_every_manager_we_detect` | Every tool has a recipe for every detectable manager, and a docs URL. |
| `install_test.go: TestManagerBinariesCoverEveryManager` | `crates/buffers-langs/src/tests/install.rs` | `manager_binaries_cover_every_manager` | Every manager has a binary to look up. |
| `layout_test.go: TestPlanMirrorsSourceTreeForFlatLanguages` | `crates/buffers-langs/src/tests/layout.rs` | `plan_mirrors_source_tree_for_flat_languages` | `out/sensors/v1` and `out/buffers`. |
| `layout_test.go: TestPlanDoesNotDoubleNestSelfNestingLanguages` | `crates/buffers-langs/src/tests/layout.rs` | `plan_does_not_double_nest_self_nesting_languages` | go, java, kotlin, python write to `out`. |
| `layout_test.go: TestCapnpRustAndCppAreNotNestedTwice` | `crates/buffers-langs/src/tests/layout.rs` | `capnp_rust_and_cpp_are_not_nested_twice` | capnp rust, c++, cpp to `out`; flatbuffers rust nests. |
| `layout_test.go: TestFlatLanguagesKeepIncludePrefixes` | `crates/buffers-langs/src/tests/layout.rs` | `flat_languages_keep_include_prefixes` | `--keep-prefix` for cpp, not for go. |
| `layout_test.go: TestPackageFlagsFollowTheProtoOptions` | `crates/buffers-langs/src/tests/layout.rs` | `package_flags_follow_the_proto_options` | java prefix, go namespace and module flags, no Java flag for kotlin. |
| `layout_test.go: TestJVMPrefixOnlyWhenReconcilable` | `crates/buffers-langs/src/tests/layout.rs` | `jvm_prefix_only_when_reconcilable` | The same five cases, and `jvm_package_reconcilable` both ways. |
| `layout_test.go: TestKotlinNeverHonoursADistinctJVMPackage` | `crates/buffers-langs/src/tests/layout.rs` | `kotlin_never_honours_a_distinct_jvm_package` | Distinct no, equal yes. |
| `layout_test.go: TestGroupFilesBucketsByDirectory` | `crates/buffers-langs/src/tests/layout.rs` | `group_files_buckets_by_directory` | Four files in three buckets, sorted inside each. |
| `runtimeloaded_test.go: TestRuntimeLoadedIsNotAGeneratorClaim` | `crates/buffers-langs/src/tests/runtimeloaded.rs` | `runtime_loaded_is_not_a_generator_claim` | capnp/python is runtime-loaded, mentions `capnp.load`, is no generator and has no install line. |
| `runtimeloaded_test.go: TestRuntimeLoadedForListsTheLanguage` | `crates/buffers-langs/src/tests/runtimeloaded.rs` | `runtime_loaded_for_lists_the_language` | `[python]` for capnp, none for flatbuffers. |
| `typescript_test.go: TestTypeScriptNestsByNamespaceOnBothToolchains` | `crates/buffers-langs/src/tests/typescript.rs` | `type_script_nests_by_namespace_on_both_toolchains` | Both spellings on both toolchains nest by namespace and write to `out`. |
| `typescript_test.go: TestTypeScriptTakesNoIncludePrefix` | `crates/buffers-langs/src/tests/typescript.rs` | `type_script_takes_no_include_prefix` | No `--keep-prefix`. |
| `typescript_test.go: TestBothTypeScriptSpellingsReachAGenerator` | `crates/buffers-langs/src/tests/typescript.rs` | `both_type_script_spellings_reach_a_generator` | `ts` and `typescript` map to the same flatc flag and capnp generator. |
| `typescript_test.go: TestCapnpLanguagesListsEachSpellingOnce` | `crates/buffers-langs/src/tests/typescript.rs` | `capnp_languages_lists_each_spelling_once` | No alias listed, every generator listed, `ts` present; the Rust test also pins the whole list. |
| `typescript_test.go: TestCapnpTypeScriptNestedImportsFiresOnlyWhenNested` | `crates/buffers-langs/src/tests/typescript.rs` | `capnp_type_script_nested_imports_fires_only_when_nested` | The same six cases. |

## plugin/factory/target/names

1 file, 4 tests. The Go package is `naming` in `crates/buffers-core`.

| Go test | Rust file | Rust test | What was compared |
|---|---|---|---|
| `names_test.go: TestPascal` | `crates/buffers-core/tests/naming_names.rs` | `pascal_cases` | Same 9. |
| `names_test.go: TestCamel` | `crates/buffers-core/tests/naming_names.rs` | `camel_cases` | Same 8. |
| `names_test.go: TestScreamingSnake` | `crates/buffers-core/tests/naming_names.rs` | `screaming_snake_cases` | Same 9. |
| `names_test.go: TestScreamingSnakeFeedsEnumPrefixStripping` | `crates/buffers-core/tests/naming_names.rs` | `screaming_snake_feeds_enum_prefix_stripping` | The prefix of an enum is the prefix of its values. |

## plugin/factory/target/ros

1 file, 4 tests.

| Go test | Rust file | Rust test | What was compared |
|---|---|---|---|
| `types_test.go: TestFieldName` | `crates/buffers-core/tests/ros_names.rs` | `field_name_table` | Same 12 inputs, outputs and reasons. |
| `types_test.go: TestFieldNameOutputIsAlwaysLegal` | `crates/buffers-core/tests/ros_names.rs` | `field_name_output_is_always_legal` | Same 13 inputs; same checks on the first and last character, alphabet and doubled underscores. |
| `types_test.go: TestFlatten` | `crates/buffers-core/tests/ros_names.rs` | `flatten_joins_the_enclosing_names` | Same 4. |
| `types_test.go: TestQualifyOmitsTheOwnPackage` | `crates/buffers-core/tests/ros_names.rs` | `qualify_omits_the_own_package` | Own package, other package and no package. |

## plugin/factory/target/thrift

5 files, 20 tests.

| Go test | Rust file | Rust test | What was compared |
|---|---|---|---|
| `collide_test.go: TestFlattenedNamesCollide` | `crates/buffers-core/tests/thrift_collide.rs` | `flattened_names_collide` | `FooBar` and `Foo.Bar` give one diagnostic naming both nodes and `FooBar`. The Rust test renders a small proto instead of a hand-built file. |
| `collide_test.go: TestDistinctNamesDoNotCollide` | `crates/buffers-core/tests/thrift_collide.rs` | `distinct_names_do_not_collide` | No diagnostic. |
| `collide_test.go: TestDocCommentCannotBeClosedByItsContent` | `crates/buffers-core/tests/thrift_collide.rs` | `a_doc_comment_cannot_be_closed_by_its_content` | `close_safe` removes `*/` and leaves prose alone. |
| `fieldid_test.go: TestFieldIDCeiling` | `crates/buffers-core/tests/thrift_fieldid.rs` | `the_field_id_ceiling_is_the_signed_16_bit_maximum` | 1 and 32767 fit; 32768 and 536870911 do not. `zero_and_negative_numbers_do_not_fit` is new. |
| `fieldid_test.go: TestOversizedFieldIsDiagnosed` | `crates/buffers-core/tests/thrift_fieldid.rs` | `an_oversized_field_is_diagnosed` | One `target` diagnostic naming 40000 and 32767; 32767 passes. |
| `languages_test.go: TestLanguagesCoversTheCoreGenerators` | `crates/buffers-core/tests/thrift_langs.rs` | `languages_cover_the_core_generators` | The same eleven generators. |
| `languages_test.go: TestLanguagesIsWellFormed` | `crates/buffers-core/tests/thrift_langs.rs` | `languages_are_well_formed` | No duplicate, names match the generator alphabet. |
| `languages_test.go: TestLanguagesAgainstInstalledThrift` | `crates/buffers-core/tests/thrift_langs.rs` | `languages_against_the_installed_thrift_only_report` | Only reports (Go logged, Rust prints) and skips without thrift. `a_language_thrift_cannot_emit_is_refused_with_the_list` is new. |
| `names_test.go: TestIdentLeavesProtoNamesAlone` | `crates/buffers-core/tests/thrift_names.rs` | `ident_leaves_proto_names_alone` | Same 8. |
| `names_test.go: TestIdentSuffixesReservedWords` | `crates/buffers-core/tests/thrift_names.rs` | `ident_suffixes_reserved_words` | Same 13. |
| `names_test.go: TestTypeNameFlattensNesting` | `crates/buffers-core/tests/thrift_names.rs` | `type_name_flattens_nesting` | Same 4. `a_reserved_type_name_and_the_empty_name_are_guarded` is new. |
| `names_test.go: TestUnionNameAgreesWithFlatBuffersAtTopLevel` | `crates/buffers-core/tests/thrift_names.rs` | `union_name_agrees_with_flatbuffers_at_top_level` | Same 2. |
| `names_test.go: TestNormalizeLangResolvesAliases` | `crates/buffers-core/tests/thrift_names.rs` | `normalize_lang_resolves_aliases` | Same 7. |
| `types_test.go: TestScalarKeepsWidthAndSign` | `crates/buffers-core/tests/thrift_types.rs` | `scalar_keeps_width_and_sign` | Same 13 kinds. |
| `types_test.go: TestLossyKindsCarryANote` | `crates/buffers-core/tests/thrift_types.rs` | `lossy_kinds_carry_a_note_and_exact_ones_do_not` | Five lossy kinds with a note, four exact without. |
| `types_test.go: TestUnsignedIsDiagnosed` | `crates/buffers-core/tests/thrift_types.rs` | `unsigned_is_diagnosed` | Four unsigned kinds give a `target` diagnostic; int64 none. |
| `types_test.go: TestModifierFollowsProto3Presence` | `crates/buffers-core/tests/thrift_types.rs` | `the_modifier_follows_proto3_presence` | The same six cases. |
| `types_test.go: TestRequiredIsNeverEmitted` | `crates/buffers-core/tests/thrift_types.rs` | `required_is_never_emitted` | No `required`; a note names AIP-203. |
| `types_test.go: TestWrapperCarriesTheWrappedKindsCaveats` | `crates/buffers-core/tests/thrift_types.rs` | `a_wrapper_carries_the_wrapped_kinds_caveats` | A boxed uint32 is unsigned, diagnosed and noted; a boxed float has the widening note. |
| `types_test.go: TestUnsignedNoteNamesTheActualKind` | `crates/buffers-core/tests/thrift_types.rs` | `the_unsigned_note_names_the_actual_kind` | The note names uint32, fixed32, uint64 and fixed64. |

## protokit v1.4.6, package buffers

4 files, 19 tests: the ledger, ordinal and diagnostics tests of the part of protokit that this port replaces (read with `git show v1.4.6:buffers/NAME` in the protokit repository). The package has no other test files.

| Go test | Rust file | Rust test | What was compared |
|---|---|---|---|
| `diag_test.go: TestParseStrictRejectsARuleSetTwice` | `crates/buffers-core/tests/diag_strict.rs` | `parse_strict_rejects_a_rule_set_twice` | A rule set twice fails and is named; distinct rules parse. The Rust test also pins the sentence. |
| `lock_test.go: TestParseLockRejectsALedgerWithNoVersion` | `crates/buffers-core/tests/ledger_lock.rs` | `parse_lock_rejects_a_ledger_with_no_version` | Version 0 is refused (the Rust test pins the sentence). |
| `lock_test.go: TestParseLockAcceptsTheCurrentVersionAndIndexesIt` | `crates/buffers-core/tests/ledger_lock.rs` | `parse_lock_accepts_the_current_version_and_indexes_it` | Field 3 indexes to ordinal 7. |
| `lock_test.go: TestEqualComparesTheRecordsRatherThanTheCache` | `crates/buffers-core/tests/ledger_lock.rs` | `equal_compares_the_records_rather_than_the_cache` | Different ordinals differ; a different `name` does not. The Go behaviour that a key missing on one side reads as ordinal 0 is pinned in `ledger_equal.rs`. |
| `ordinal_test.go: TestDeriveOrdinalsIsDenseAndZeroBased` | `crates/buffers-core/tests/ledger_ordinal.rs` | `derive_ordinals_is_dense_and_zero_based` | 1, 2, 3 give 0, 1, 2. |
| `ordinal_test.go: TestDeriveOrdinalsSkipsLeadingNumbers` | `crates/buffers-core/tests/ledger_ordinal.rs` | `derive_ordinals_skips_leading_numbers` | 5, 6, 7 give 0, 1, 2. |
| `ordinal_test.go: TestReservedHoldsTheSlotOfADeletedField` | `crates/buffers-core/tests/ledger_ordinal.rs` | `reserved_holds_the_slot_of_a_deleted_field` | Fields do not move; slot 3 is held. |
| `ordinal_test.go: TestUnreservedDeletionMovesEveryLaterField` | `crates/buffers-core/tests/ledger_ordinal.rs` | `unreserved_deletion_moves_every_later_field` | Fields 4 and 5 move to 2 and 3; one diagnostic whose hint says `reserved 3;`. |
| `ordinal_test.go: TestReservedAboveTheLiveFieldsIsNotExpanded` | `crates/buffers-core/tests/ledger_ordinal.rs` | `reserved_above_the_live_fields_is_not_expanded` | A range from 100 to 536870911 is skipped, not truncated. |
| `ordinal_test.go: TestOrdinalSpaceIsBounded` | `crates/buffers-core/tests/ledger_ordinal.rs` | `ordinal_space_is_bounded` | Truncated, and at most the cap held. `the_cap_is_reached_exactly_at_8192_numbers` is new. |
| `ordinal_test.go: TestTruncationDerivesFromTheLiveFieldsAlone` | `crates/buffers-core/tests/ledger_ordinal.rs` | `truncation_derives_from_the_live_fields_alone` | After truncation nothing is held and the ordinals equal those of the live fields. `gap_reports_stop_at_sixteen_numbers` is new. |
| `ordinal_assign_test.go: TestLedgerOutranksDerivationAndReportsTheDisagreement` | `crates/buffers-core/tests/ledger_assign.rs` | `ledger_outranks_derivation_and_reports_the_disagreement` | Ordinal 3 from the ledger, source `Locked`, a diagnostic. |
| `ordinal_assign_test.go: TestPinOutranksTheLedger` | `crates/buffers-core/tests/ledger_assign.rs` | `pin_outranks_the_ledger` | Ordinal 7, source `Pinned`, the contradiction is reported (the Rust test pins the sentence). |
| `ordinal_assign_test.go: TestCollidingPinsAreReported` | `crates/buffers-core/tests/ledger_assign.rs` | `colliding_pins_are_reported` | "already taken". |
| `ordinal_assign_test.go: TestHintsReadCorrectlyWithoutAVocabulary` | `crates/buffers-core/tests/ledger_assign.rs` | `hints_read_correctly_without_a_vocabulary` | No "the an", no double blank, no empty `()`; the Rust test also pins the two fallback phrases. |
| `ordinal_assign_test.go: TestEnumOrdinalsAreContiguousFromZero` | `crates/buffers-core/tests/ledger_assign.rs` | `enum_ordinals_are_contiguous_from_zero` | 0, 1, 2 for numbers 0, 1, 40. |
| `ordinal_assign_test.go: TestJoinNumbersCollapsesRunsIntoReservedSyntax` | `crates/buffers-core/tests/ledger_assign.rs` | `join_numbers_collapses_runs_into_reserved_syntax` | The same five cases, and the empty list. |
| `ordinal_assign_test.go: TestPinOntoAReservedSlotIsReported` | `crates/buffers-core/tests/ledger_assign.rs` | `pin_onto_a_reserved_slot_is_reported` | "reserved field number 2" and no placeholder at the pinned ordinal. |
| `ordinal_assign_test.go: TestEnumAliasesShareAnOrdinalWithoutLeavingAGap` | `crates/buffers-core/tests/ledger_assign.rs` | `enum_aliases_share_an_ordinal_without_leaving_a_gap` | Aliases share an ordinal; 0, 1, 2 are all assigned. |

## Counts

| | Go tests | Ported | Not ported |
|---|---:|---:|---:|
| plugin/factory/config | 12 | 12 | 0 |
| plugin/factory/registry | 15 | 15 | 0 |
| plugin/factory/source/protofile | 16 | 16 | 0 |
| plugin/factory/target/capnp | 4 | 4 | 0 |
| plugin/factory/target/emit | 6 | 6 | 0 |
| plugin/factory/target/flatbuffers | 8 | 8 | 0 |
| plugin/factory/target/langs | 27 | 27 | 0 |
| plugin/factory/target/names | 4 | 4 | 0 |
| plugin/factory/target/ros | 4 | 4 | 0 |
| plugin/factory/target/thrift | 20 | 20 | 0 |
| protokit v1.4.6, package buffers | 19 | 19 | 0 |
| **Total** | **135** | **135** | **0** |

**NOT PORTED: none.** Six Go tests share three Rust tests (the rows of the protofile table that name the same function); no Go behaviour is without a Rust check.

## New tests without an old counterpart

- `crates/protoc-gen-buffers/src/tests/dupes.rs`: duplicate file names handed to the host (E13).
- `crates/protoc-gen-buffers/src/tests/openenum.rs` and `crates/buffers/tests/pipeline_openenum.rs`: a closed enum in proto3 is refused (E14).
- `crates/buffers-core/src/targets/thrift/run/order/sort.rs` (its tests) and `crates/buffers-core/tests/thrift_baseline/`: declaration order of thrift (H16) and the accepted list.
- `crates/buffers-core/tests/flatbuffers_langs.rs`, `crates/buffers-langs/src/tests/flatcc_{copy,fake,real,refused}.rs` and `crates/buffers/tests/{cli_flatcc,cli_doctor_c}.rs`: C for flatbuffers through flatcc (N1).
- `crates/buffers-core/tests/nanopb_options.rs`, `crates/buffers-langs/src/tests/nanopb_fake.rs`, `crates/buffers/tests/{cli_nanopb,cli_nanopb_real}.rs` and the case `crates/protoc-gen-buffers/testdata/bounds-nanopb`: the nanopb target, its generator, and the C round trip against the bytes of protoc (N4).
- `crates/buffers-core/tests/erpc_rules.rs`, `crates/buffers-langs/src/tests/erpc_fake.rs`, `crates/buffers/tests/{cli_erpc,cli_erpc_example,cli_erpc_real}.rs` and the case `crates/protoc-gen-buffers/testdata/calls-erpc`: the erpc target, erpcgen, and calls between C, Python and Java over TCP (N5).
- `scripts/baseline/accepted-selftest.sh`: the self-test of the accepted-differences check.

## What does not carry over

- **Go-only mechanics.** `go test ./... -update` has no counterpart. A golden is never rewritten by a test or a flag; the Rust tests only compare. The made-up `go_package` of the Go source reader (`TestProtosWithoutGoPackageAreUsable`, second half) does not exist any more, because kiln needs none.
- **Tests that skip.** As in Go, a test that needs a compiler or the network skips with one line when it is missing: `flatc`, `capnp`, `thrift`, `go`, `c++` with the flatbuffers headers from Homebrew, and `npm` for the TypeScript check. Set `BUFFERS_REQUIRE_TOOLCHAINS=1` (`just rust-test-strict`) to make a missing tool a failure; CI does.
- **Where the Rust test is looser.** `TestLanguagesAgainstInstalledThrift` only reported in Go, and only reports in Rust.
- **Tests that are only in Rust.** The CLI tests that have no Go counterpart are in `crates/buffers/tests/pipeline_*.rs` and `cli_*.rs`; the tests of the Go import path rules are in `crates/buffers-core/tests/gopkg_*.rs`, and `gopath_names.rs` holds the tests of the Go names. None is listed above.

How the new tests relate to v0.2.4 as a whole, beyond these pairs, is in [differences.md](differences.md) (every difference) and [on-kiln.md](on-kiln.md#how-it-is-checked) (the recorded baseline and the live comparison).
