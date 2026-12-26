// Command dumper is a protoc plugin that freezes what the old protoc-gen-buffers
// builds. It runs the same schema build (same annotation reader and vocabulary,
// ledger off, no strict) and writes one file, model.txt: a line-based,
// deterministic dump of everything the Schema holds for the generated files.
//
// Format: one node per line, "kind key=value key=value", strings Go-quoted (%q),
// lists as space separated quoted items in brackets, no pointers (a reference is
// the node name or path it points at), no map iteration order.
package main

import (
	"fmt"
	"io"
	"os"

	"google.golang.org/protobuf/compiler/protogen"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/pluginpb"

	protosource "github.com/the-protobuf-project/buffers/plugin/factory/source/proto"
	"github.com/the-protobuf-project/buffers/plugin/factory/source/protofile"
	"github.com/the-protobuf-project/protokit/buffers"
	"github.com/the-protobuf-project/protokit/factory"
)

// main reads a CodeGeneratorRequest on stdin and answers on stdout, as
// protoc-gen-buffers does, except that the answer is model.txt.
func main() {
	in, err := io.ReadAll(os.Stdin)
	if err != nil {
		fatal(err)
	}
	req := &pluginpb.CodeGeneratorRequest{}
	if err := proto.Unmarshal(in, req); err != nil {
		fatal(fmt.Errorf("parse CodeGeneratorRequest: %w", err))
	}
	protofile.SynthesizeGoPackages(req)

	// Parameters are accepted and ignored: the model does not depend on them.
	p, err := protogen.Options{ParamFunc: func(string, string) error { return nil }}.New(req)
	if err != nil {
		fatal(err)
	}
	// Exactly what the plugin declares: proto3 optional, and no editions.
	p.SupportedFeatures = uint64(pluginpb.CodeGeneratorResponse_FEATURE_PROTO3_OPTIONAL)
	if err := generate(p); err != nil {
		p.Error(err)
	}
	out, err := proto.Marshal(p.Response())
	if err != nil {
		fatal(err)
	}
	if _, err := os.Stdout.Write(out); err != nil {
		fatal(err)
	}
}

// generate builds the schema the way the plugin does and writes model.txt.
func generate(p *protogen.Plugin) error {
	// Ledger off (empty LockPath), no strict: the options of a bare run.
	src := protosource.New(buffers.Options{})
	model, err := src.Build(factory.Ctx{Plugin: p})
	if err != nil {
		return err
	}
	g := p.NewGeneratedFile("model.txt", "")
	dumpSchema(g, model.Schema)
	return nil
}

// fatal reports a failure before a response could be built.
func fatal(err error) {
	fmt.Fprintf(os.Stderr, "dumper: %v\n", err)
	os.Exit(1)
}
