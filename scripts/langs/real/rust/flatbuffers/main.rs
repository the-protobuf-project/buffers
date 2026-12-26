// Builds one Sensor, serialises it and reads two fields back.
use realcheck::enums_generated::sensors::v_1::SensorKind;
use realcheck::sensors_generated::sensors::v_1::{Sensor, SensorArgs};

fn main() {
    let mut fbb = flatbuffers::FlatBufferBuilder::new();
    let name = fbb.create_string("robots/r1/sensors/s1");
    let sensor = Sensor::create(
        &mut fbb,
        &SensorArgs {
            name: Some(name),
            kind: SensorKind::SENSOR_KIND_IMU,
            rate_hz: 12.5,
            ..Default::default()
        },
    );
    fbb.finish(sensor, None);
    let back = match flatbuffers::root::<Sensor>(fbb.finished_data()) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("decode failed: {e}");
            std::process::exit(1);
        }
    };
    if back.name() == Some("robots/r1/sensors/s1")
        && back.rate_hz() == 12.5
        && back.kind() == SensorKind::SENSOR_KIND_IMU
    {
        println!("round trip ok");
    } else {
        eprintln!("fields differ: {:?} {}", back.name(), back.rate_hz());
        std::process::exit(1);
    }
}
