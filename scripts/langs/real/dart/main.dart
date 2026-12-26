// Round trip of one Reading: a table that holds a table of another directory
// (buffers/wellknown.fbs) and a union whose arm holds a struct of another file.
import 'dart:io';

import 'package:real_runtime/buffers/wellknown_buffers.wellknown_generated.dart'
    as wk;
import 'package:real_runtime/sensors/v1/geometry_sensors.v1_generated.dart';
import 'package:real_runtime/sensors/v1/sensors_sensors.v1_generated.dart';

void main() {
  final bytes = ReadingObjectBuilder(
    name: 'robots/r1/sensors/s1/readings/7',
    observeTime: wk.TimestampObjectBuilder(seconds: 1700000000, nanos: 5),
    sequence: 7,
    payloadType: ReadingPayloadTypeId.ReadingPayloadVector,
    payload: ReadingPayloadVectorObjectBuilder(
      value: Vector3ObjectBuilder(x: 1.5, y: 2.5, z: 3.5),
    ),
  ).toBytes();
  final back = Reading(bytes);
  final payload = back.payload;
  if (back.name != 'robots/r1/sensors/s1/readings/7' ||
      back.sequence != 7 ||
      back.observeTime?.seconds != 1700000000 ||
      payload is! ReadingPayloadVector ||
      payload.value?.z != 3.5) {
    stderr.writeln('round trip mismatch: $back');
    exit(1);
  }
  print('reading round trip ok');
}
