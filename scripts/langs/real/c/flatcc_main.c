/* Round trip of one Reading (a table root with a struct, a string and a union):
   build it with flatcc's builder, verify it, read the fields back. */
#include <stdio.h>
#include <string.h>

#include "sensors/v1/sensors_builder.h"
#include "sensors/v1/sensors_reader.h"
#include "sensors/v1/sensors_verifier.h"

int main(void) {
  flatcc_builder_t builder;
  buffers_wellknown_Timestamp_t when;
  sensors_v1_ReadingPayloadScalar_ref_t scalar;
  flatbuffers_string_ref_t name;
  size_t size = 0;
  void *buf;
  sensors_v1_Reading_table_t reading;
  sensors_v1_ReadingPayload_union_t payload;

  flatcc_builder_init(&builder);
  buffers_wellknown_Timestamp_assign(&when, 1700000000, 250);
  name = flatbuffers_string_create_str(&builder, "robots/r1/readings/7");
  scalar = sensors_v1_ReadingPayloadScalar_create(&builder, 2.5);
  if (!name || !scalar) return 1;
  if (!sensors_v1_Reading_create_as_root(&builder, name, &when, 42,
                                         sensors_v1_ReadingPayload_as_ReadingPayloadScalar(scalar))) return 2;
  buf = flatcc_builder_finalize_aligned_buffer(&builder, &size);
  if (!buf) return 3;
  if (sensors_v1_Reading_verify_as_root(buf, size)) return 4;
  reading = sensors_v1_Reading_as_root(buf);
  if (!reading) return 5;
  if (strcmp(sensors_v1_Reading_name(reading), "robots/r1/readings/7")) return 6;
  if (sensors_v1_Reading_sequence(reading) != 42) return 7;
  if (buffers_wellknown_Timestamp_seconds(sensors_v1_Reading_observe_time(reading)) != 1700000000) return 8;
  payload = sensors_v1_Reading_payload_union(reading);
  if (payload.type != sensors_v1_ReadingPayload_ReadingPayloadScalar) return 9;
  if (sensors_v1_ReadingPayloadScalar_value(payload.value) != 2.5) return 10;
  flatcc_builder_aligned_free(buf);
  flatcc_builder_clear(&builder);
  puts("reading round trip ok");
  return 0;
}
