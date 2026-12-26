"""The kiln release binaries, pinned, and the target that picks one.

kiln is not in the Bazel Central Registry. This file fetches the release
binaries with their sha256 from the release's SHA256SUMS, and kiln_binary picks
the one for the platform:

    # MODULE.bazel
    kiln = use_extension("@tpp_buffers//bazel:kiln.bzl", "kiln")
    use_repo(kiln, "kiln_darwin_amd64", "kiln_darwin_arm64", "kiln_linux_amd64", "kiln_linux_arm64")

    # BUILD.bazel
    load("@tpp_buffers//bazel:kiln.bzl", "kiln_binary")
    kiln_binary(name = "kiln")

The version must equal kiln-abi in Cargo.toml and KILN_VERSION in
.github/actions/setup-kiln/action.yaml. Change them together, with the checksums.
"""

load("@bazel_tools//tools/build_defs/repo:http.bzl", "http_archive")

KILN_VERSION = "0.4.4"

# The sha256 of each release archive (SHA256SUMS of the release). There is no
# Windows entry: kiln_binary has no Windows branch either.
KILN_SHA256 = {
    "darwin-amd64": "107f9aa6eb3fcf6297b1780017e24f2a50a95abcb8e4ee1f3a4ee19ec7191f7e",
    "darwin-arm64": "d804b1073d0922b6f56cf75c33b7254379d681544b4d0e777798ed93646f0ecf",
    "linux-amd64": "5bcc3d76b520e549b346d77a1f388a29b7c660cc50cc1176e2049df85042c5b6",
    "linux-arm64": "a14165ab4dbec2c98aadec9f38b4dcfccd768fd117b74482c88a3b199b2192d5",
}

def _kiln_impl(module_ctx):
    # The tag-less extension fetches the four archives once for the whole build.
    for platform, sha256 in KILN_SHA256.items():
        http_archive(
            name = "kiln_" + platform.replace("-", "_"),
            build_file_content = 'exports_files(["kiln"])',
            sha256 = sha256,
            urls = ["https://github.com/the-protobuf-project/kiln/releases/download/v{v}/kiln-v{v}-{p}.tar.gz".format(
                p = platform,
                v = KILN_VERSION,
            )],
        )
    return module_ctx.extension_metadata(reproducible = True)

kiln = module_extension(
    implementation = _kiln_impl,
    doc = """Fetches the kiln release binaries as the repositories kiln_darwin_amd64,
kiln_darwin_arm64, kiln_linux_amd64 and kiln_linux_arm64. Each holds one file, kiln.""",
)

def kiln_binary(name, visibility = None):
    """Defines an alias, name, for the kiln binary of the execution platform.

    The package must see the repositories of the kiln extension (use_repo in
    its MODULE.bazel). Also defines four config_settings, named
    name + "_darwin_amd64" and so on.

    Args:
      name: the name of the alias.
      visibility: the visibility of the alias.
    """
    choices = {}
    for os, constraint in (("darwin", "macos"), ("linux", "linux")):
        for cpu, arch in (("amd64", "x86_64"), ("arm64", "aarch64")):
            setting = "{}_{}_{}".format(name, os, cpu)
            native.config_setting(
                name = setting,
                constraint_values = [
                    str(Label("@platforms//os:" + constraint)),
                    str(Label("@platforms//cpu:" + arch)),
                ],
            )

            # Label strings of a macro are read in the repository of the BUILD
            # file that calls it, which is where use_repo declared the kiln_ names.
            choices[":" + setting] = "@kiln_{}_{}//:kiln".format(os, cpu)
    native.alias(
        name = name,
        actual = select(
            choices,
            no_match_error = "kiln has no release for this platform (linux and macOS, amd64 and arm64)",
        ),
        visibility = visibility,
    )
