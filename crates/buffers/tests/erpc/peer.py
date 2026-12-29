"""The Python side of the eRPC tests, over TCP.

    peer.py RUNTIME GENERATED PORT serve    answers client.c, and checks what it sends
    peer.py RUNTIME GENERATED PORT call     calls server.c, and checks what it answers

Exit status 9: nobody listens yet.
"""
import os
import sys
import traceback

sys.path[:0] = [sys.argv[1], sys.argv[2]]

import erpc
from services.services_probe_calls_v1_echo_service import client, common, interface, server
from services.services_probe_calls_v1_math_service import client as math_client
from services.services_probe_calls_v1_math_service import interface as math_interface
from services.services_probe_calls_v1_math_service import server as math_server

Nested = common.probe_calls_v1_Everything_Nested
Case = common.probe_calls_v1_Everything_payload_case
BYTES = b"\x00\x01\x02\xff"


def full():
    """What client.c calls fill()."""
    e = common.probe_calls_v1_Everything()
    e.a_double, e.a_float, e.an_int32, e.a_sint64 = 1.5, -2.25, -3, -(1 << 40)
    e.a_fixed32, e.a_bool, e.a_string, e.some_bytes = 4000000000, True, "text", BYTES
    e.mode, e.nested = -3, Nested("a", 1)
    e.has_maybe_int_, e.maybe_int = True, 0
    e.has_maybe_string, e.maybe_string, e.has_maybe_bytes, e.maybe_bytes = True, "set", True, BYTES
    e.has_maybe_mode, e.maybe_mode, e.maybe_nested = True, 1, [Nested("maybe", 16)]
    e.has_maybe_nothing = True
    e.ints, e.strings, e.blobs, e.modes = [1, -2, 3], ["one", ""], [BYTES], [1, -3]
    e.nesteds = [Nested("a", 1), Nested("", 0)]
    e.three_ints, e.two_nesteds = [1, -2, 3], [Nested("a", 1), Nested("", 0)]
    e.counts = [common.probe_calls_v1_Everything_counts_entry("k", 9)]
    e.by_id = [common.probe_calls_v1_Everything_by_id_entry(5, Nested("maybe", 16))]
    e.payload_case, e.payload = Case.probe_calls_v1_Everything_payload_case_item, e.payload_union()
    e.payload.item = Nested("maybe", 16)
    e.point = common.probe_shared_v1_Point(7, 0, True, "here")
    e.time = common.google_protobuf_Timestamp(1700000000, 5)
    e.class_, e.has_maybe_int, e.last = 34, 35, 37
    return e


def unset():
    """Nothing set, as client.c has it in unset()."""
    e = common.probe_calls_v1_Everything()
    e.a_double = e.a_float = 0.0
    e.an_int32 = e.a_sint64 = e.a_fixed32 = e.mode = e.maybe_int = e.maybe_mode = 0
    e.a_bool = e.has_maybe_int_ = e.has_maybe_mode = e.has_maybe_nothing = False
    e.has_maybe_string = e.has_maybe_bytes = False
    e.a_string, e.some_bytes, e.maybe_string, e.maybe_bytes = "", b"", "", b""
    e.maybe_nested, e.ints, e.strings, e.blobs = [], [], [], []
    e.modes, e.nesteds, e.counts, e.by_id = [], [], [], []
    e.nested, e.two_nesteds, e.three_ints = Nested("", 0), [Nested("", 0)] * 2, [0] * 3
    e.payload_case, e.payload = 0, e.payload_union()
    e.point = common.probe_shared_v1_Point(0, 0, False, "")
    e.time = common.google_protobuf_Timestamp(0, 0)
    e.class_ = e.has_maybe_int = e.last = 0
    return e


def plain(v):
    """The value as dictionaries and lists, which compare by what they hold."""
    if isinstance(v, (list, tuple)):
        return [plain(x) for x in v]
    if type(v).__module__.startswith("services."):
        return {k: plain(x) for k, x in vars(v).items()}
    return v


def same(got, want):
    got, want = plain(got), plain(want)
    if got != want:
        sys.exit("\n".join(f"{k}: {got[k]!r}, not {want[k]!r}" for k in want if got[k] != want[k]))


def loud(handler):
    """Ends the program when a handler fails: eRPC would print it and leave the caller waiting."""

    def run(*args):
        try:
            return handler(*args)
        except BaseException:
            traceback.print_exc()
            os._exit(1)

    return run


class Echo(interface.Iprobe_calls_v1_EchoService):
    wanted = [full(), unset()]

    @loud
    def probe_calls_v1_EchoService_Echo(self, req, resp):
        same(req.everything, self.wanted.pop(0))
        resp.value = common.probe_calls_v1_EchoResponse(req.everything)
        return 42

    def probe_calls_v1_EchoService_Reset(self):
        return 43

    def probe_calls_v1_EchoService_Locate(self, resp):
        resp.value = common.probe_shared_v1_Point(-5, 6, False, "")
        return 0


class Math(math_interface.Iprobe_calls_v1_MathService):
    def probe_calls_v1_MathService_Mirror(self, req, resp):
        resp.value = req
        return 44


def serve(port):
    transport = erpc.transport.TCPTransport("127.0.0.1", port, True)
    s = erpc.simple_server.SimpleServer(transport, erpc.basic_codec.BasicCodec)
    s.add_service(server.probe_calls_v1_EchoServiceService(Echo()))
    s.add_service(math_server.probe_calls_v1_MathServiceService(Math()))
    s.run()


def call(port):
    try:
        transport = erpc.transport.TCPTransport("127.0.0.1", port, False)
    except ConnectionRefusedError:
        sys.exit(9)
    manager = erpc.client.ClientManager(transport, erpc.basic_codec.BasicCodec)
    echo = client.probe_calls_v1_EchoServiceClient(manager)
    for e in full(), unset():
        resp = erpc.Reference()
        request = common.probe_calls_v1_EchoRequest(e)
        assert echo.probe_calls_v1_EchoService_Echo(request, resp) == 42
        same(resp.value.everything, e)
    assert echo.probe_calls_v1_EchoService_Reset() == 43
    resp = erpc.Reference()
    assert echo.probe_calls_v1_EchoService_Locate(resp) == 0
    same(resp.value, common.probe_shared_v1_Point(-5, 6, False, ""))
    point = common.probe_shared_v1_Point(1, -2, True, "p")
    mirror = math_client.probe_calls_v1_MathServiceClient(manager)
    assert mirror.probe_calls_v1_MathService_Mirror(point, resp) == 44
    same(resp.value, point)


{"serve": serve, "call": call}[sys.argv[4]](int(sys.argv[3]))
