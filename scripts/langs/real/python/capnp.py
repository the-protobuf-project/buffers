"""Loads every emitted .capnp with pycapnp, then builds one Sensor and reads it back."""
import os
import sys

import capnp

root = sys.argv[1]
found = []
for base, _dirs, files in os.walk(root):
    for f in sorted(files):
        if f.endswith(".capnp"):
            found.append(os.path.join(base, f))
loaded = {}
for path in sorted(found):
    loaded[os.path.relpath(path, root)] = capnp.load(path, imports=[root] + [p for p in sys.path if p])
print("loaded %d schemas" % len(loaded))

m = loaded[os.path.join("sensors", "v1", "sensors.capnp")]
msg = m.Sensor.new_message()
msg.name = "robots/r1/sensors/s1"
msg.kind = "imu"
msg.rateHz = 12.5
data = msg.to_bytes()
with m.Sensor.from_bytes(data) as back:
    if back.name != "robots/r1/sensors/s1" or str(back.kind) != "imu" or back.rateHz != 12.5:
        sys.exit("fields differ: %r %r %r" % (back.name, back.kind, back.rateHz))
print("round trip ok")
