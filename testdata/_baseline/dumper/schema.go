package main

import (
	"sort"
	"strings"

	"google.golang.org/protobuf/compiler/protogen"

	"github.com/the-protobuf-project/protokit/buffers"
)

// dumpSchema writes the whole schema: files in Schema order, the imported-type
// index, the recorded ledger and the diagnostics.
func dumpSchema(g *protogen.GeneratedFile, s *buffers.Schema) {
	out := func(l *line) { g.P(l.String()) }
	for _, f := range s.Files {
		dumpFile(out, f)
	}
	dumpIndex(out, s)
	dumpLock(out, s.Lock)
	for i, d := range s.Diags {
		out(newLine("diag").n("index", i).s("rule", string(d.Rule)).s("node", string(d.Node)).
			s("message", d.Message).s("hint", d.Hint))
	}
}

// dumpFile writes a file line, its computed imports, and its types.
func dumpFile(out func(*line), f *buffers.File) {
	out(newLine("file").s("path", f.Path).s("package", f.Package).s("doc", f.Doc).
		s("namespace", f.Namespace).s("ros_package", f.ROSPackage).s("jvm_package", f.JVMPackage).
		s("go_import", f.GoImport).s("go_package", f.GoPackage).n("capnp_id", f.CapnpID).
		s("identifier", f.Identifier).s("extension", f.Extension).l("includes", f.Includes).
		t("generate", f.Generate))
	for i, imp := range f.Imports {
		out(newLine("import").s("file", f.Path).n("index", i).s("path", imp))
	}
	for _, m := range f.Messages {
		dumpMessage(out, m)
	}
	for _, e := range f.Enums {
		dumpEnum(out, e)
	}
	for _, sv := range f.Services {
		dumpService(out, sv)
	}
}

// dumpIndex writes the messages and enums the schema indexes that no generated
// file declares (imported types), sorted by node, so references can be compared.
func dumpIndex(out func(*line), s *buffers.Schema) {
	own := map[buffers.NodeID]bool{}
	var mark func(m *buffers.Message)
	mark = func(m *buffers.Message) {
		own[m.Node] = true
		for _, n := range m.Nested {
			mark(n)
		}
		for _, e := range m.Enums {
			own[e.Node] = true
		}
	}
	for _, f := range s.Files {
		for _, m := range f.Messages {
			mark(m)
		}
		for _, e := range f.Enums {
			own[e.Node] = true
		}
	}
	var ms, es []string
	for n := range s.Messages {
		if !own[n] {
			ms = append(ms, string(n))
		}
	}
	for n := range s.Enums {
		if !own[n] {
			es = append(es, string(n))
		}
	}
	sort.Strings(ms)
	sort.Strings(es)
	for _, n := range ms {
		m := s.Messages[buffers.NodeID(n)]
		out(newLine("imported-message").s("node", n).s("file", m.File.Path).s("layout", m.Layout.String()).
			t("map_entry", m.IsMapEntry).s("wellknown", m.WellKnown.String()).n("fields", len(m.Fields)))
	}
	for _, n := range es {
		e := s.Enums[buffers.NodeID(n)]
		out(newLine("imported-enum").s("node", n).s("file", e.File.Path).n("values", len(e.Values)))
	}
}

// dumpLock writes the ledger this build recorded (what it assigned).
func dumpLock(out func(*line), l *buffers.Lock) {
	if l == nil {
		out(newLine("lock").s("state", "nil"))
		return
	}
	out(newLine("lock").n("version", l.Version))
	for _, m := range l.Messages {
		for _, e := range m.Fields {
			out(newLine("lock-field").s("message", string(m.Node)).n("number", e.Number).n("ordinal", e.Ordinal).s("name", e.Name))
		}
	}
	for _, en := range l.Enums {
		for _, e := range en.Values {
			out(newLine("lock-value").s("enum", string(en.Node)).n("number", e.Number).n("ordinal", e.Ordinal).s("name", e.Name))
		}
	}
	for _, sv := range l.Services {
		for _, e := range sv.Methods {
			out(newLine("lock-method").s("service", string(sv.Node)).s("name", e.Name).n("ordinal", e.Ordinal))
		}
	}
}

// names returns the strings of a slice of any Stringer-like values.
func names[T interface{ String() string }](v []T) []string {
	out := make([]string, len(v))
	for i, x := range v {
		out[i] = x.String()
	}
	return out
}

// unused keeps strings imported for helpers added next to it.
var _ = strings.TrimSpace
