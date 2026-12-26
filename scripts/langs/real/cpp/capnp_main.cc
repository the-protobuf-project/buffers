// Round trip of one Vector3: build a message, serialise it, read two fields back.
#include <capnp/message.h>
#include <capnp/serialize.h>
#include <kj/array.h>
#include <cstdio>

#include "sensors/v1/geometry.capnp.h"

int main() {
  capnp::MallocMessageBuilder out;
  auto v = out.initRoot<sensors::v1::Vector3>();
  v.setX(1.5);
  v.setZ(3.5);
  kj::Array<capnp::word> words = capnp::messageToFlatArray(out);
  capnp::FlatArrayMessageReader in(words.asPtr());
  auto r = in.getRoot<sensors::v1::Vector3>();
  if (r.getX() != 1.5 || r.getZ() != 3.5) return 1;
  std::puts("vector3 round trip ok");
  return 0;
}
