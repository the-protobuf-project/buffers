# eRPC example

A small service, with a server and a client that call each other over TCP with
[eRPC](https://github.com/EmbeddedRPC/erpc). On a device the transport would be UART, SPI
or shared memory, and the calls would be the same.

| File | What it is |
|---|---|
| [proto/thermo/v1/thermometer.proto](proto/thermo/v1/thermometer.proto) | the service, with `option (buffers.v1.service).erpc_id = 7;` |
| [buffers.yaml](buffers.yaml) | the config |
| [generated/erpc/services.erpc](generated/erpc/services.erpc) | what `buffers` writes for eRPC |
| [server.py](server.py), [client.py](client.py) | the two programs |

You need `buffers` and kiln, `erpcgen` on your `PATH` (from the
[releases of eRPC](https://github.com/EmbeddedRPC/erpc/releases)), and eRPC's Python
library, which is the directory `erpc_python` of its source. Run these from the root of
this repository:

1. Generate the client and the server, for C, Python and Java:

   ```sh
   buffers generate --config examples/erpc/buffers.yaml
   ```

2. Start the server:

   ```sh
   PYTHONPATH=path/to/erpc/erpc_python python3 examples/erpc/server.py
   ```

3. Run the client in another terminal:

   ```console
   $ PYTHONPATH=path/to/erpc/erpc_python python3 examples/erpc/client.py
   ListThermometers returned 0
     thermometers/oven: 180.5 degrees, no battery
     thermometers/garden: -2.0 degrees, battery 81%
   GetThermometer of one that does not exist returned 5
   ```

`crates/buffers/tests/cli_erpc_example.rs` runs these two programs against each other and
compares what they print with this page.
