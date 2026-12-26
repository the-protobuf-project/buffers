// Round trip of one Sensor: build it, verify it, read two fields back.
#include <cstdio>
#include <cstring>

#include "sensors/v1/sensors_generated.h"

int main() {
  flatbuffers::FlatBufferBuilder fbb;
  sensors::v1::Pose mount(sensors::v1::Vector3(1.5, 2.5, 3.5),
                          sensors::v1::Quaternion(0, 0, 0, 1));
  fbb.Finish(sensors::v1::CreateSensorDirect(
      fbb, "robots/r1/sensors/s1", sensors::v1::SensorKind_SENSOR_KIND_UNSPECIFIED,
      sensors::v1::HealthState_HEALTH_STATE_UNSPECIFIED, &mount, "1.2.3", 12.5f));
  flatbuffers::Verifier verifier(fbb.GetBufferPointer(), fbb.GetSize());
  if (!verifier.VerifyBuffer<sensors::v1::Sensor>(nullptr)) return 1;
  const sensors::v1::Sensor* s = flatbuffers::GetRoot<sensors::v1::Sensor>(fbb.GetBufferPointer());
  if (std::strcmp(s->name()->c_str(), "robots/r1/sensors/s1") != 0) return 2;
  if (s->rate_hz() != 12.5f) return 3;
  if (s->mount()->position().x() != 1.5) return 4;
  std::puts("sensor round trip ok");
  return 0;
}
