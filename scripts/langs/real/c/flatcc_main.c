/* Round trip of one Vector3 (a struct root): build it, read two fields back. */
#include <stdio.h>

#include "geometry_builder.h"

int main(void) {
  flatcc_builder_t builder;
  sensors_v1_Vector3_t wire, native;
  size_t size = 0;
  void *buf;
  const sensors_v1_Vector3_t *root;
  flatcc_builder_ref_t ref;

  flatcc_builder_init(&builder);
  sensors_v1_Vector3_assign_to_pe(&wire, 1.5, 2.5, 3.5);
  if (flatcc_builder_start_buffer(&builder, 0, 0, 0)) return 1;
  ref = flatcc_builder_create_struct(&builder, &wire, sizeof(wire), 8);
  if (!ref || !flatcc_builder_end_buffer(&builder, ref)) return 2;
  buf = flatcc_builder_finalize_aligned_buffer(&builder, &size);
  if (!buf) return 3;
  root = (const sensors_v1_Vector3_t *)((const char *)buf + __flatbuffers_uoffset_read_from_pe(buf));
  sensors_v1_Vector3_copy_from_pe(&native, root);
  if (native.x != 1.5 || native.z != 3.5) return 4;
  flatcc_builder_aligned_free(buf);
  flatcc_builder_clear(&builder);
  puts("vector3 round trip ok");
  return 0;
}
