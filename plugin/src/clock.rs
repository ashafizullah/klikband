// Sets the band's own clock from the phone. AstroBox's "Sync Data" sends the
// time zone in a form the Smart Band 9 misreads, which leaves the band 30
// minutes slow in UTC+7 and 30 minutes fast in UTC+9 (AstroBox-NG issue #32).
// The band reads the offset as a zigzag number (protobuf sint32) of quarter
// hours, and takes the zone it shows from the zone's name.
use astrobox_ng_wit::astrobox::psys_host;

use crate::prayer;

const SYSTEM: u64 = 2;
const SET_SYSTEM_TIME: u64 = 3;

// Zones without daylight saving for the offsets that are not whole hours. The
// band keeps its old zone when the name is empty, and shows UTC for a name it
// does not know.
const PART_HOUR_ZONES: [(i32, &str); 8] = [
    (-570, "Pacific/Marquesas"),
    (210, "Asia/Tehran"),
    (270, "Asia/Kabul"),
    (330, "Asia/Kolkata"),
    (345, "Asia/Kathmandu"),
    (390, "Asia/Yangon"),
    (525, "Australia/Eucla"),
    (570, "Australia/Darwin"),
];

// Etc zones are named the other way round: Etc/GMT-7 is UTC+7
pub fn zone_name(minutes: i32) -> Option<String> {
    if minutes % 60 == 0 && (-720..=840).contains(&minutes) {
        let hours = minutes / 60;
        return Some(if hours == 0 { "Etc/UTC".into() } else { format!("Etc/GMT{:+}", -hours) });
    }
    PART_HOUR_ZONES.iter().find(|(offset, _)| *offset == minutes).map(|(_, name)| name.to_string())
}

fn varint(out: &mut Vec<u8>, mut n: u64) {
    while n >= 0x80 {
        out.push(n as u8 | 0x80);
        n >>= 7;
    }
    out.push(n as u8);
}

fn number(out: &mut Vec<u8>, field: u64, n: u64) {
    varint(out, field << 3);
    varint(out, n);
}

fn bytes(out: &mut Vec<u8>, field: u64, data: &[u8]) {
    varint(out, field << 3 | 2);
    varint(out, data.len() as u64);
    out.extend_from_slice(data);
}

fn zigzag(n: i32) -> u64 {
    ((n << 1) ^ (n >> 31)) as u32 as u64
}

// The WearPacket that sets the clock. The band goes back to 24-hour time when
// the choice is left out.
fn packet(unix_ms: u64, minutes: i32, zone: &str, twelve: bool) -> Vec<u8> {
    let local = unix_ms as i64 + minutes as i64 * 60_000;
    let (days, ms) = (local.div_euclid(86_400_000), local.rem_euclid(86_400_000) as u64);
    let (year, month, day) = prayer::civil_date(days);

    let mut date = Vec::new();
    number(&mut date, 1, year as u64);
    number(&mut date, 2, month as u64);
    number(&mut date, 3, day as u64);
    let mut time = Vec::new();
    number(&mut time, 1, ms / 3_600_000);
    number(&mut time, 2, ms / 60_000 % 60);
    number(&mut time, 3, ms / 1000 % 60);
    number(&mut time, 4, ms % 1000);
    let mut time_zone = Vec::new();
    number(&mut time_zone, 1, zigzag(minutes / 15));
    number(&mut time_zone, 2, 0);
    bytes(&mut time_zone, 3, zone.as_bytes());
    bytes(&mut time_zone, 4, b"");

    let mut system_time = Vec::new();
    bytes(&mut system_time, 1, &date);
    bytes(&mut system_time, 2, &time);
    bytes(&mut system_time, 3, &time_zone);
    number(&mut system_time, 4, twelve as u64);
    let mut system = Vec::new();
    bytes(&mut system, 4, &system_time);
    let mut packet = Vec::new();
    number(&mut packet, 1, SYSTEM);
    number(&mut packet, 2, SET_SYSTEM_TIME);
    bytes(&mut packet, 4, &system);
    packet
}

// Minutes the phone's clock is ahead of UTC
pub async fn phone_offset() -> i32 {
    psys_host::os::timezone_offset_minutes().await
}

// How many connected bands were sent the time. The band does not confirm it.
pub async fn set(now_ms: impl Fn() -> u64, minutes: i32, zone: &str, twelve: bool) -> usize {
    let devices = psys_host::device::get_connected_device_list().await;
    for device in &devices {
        psys_host::transport::send(&device.addr, &packet(now_ms(), minutes, zone, twelve)).await;
    }
    devices.len()
}
