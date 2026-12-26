// buffers: one AIP-native schema, every serialization surface.
//
// The generator and the CLI are Rust (crates/). This module holds one package,
// plugin/pb/bufferspbv1: the generated Go stubs of the buffers.v1 options, which
// the Go code of a proto annotated with them imports. It needs the protobuf
// runtime and nothing else, and scripts/check-go-stubs.sh keeps it so.
module github.com/the-protobuf-project/buffers

go 1.26.4

require google.golang.org/protobuf v1.36.12
