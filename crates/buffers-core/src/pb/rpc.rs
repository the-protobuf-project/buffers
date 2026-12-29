//! buffers/v1/rpc.proto: the service and method options and the transport.

use kiln_abi::prost;

/// Shapes how one service lands in each target.
#[derive(Clone, PartialEq, prost::Message)]
#[prost(prost_path = "::kiln_abi::prost")]
pub struct ServiceOptions {
    /// Excludes the service from every target.
    #[prost(bool, tag = "1")]
    pub skip: bool,
    /// Whether a Cap'n Proto `interface` is emitted; unset means yes when it has methods.
    #[prost(bool, optional, tag = "2")]
    pub capnp_interface: Option<bool>,
    /// Pins the interface's Cap'n Proto ID.
    #[prost(int64, tag = "3")]
    pub capnp_id: i64,
    /// Whether .srv files are emitted for the methods.
    #[prost(bool, optional, tag = "4")]
    pub ros_service: Option<bool>,
    /// Restricts the service to the named targets.
    #[prost(string, repeated, tag = "5")]
    pub targets: Vec<String>,
    /// The eRPC service id, from 1 to 255; 0 when none is declared.
    #[prost(int32, tag = "6")]
    pub erpc_id: i32,
}

/// Shapes how one method lands in each target.
#[derive(Clone, PartialEq, prost::Message)]
#[prost(prost_path = "::kiln_abi::prost")]
pub struct MethodOptions {
    /// Excludes the method; it still consumes its Cap'n Proto ordinal.
    #[prost(bool, tag = "1")]
    pub skip: bool,
    /// Pins the 0-based Cap'n Proto method ordinal within the interface; leave unset.
    #[prost(int32, tag = "2")]
    pub ordinal: i32,
    /// The call shape, a [`Transport`].
    #[prost(enumeration = "Transport", tag = "3")]
    pub transport: i32,
    /// Overrides the ROS topic name of a `TRANSPORT_TOPIC` method.
    #[prost(string, tag = "4")]
    pub topic: String,
    /// Overrides the emitted .srv or .action base name.
    #[prost(string, tag = "5")]
    pub ros_type: String,
    /// Restricts the method to the named targets.
    #[prost(string, repeated, tag = "6")]
    pub targets: Vec<String>,
}

/// How the messages of a method move.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, prost::Enumeration)]
#[prost(prost_path = "::kiln_abi::prost")]
#[repr(i32)]
pub enum Transport {
    /// `TRANSPORT_UNSPECIFIED = 0`: classified from the shape of the method.
    Unspecified = 0,
    /// `TRANSPORT_CALL = 1`: a request and response pair.
    Call = 1,
    /// `TRANSPORT_TOPIC = 2`: a one-way publication.
    Topic = 2,
    /// `TRANSPORT_ACTION = 3`: a goal, feedback and result triple; the method must be long-running.
    Action = 3,
}
