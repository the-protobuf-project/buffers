"""Imports every generated thrift module (the -remote script has no .py suffix and is skipped)."""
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
