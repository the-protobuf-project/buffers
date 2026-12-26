package main

import "github.com/the-protobuf-project/protokit/buffers"

// dumpMessage writes a message, its resource, held slots, fields, oneofs, then
// its nested messages and enums.
func dumpMessage(out func(*line), m *buffers.Message) {
	out(newLine("message").s("node", string(m.Node)).s("name", m.Name).s("package", m.Package).
		s("file", fileOf(m.File)).s("doc", m.Doc).s("layout", m.Layout.String()).
		n("capnp_id", m.CapnpID).s("ros_name", m.ROSName).l("targets", m.Targets).t("skip", m.Skip).
		t("original_order", m.OriginalOrder).t("fbs_root", m.FBSRoot).t("map_entry", m.IsMapEntry).
		s("wellknown", m.WellKnown.String()))
	if r := m.Resource; r != nil {
		out(newLine("resource").s("message", string(m.Node)).s("type", r.Type).l("patterns", r.Patterns).
			s("singular", r.Singular).s("plural", r.Plural).s("name_field", r.NameField))
	}
	for _, s := range m.Reserved {
		out(newLine("reserved").s("message", string(m.Node)).n("ordinal", s.Ordinal).n("number", s.Number))
	}
	for _, f := range m.Fields {
		dumpField(out, "field", string(m.Node), f)
	}
	for _, o := range m.Oneofs {
		dumpOneof(out, o)
	}
	for _, n := range m.Nested {
		dumpMessage(out, n)
	}
	for _, e := range m.Enums {
		dumpEnum(out, e)
	}
}

// fileOf names the file a node points at, or "" for none.
func fileOf(f *buffers.File) string {
	if f == nil {
		return ""
	}
	return f.Path
}

// dumpField writes one field; kind is "field", "map-key" or "map-value".
func dumpField(out func(*line), kind, owner string, f *buffers.Field) {
	oneof := ""
	if f.Oneof != nil {
		oneof = string(f.Oneof.Node)
	}
	out(newLine(kind).s("owner", owner).s("node", string(f.Node)).n("number", f.Number).n("ordinal", f.Ordinal).
		s("ordinal_source", f.OrdinalSource.String()).s("name", f.Name).s("doc", f.Doc).
		s("kind", f.Kind.String()).s("message", f.Message).s("enum", f.Enum).s("wellknown", f.WellKnown.String()).
		t("repeated", f.Repeated).t("optional", f.Optional).s("oneof", oneof).
		l("behavior", names(f.Behavior)).s("ref_type", f.RefType).t("ref_child", f.RefChild).s("format", f.Format).
		t("skip", f.Skip).t("key", f.Key).t("shared", f.Shared).n("max_len", f.MaxLen).n("fixed_len", f.FixedLen).
		s("ros_default", f.ROSDefault).s("capnp_group", f.CapnpGroup).l("targets", f.Targets).
		t("map_key_set", f.MapKey != nil).t("map_value_set", f.MapValue != nil))
	if f.MapKey != nil {
		dumpField(out, "map-key", string(f.Node), f.MapKey)
	}
	if f.MapValue != nil {
		dumpField(out, "map-value", string(f.Node), f.MapValue)
	}
}

// dumpOneof writes a oneof and its arms by field node.
func dumpOneof(out func(*line), o *buffers.Oneof) {
	arms := make([]string, len(o.Fields))
	for i, f := range o.Fields {
		arms[i] = string(f.Node)
	}
	out(newLine("oneof").s("node", string(o.Node)).s("name", o.Name).s("doc", o.Doc).
		s("parent", string(o.Parent.Node)).s("union_name", o.UnionName).t("skip", o.Skip).l("arms", arms))
}
