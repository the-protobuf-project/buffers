"""Imports every generated flatbuffers module, then builds one Sensor and reads it back."""
import importlib
import os
import sys

root = sys.argv[1]
names = []
for base, _dirs, files in os.walk(root):
    for f in sorted(files):
        if f.endswith(".py") and f != "__init__.py":
            rel = os.path.relpath(os.path.join(base, f[:-3]), root)
            names.append(rel.replace(os.sep, "."))
for n in sorted(names):
    importlib.import_module(n)
print("imported %d modules" % len(names))

import flatbuffers  # noqa: E402

sensor = importlib.import_module("sensors.v1.Sensor")
b = flatbuffers.Builder(0)
name = b.CreateString("robots/r1/sensors/s1")
sensor.SensorStart(b)
sensor.SensorAddName(b, name)
sensor.SensorAddKind(b, 3)
sensor.SensorAddRateHz(b, 12.5)
b.Finish(sensor.SensorEnd(b))
s = sensor.Sensor.GetRootAs(b.Output(), 0)
if s.Name() != b"robots/r1/sensors/s1" or s.Kind() != 3 or s.RateHz() != 12.5:
    sys.exit("fields differ: %r %r %r" % (s.Name(), s.Kind(), s.RateHz()))
print("round trip ok")
