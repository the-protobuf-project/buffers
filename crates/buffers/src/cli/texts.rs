//! The long descriptions of the commands, word for word as the Go tool prints them.

/// The long description of `root`.
pub const ROOT_LONG: &str = r#"buffers converts AIP-annotated protobuf into FlatBuffers, Cap'n Proto, Apache
Thrift, ROS 2 and Square Wire schema, and drives the toolchains that compile it.

Every field is assigned a target slot that does not move between runs, recorded
in buffers.lock. That file is the point of the tool: a proto field number and a
Cap'n Proto ordinal are different numbering schemes, and a slot that silently
shifts when someone deletes a field is a wire break that nothing else reports.

Thrift is the exception, and needs no ledger: its field ids are proto field
numbers, so nothing can shift."#;

/// The long description of `generate`.
pub const GENERATE_LONG: &str = r#"Compiles the protos, renders each target in buffers.yaml, and writes the ordinal
ledger.

With --lang, also runs the target's compiler (flatc, capnp) over the emitted
schema. Without it, schema is emitted and nothing is invoked."#;

/// The long description of `verify`.
pub const VERIFY_LONG: &str = r#"Rebuilds the ordinal ledger from the current protos and compares it to the
committed buffers.lock.

Run it in CI. A field's slot in an emitted schema is a wire format: a consumer
compiled against a schema where a field sat at ordinal 5 reads slot 5 forever,
and if a rebuild puts something else there, nothing — not protoc, not capnp, not
flatc, not the consumer — reports an error. It reads the wrong field.

Exits non-zero when the ledger would change, and prints what moved."#;

/// The long description of `doctor`.
pub const DOCTOR_LONG: &str = r#"Reports every external compiler buffers can drive, whether it is on this
machine, and the exact command to install the ones that are not — chosen for the
package manager you actually have.

Nothing here is required to emit schema. buffers renders .fbs, .capnp, .thrift
and .msg with no toolchain at all; these are only needed when a generate asks
for a language."#;

/// The long description of `completion`.
pub const COMPLETION_LONG: &str = r#"Generate the autocompletion script for buffers for the specified shell.
See each sub-command's help for details on how to use the generated script."#;

/// The long description of `bash`.
pub const BASH_LONG: &str = r#"Generate the autocompletion script for the bash shell.

This script depends on the 'bash-completion' package.
If it is not installed already, you can install it via your OS's package manager.

To load completions in your current shell session:

	source <(buffers completion bash)

To load completions for every new session, execute once:

#### Linux:

	buffers completion bash > /etc/bash_completion.d/buffers

#### macOS:

	buffers completion bash > $(brew --prefix)/etc/bash_completion.d/buffers

You will need to start a new shell for this setup to take effect."#;

/// The long description of `zsh`.
pub const ZSH_LONG: &str = r#"Generate the autocompletion script for the zsh shell.

If shell completion is not already enabled in your environment you will need
to enable it.  You can execute the following once:

	echo "autoload -U compinit; compinit" >> ~/.zshrc

To load completions in your current shell session:

	source <(buffers completion zsh)

To load completions for every new session, execute once:

#### Linux:

	buffers completion zsh > "${fpath[1]}/_buffers"

#### macOS:

	buffers completion zsh > $(brew --prefix)/share/zsh/site-functions/_buffers

You will need to start a new shell for this setup to take effect."#;

/// The long description of `fish`.
pub const FISH_LONG: &str = r#"Generate the autocompletion script for the fish shell.

To load completions in your current shell session:

	buffers completion fish | source

To load completions for every new session, execute once:

	buffers completion fish > ~/.config/fish/completions/buffers.fish

You will need to start a new shell for this setup to take effect."#;

/// The long description of `powershell`.
pub const POWERSHELL_LONG: &str = r#"Generate the autocompletion script for powershell.

To load completions in your current shell session:

	buffers completion powershell | Out-String | Invoke-Expression

To load completions for every new session, add the output of the above command
to your powershell profile."#;
