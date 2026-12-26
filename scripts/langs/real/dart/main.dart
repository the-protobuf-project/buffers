// Round trip of one Vector3: write it as a struct root, read two fields back.
// Only geometry is used: sensors.fbs output does not analyze (see dart.sh).
import 'dart:io';

import 'package:flat_buffers/flat_buffers.dart' as fb;
import 'package:real_runtime/sensors/v1/geometry_sensors.v1_generated.dart';

void main() {
  final builder = fb.Builder(initialSize: 64);
  final offset = Vector3Builder(builder).finish(1.5, 2.5, 3.5);
  builder.finish(offset);
  final ctx = fb.BufferContext.fromBytes(builder.buffer);
  final v = Vector3.reader.read(ctx, ctx.derefObject(0));
  if (v.x != 1.5 || v.z != 3.5) {
    stderr.writeln('round trip mismatch: ${v.x} ${v.z}');
    exit(1);
  }
  print('vector3 round trip ok');
}
