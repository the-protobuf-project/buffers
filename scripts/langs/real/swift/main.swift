// Round trip of one Sensor: build it, read two fields and one nested field back.
import FlatBuffers
import Foundation
import Generated

var fbb = FlatBufferBuilder(initialSize: 256)
let name = fbb.create(string: "robots/r1/sensors/s1")
let mount = sensors_v1_Pose(
  position: sensors_v1_Vector3(x: 1.5, y: 2.5, z: 3.5),
  orientation: sensors_v1_Quaternion(x: 0, y: 0, z: 0, w: 1))
fbb.finish(offset: sensors_v1_Sensor.createSensor(&fbb, nameOffset: name, mount: mount, rateHz: 12.5))
var buf = ByteBuffer(bytes: fbb.sizedByteArray)
let sensor: sensors_v1_Sensor = getRoot(byteBuffer: &buf)
guard sensor.name == "robots/r1/sensors/s1", sensor.rateHz == 12.5, sensor.mount?.position.x == 1.5 else {
  print("round trip mismatch")
  exit(1)
}
print("sensor round trip ok")
