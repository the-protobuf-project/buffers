/* Decodes a probe.bounds.v1.Bounded from stdin with the code nanopb generated,
 * checks what the bounds gave the struct, and writes the message back to stdout.
 * Exits 3, with nanopb's reason on stderr, when the message does not decode. */
#include <pb_decode.h>
#include <pb_encode.h>
#include <stdio.h>
#include <string.h>

#include "probe/bounds/v1/bounds.pb.h"

typedef probe_bounds_v1_Bounded Bounded;
typedef probe_bounds_v1_Loose Loose;
typedef probe_bounds_v1_Tree Tree;

#define SIZE(type, field) sizeof(((type *)0)->field)
#define COUNT(type, field) (SIZE(type, field) / sizeof(((type *)0)->field[0]))

_Static_assert(SIZE(Bounded, name) == 32 + 1, "max_len on a string leaves the NUL out");
_Static_assert(SIZE(Bounded, code) == 4 + 1, "fixed_len on a string leaves the NUL out");
_Static_assert(SIZE(Bounded, blob.bytes) == 16, "max_len on bytes");
_Static_assert(SIZE(Bounded, digest) == 32, "fixed_len on bytes has no size member");
_Static_assert(COUNT(Bounded, samples) == 10, "max_len on a list");
_Static_assert(COUNT(Bounded, axes) == 3, "fixed_len on a list");
_Static_assert(COUNT(Bounded, modes) == 2, "max_len on a list of enums");
_Static_assert(COUNT(Bounded, points) == 5, "max_len on a list of messages");
_Static_assert(COUNT(Bounded, by_id) == 6, "max_len on a map");
_Static_assert(SIZE(Bounded, note) == 20 + 1, "max_len on an optional string");
_Static_assert(SIZE(Bounded, body.text) == 12 + 1, "max_len in a oneof");
_Static_assert(SIZE(Bounded, unit.symbol) == 8 + 1, "max_len in another file");
_Static_assert(sizeof(probe_bounds_v1_Parts) == sizeof(int32_t), "skipped fields are gone");

/* Every one of these is a callback; another type would not compile. */
static void callbacks(Loose *l, Tree *t) {
  pb_callback_t *all[] = {&l->name,          &l->blob,           &l->samples, &l->tags,
                          &l->labels,        &l->keys,           &l->totals,  &l->counts[3].key,
                          &l->names[3].value, &l->body.inner.free, &t->left,    &t->rest};
  int32_t *plain = &t->value;
  (void)all;
  (void)plain;
}

int main(void) {
  static uint8_t in[4096], out[probe_bounds_v1_Bounded_size];
  static Loose loose;
  static Tree tree;
  static Bounded m = probe_bounds_v1_Bounded_init_zero;
  size_t n = fread(in, 1, sizeof in, stdin);
  callbacks(&loose, &tree);

  pb_istream_t from = pb_istream_from_buffer(in, n);
  if (!pb_decode(&from, probe_bounds_v1_Bounded_fields, &m)) {
    fprintf(stderr, "%s\n", PB_GET_ERROR(&from));
    return 3;
  }
  if (n > 0 && m.name[0] != '\0' &&
      (strlen(m.name) != 32 || m.blob.size != 16 || m.digest[31] != '5' || m.samples_count != 10 ||
       m.samples[9] != -10 || m.axes[2] != 2.5f || m.modes_count != 2 || m.points_count != 5 ||
       m.points[4].y != 9 || m.by_id_count != 2 || m.by_id[1].value.x != 4 || !m.has_note ||
       m.mode != probe_bounds_v1_Mode_MODE_FAST || !m.has_origin || m.seen_at.nanos != 5 ||
       m.retries.value != 7 || strcmp(m.unit.symbol, "kilogram") != 0 || m.level != 1000 ||
       m.which_body != probe_bounds_v1_Bounded_text_tag || strcmp(m.body.text, "twelve bytes") != 0)) {
    fprintf(stderr, "a field has another value\n");
    return 4;
  }

  pb_ostream_t to = pb_ostream_from_buffer(out, sizeof out);
  if (!pb_encode(&to, probe_bounds_v1_Bounded_fields, &m)) {
    fprintf(stderr, "%s\n", PB_GET_ERROR(&to));
    return 5;
  }
  return fwrite(out, 1, to.bytes_written, stdout) == to.bytes_written ? 0 : 6;
}
