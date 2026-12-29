"""Answers Main.java, and checks what it sends: mirror.py RUNTIME GENERATED PORT."""
import os
import sys
import traceback

sys.path[:0] = [sys.argv[1], sys.argv[2]]

import erpc
from services.services_p_v1_mirror_service import interface, server


class Mirror(interface.Ip_v1_MirrorService):
    def p_v1_MirrorService_Mirror(self, req, resp):
        try:
            self.check(req)
        except BaseException:
            # eRPC would print it and leave the caller waiting.
            traceback.print_exc()
            os._exit(1)
        resp.value = req
        return 42

    def check(self, req):
        assert (req.long_one, req.unsigned_one, req.real, req.yes) == (-(1 << 40), 4000000000, 1.5, True)
        assert (req.has_maybe, req.maybe, req.has_absent) == (True, "set", False)
        assert (bytes(req.raw), req.color) == (b"\x00\xff", 4)
        assert ([p.name for p in req.parts], req.three) == (["part", "part"], [1, -2, 3])
        assert (req.counts[0].key, req.has_number, req.maybe_part, req.class_) == ("k", True, [], 15)


transport = erpc.transport.TCPTransport("127.0.0.1", int(sys.argv[3]), True)
s = erpc.simple_server.SimpleServer(transport, erpc.basic_codec.BasicCodec)
s.add_service(server.p_v1_MirrorServiceService(Mirror()))
s.run()
