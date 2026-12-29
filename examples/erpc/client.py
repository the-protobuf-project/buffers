"""Calls thermo.v1.ThermometerService over eRPC. Start server.py first. See README.md.

    python3 client.py [PORT]
"""
import pathlib
import sys

# Where "buffers generate --config examples/erpc/buffers.yaml" writes the Python code.
sys.path.append(str(pathlib.Path(__file__).resolve().parent / "generated/_lang/python"))

import erpc
from services.services_thermo_v1_thermometer_service import client, common

port = int(sys.argv[1]) if len(sys.argv) > 1 else 40000
try:
    transport = erpc.transport.TCPTransport("127.0.0.1", port, False)
except ConnectionRefusedError:
    print(f"nobody listens on port {port}: start server.py first", file=sys.stderr)
    sys.exit(9)
manager = erpc.client.ClientManager(transport, erpc.basic_codec.BasicCodec)
service = client.thermo_v1_ThermometerServiceClient(manager)

# A call returns the server's number, and fills the reference with the response.
resp = erpc.Reference()
request = common.thermo_v1_ListThermometersRequest(page_size=10, page_token="")
status = service.thermo_v1_ThermometerService_ListThermometers(request, resp)
print(f"ListThermometers returned {status}")
for one in resp.value.thermometers:
    battery = f"battery {one.battery_percent}%" if one.has_battery_percent else "no battery"
    print(f"  {one.name}: {one.degrees_celsius} degrees, {battery}")

request = common.thermo_v1_GetThermometerRequest(name="thermometers/none")
status = service.thermo_v1_ThermometerService_GetThermometer(request, resp)
print(f"GetThermometer of one that does not exist returned {status}")
