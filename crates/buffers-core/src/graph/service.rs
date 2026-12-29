//! The call surface: services and their methods.

use crate::ledger::OrdinalSource;
use crate::options::Transport;

/// One proto service.
#[derive(Clone, Debug)]
pub struct Service {
    /// The full proto name.
    pub node: String,
    /// The name without its scope.
    pub name: String,
    /// The proto package declaring it.
    pub package: String,
    /// The path of the file declaring it.
    pub file: String,
    /// The leading comment, as prose.
    pub doc: String,
    /// Whether a Cap'n Proto interface is emitted.
    pub capnp_interface: bool,
    /// The interface's Cap'n Proto id, declared or derived.
    pub capnp_id: u64,
    /// Whether .srv files are emitted for the call methods.
    pub ros_service: bool,
    /// The declared eRPC service id, or 0 for none. Nothing can derive one: it has
    /// one byte, and two services on a link must not share it.
    pub erpc_id: i32,
    /// Restricts the service to the named targets; empty means all.
    pub targets: Vec<String>,
    /// Excludes the service from every target.
    pub skip: bool,
    /// The RPCs, in declaration order, which is also ordinal order.
    pub methods: Vec<Method>,
}

/// One RPC.
#[derive(Clone, Debug)]
pub struct Method {
    /// The full proto name.
    pub node: String,
    /// The name without its scope.
    pub name: String,
    /// The leading comment, as prose.
    pub doc: String,
    /// The full name of the service declaring it.
    pub parent: String,
    /// The full name of the request message, when the graph knows it.
    pub input: Option<String>,
    /// The full name of the response message, when the graph knows it.
    pub output: Option<String>,
    /// Whether the client streams its request.
    pub client_stream: bool,
    /// Whether the server streams its response.
    pub server_stream: bool,
    /// Resolved: never unspecified after a successful build.
    pub transport: Transport,
    /// The topic name for a topic method.
    pub topic: String,
    /// The .srv or .action base name.
    pub ros_name: String,
    /// The Cap'n Proto method ordinal, 0-based within the interface.
    pub ordinal: i32,
    /// Where the ordinal came from.
    pub ordinal_source: OrdinalSource,
    /// The AIP method classification: `Get`, `List`, ... or `Custom`.
    pub pattern: String,
    /// Restricts the method to the named targets; empty means all.
    pub targets: Vec<String>,
    /// Excludes the method; it still consumes its ordinal.
    pub skip: bool,
}
