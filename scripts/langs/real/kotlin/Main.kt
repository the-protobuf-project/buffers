// Round trip of one Sensor: build it, read two fields and one nested field back.
import com.google.flatbuffers.FlatBufferBuilder
import sensors.v1.Pose
import sensors.v1.Sensor
import kotlin.system.exitProcess

fun main() {
    val b = FlatBufferBuilder(256)
    val name = b.createString("robots/r1/sensors/s1")
    Sensor.startSensor(b)
    Sensor.addName(b, name)
    Sensor.addRateHz(b, 12.5f)
    Sensor.addMount(b, Pose.createPose(b, 1.5, 2.5, 3.5, 0.0, 0.0, 0.0, 1.0))
    b.finish(Sensor.endSensor(b))
    val s = Sensor.getRootAsSensor(b.dataBuffer())
    if (s.name != "robots/r1/sensors/s1") exitProcess(2)
    if (s.rateHz != 12.5f) exitProcess(3)
    if (s.mount?.position?.x != 1.5) exitProcess(4)
    println("sensor round trip ok")
}
