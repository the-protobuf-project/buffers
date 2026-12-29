"""Answers calls to thermo.v1.ThermometerService over eRPC. See README.md.

    python3 server.py [PORT]
"""
import pathlib
import sys

# Where "buffers generate --config examples/erpc/buffers.yaml" writes the Python code.
sys.path.append(str(pathlib.Path(__file__).resolve().parent / "generated/_lang/python"))

import erpc
from services.services_thermo_v1_thermometer_service import common, interface, server

NOT_FOUND = 5


def thermometer(name, degrees, battery=None):
    """eRPC sends every field, so every field is set, also the optional one."""
    return common.thermo_v1_Thermometer(
        name=name,
        degrees_celsius=degrees,
        has_battery_percent=battery is not None,
        battery_percent=battery or 0,
    )


class Thermometers(interface.Ithermo_v1_ThermometerService):
    """The number a method returns is yours: 0 is success here."""

    known = [thermometer("thermometers/oven", 180.5), thermometer("thermometers/garden", -2.0, 81)]

    def thermo_v1_ThermometerService_GetThermometer(self, req, resp):
        for one in self.known:
            if one.name == req.name:
                resp.value = one
                return 0
        # A response is sent even when there is nothing to return.
        resp.value = thermometer("", 0.0)
        return NOT_FOUND

    def thermo_v1_ThermometerService_ListThermometers(self, req, resp):
        resp.value = common.thermo_v1_ListThermometersResponse(
            thermometers=self.known, next_page_token=""
        )
        return 0


port = int(sys.argv[1]) if len(sys.argv) > 1 else 40000
transport = erpc.transport.TCPTransport("127.0.0.1", port, True)
answers = erpc.simple_server.SimpleServer(transport, erpc.basic_codec.BasicCodec)
answers.add_service(server.thermo_v1_ThermometerServiceService(Thermometers()))
answers.run()
