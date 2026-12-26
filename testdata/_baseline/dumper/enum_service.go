package main

import "github.com/the-protobuf-project/protokit/buffers"

// dumpEnum writes an enum and its values.
func dumpEnum(out func(*line), e *buffers.Enum) {
	out(newLine("enum").s("node", string(e.Node)).s("name", e.Name).s("package", e.Package).
		s("file", fileOf(e.File)).s("doc", e.Doc).s("underlying", widthName(uint8(e.Underlying))).
		n("underlying_code", uint8(e.Underlying)).t("bit_flags", e.BitFlags).t("skip", e.Skip))
	for _, v := range e.Values {
		out(newLine("value").s("enum", string(e.Node)).s("node", string(v.Node)).s("name", v.Name).
			n("number", v.Number).n("ordinal", v.Ordinal).s("ordinal_source", v.OrdinalSource.String()).
			s("doc", v.Doc).t("skip", v.Skip))
	}
}

// dumpService writes a service and its methods.
func dumpService(out func(*line), s *buffers.Service) {
	out(newLine("service").s("node", string(s.Node)).s("name", s.Name).s("package", s.Package).
		s("file", fileOf(s.File)).s("doc", s.Doc).t("capnp_interface", s.CapnpInterface).
		n("capnp_id", s.CapnpID).t("ros_service", s.ROSService).l("targets", s.Targets).t("skip", s.Skip))
	for _, m := range s.Methods {
		in, outp := "", ""
		if m.Input != nil {
			in = string(m.Input.Node)
		}
		if m.Output != nil {
			outp = string(m.Output.Node)
		}
		out(newLine("method").s("service", string(s.Node)).s("node", string(m.Node)).s("name", m.Name).
			s("doc", m.Doc).s("input", in).s("output", outp).t("client_stream", m.ClientStream).
			t("server_stream", m.ServerStream).s("transport", m.Transport.String()).s("topic", m.Topic).
			s("ros_name", m.ROSName).n("ordinal", m.Ordinal).s("ordinal_source", m.OrdinalSource.String()).
			s("pattern", m.Pattern).l("targets", m.Targets).t("skip", m.Skip))
	}
}
