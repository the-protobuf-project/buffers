//! The install recipes of the compilers, one per package manager.

use crate::install::Install;

/// Builds an install value from its recipes, page and notes.
fn install(by: &[(&str, &str)], docs: &str, notes: &[&str]) -> Install {
    Install {
        by: by
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect(),
        docs: docs.to_string(),
        notes: notes.iter().map(|n| (*n).to_string()).collect(),
    }
}

/// How to install flatc.
pub(crate) fn flatc() -> Install {
    install(
        &[
            ("brew", "brew install flatbuffers"),
            ("apt", "sudo apt-get install -y flatbuffers-compiler"),
            ("dnf", "sudo dnf install -y flatbuffers-compiler"),
            ("pacman", "sudo pacman -S flatbuffers"),
            ("apk", "sudo apk add flatbuffers"),
            ("port", "sudo port install flatbuffers"),
        ],
        "https://flatbuffers.dev/flatbuffers_guide_building.html",
        &["Go output additionally wants flatbuffers 23.1.4 or newer; see capability.go."],
    )
}

/// How to install flatcc. Only Homebrew packages it among the managers this crate
/// detects; every other machine builds it from source, which the notes say.
pub(crate) fn flatcc() -> Install {
    install(
        &[("brew", "brew install flatcc")],
        "https://github.com/dvidelabs/flatcc",
        &["Without Homebrew, build it from source with CMake."],
    )
}

/// How to install the nanopb generator, a Python program. Homebrew and PyPI have the
/// version this was tested with. Debian, Fedora and Alpine package older ones, which
/// were not tried (Debian 12 has it only as `nanopb_generator.py`), so they get PyPI.
pub(crate) fn nanopb() -> Install {
    install(
        &[("brew", "brew install nanopb")],
        "https://jpa.kapsi.fi/nanopb/",
        &["Without Homebrew, in a Python virtual environment: pip install nanopb."],
    )
}

/// How to install erpcgen. No manager detected here packages it, and Homebrew's `erpc`
/// is another program, so there is no recipe: the releases have it as a binary.
pub(crate) fn erpc() -> Install {
    install(
        &[],
        "https://github.com/EmbeddedRPC/erpc/releases",
        &[
            "Take erpcgen from the zip for this system and put it on PATH.",
            "The erpc of Homebrew is another program. PyPI's erpc is the Python runtime, without erpcgen.",
        ],
    )
}

/// How to install capnp. Two packages on Debian and Ubuntu, and the second is the
/// one people miss: `libcapnp-dev` holds the schema files every generated
/// .capnp imports, and without it capnp reports "Import failed: /capnp/c++.capnp".
pub(crate) fn capnp() -> Install {
    install(
        &[
            ("brew", "brew install capnp"),
            ("apt", "sudo apt-get install -y capnproto libcapnp-dev"),
            ("dnf", "sudo dnf install -y capnproto capnproto-devel"),
            ("pacman", "sudo pacman -S capnproto"),
            ("apk", "sudo apk add capnproto capnproto-dev"),
            ("port", "sudo port install capnproto"),
        ],
        "https://capnproto.org/install.html",
        &[
            "Only the C++ generator ships with capnp; every other language is a \
           separate capnpc-<lang> binary. Run `buffers doctor` for those.",
        ],
    )
}

/// How to install thrift.
pub(crate) fn thrift() -> Install {
    install(
        &[
            ("brew", "brew install thrift"),
            ("apt", "sudo apt-get install -y thrift-compiler"),
            ("dnf", "sudo dnf install -y thrift"),
            ("pacman", "sudo pacman -S thrift"),
            ("apk", "sudo apk add thrift"),
            ("port", "sudo port install thrift"),
        ],
        "https://thrift.apache.org/docs/install/",
        &[],
    )
}
