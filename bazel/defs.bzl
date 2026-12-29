"""Bazel rules for protoc-gen-buffers.

buffers_generate runs protoc-gen-buffers under kiln on a proto_library, as a
build action, and writes the files of one target (flatbuffers, capnp, thrift,
ros, wire, nanopb or erpc) into a directory. Load it with:

    load("@tpp_buffers//bazel:defs.bzl", "buffers_generate")

kiln is not in the registry: pass one with kiln = (see kiln_binary in kiln.bzl).
"""

load("@protobuf//bazel/common:proto_info.bzl", "ProtoInfo")

TARGETS = ["flatbuffers", "capnp", "thrift", "ros", "wire", "nanopb", "erpc"]

# kiln runs protoc-gen-buffers from PATH, so the directory of the plugin goes
# first. Both caches are temporary: an action may not write outside its outputs.
_SCRIPT = """
set -eu
plugin_dir=$(cd "$(dirname "$PLUGIN")" && pwd)
PATH="$plugin_dir:$PATH"
export PATH
KILN_PLUGIN_CACHE=$(mktemp -d)
KILN_LINT_CACHE=$(mktemp -d)
export KILN_PLUGIN_CACHE KILN_LINT_CACHE
"$KILN" "$@"
"""

def _buffers_generate_impl(ctx):
    info = ctx.attr.proto[ProtoInfo]
    out = ctx.actions.declare_directory(ctx.label.name)
    args = ctx.actions.args()
    args.add("--emit=buffers=" + out.path)
    args.add("-C", "buffers.target=" + ctx.attr.target)

    # The ledger is written into the output, one per target.
    args.add("-C", "buffers.lock=" + out.path + "/buffers.lock")
    for param in ctx.attr.params:
        args.add("-C", "buffers." + param)
    args.add_all(info.transitive_proto_path, before_each = "-I")
    args.add_all(info.direct_sources)
    ctx.actions.run_shell(
        command = _SCRIPT,
        arguments = [args],
        inputs = info.transitive_sources,
        tools = [ctx.executable.plugin, ctx.file.kiln],
        outputs = [out],
        env = {
            "KILN": ctx.file.kiln.path,
            "PLUGIN": ctx.executable.plugin.path,
        },
        mnemonic = "BuffersGenerate",
        progress_message = "Running protoc-gen-buffers (%s) on %%{label}" % ctx.attr.target,
    )
    return [DefaultInfo(files = depset([out]))]

buffers_generate = rule(
    implementation = _buffers_generate_impl,
    doc = """Runs protoc-gen-buffers under kiln on the direct sources of a proto_library.

The files of the chosen target, and its buffers.lock, are written into a
directory named like the target. The sources must be real files at the root of
the repository (no strip_import_prefix, no generated protos), because kiln is
given their paths and the roots of the imports.""",
    attrs = {
        "proto": attr.label(
            mandatory = True,
            providers = [ProtoInfo],
            doc = "The proto_library to generate from.",
        ),
        "target": attr.string(
            mandatory = True,
            values = TARGETS,
            doc = "The schema language: one of flatbuffers, capnp, thrift, ros, wire, nanopb, erpc.",
        ),
        "params": attr.string_list(
            doc = """More plugin parameters as KEY=VALUE, each passed as -C buffers.KEY=VALUE.

The plugin reads target= (set from the target attribute), lock= (set to the
buffers.lock inside the output directory; a later lock= in params wins),
strict= (a severity spec such as "ordinal:error"), lang= (once for each
language the schema will be compiled into, for example "lang=go") and
go_module= (the Go module of generated Cap'n Proto code). Any other name is an
error of the plugin.""",
        ),
        "kiln": attr.label(
            mandatory = True,
            allow_single_file = True,
            cfg = "exec",
            doc = "The kiln binary (kiln_binary in kiln.bzl).",
        ),
        "plugin": attr.label(
            default = "//crates/protoc-gen-buffers:protoc-gen-buffers",
            executable = True,
            cfg = "exec",
            doc = "The plugin to run.",
        ),
    },
)
