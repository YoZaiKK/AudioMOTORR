#![allow(dead_code)]
pub fn vlq(mut value: u32) -> Vec<u8> {
    let mut bytes = vec![(value & 127) as u8];
    while {
        value >>= 7;
        value != 0
    } {
        bytes.push((value & 127) as u8 | 128);
    }
    bytes.reverse();
    bytes
}
pub fn event(track: &mut Vec<u8>, delta: u32, data: &[u8]) {
    track.extend(vlq(delta));
    track.extend(data);
}
pub fn smf(format: u16, ppqn: u16, tracks: &[Vec<u8>]) -> Vec<u8> {
    let mut bytes = b"MThd\0\0\0\x06".to_vec();
    bytes.extend(format.to_be_bytes());
    bytes.extend((tracks.len() as u16).to_be_bytes());
    bytes.extend(ppqn.to_be_bytes());
    for t in tracks {
        bytes.extend(b"MTrk");
        bytes.extend((t.len() as u32).to_be_bytes());
        bytes.extend(t);
    }
    bytes
}
pub fn end(t: &mut Vec<u8>, delta: u32) {
    event(t, delta, &[0xff, 0x2f, 0]);
}
pub fn demo() -> Vec<u8> {
    let mut tempo = vec![
        0, 0xff, 0x51, 3, 7, 0xa1, 0x20, 0, 0xff, 0x58, 4, 4, 2, 24, 8,
    ];
    end(&mut tempo, 1920);
    let mut tracks = vec![tempo];
    for row in 0..4_u8 {
        let mut t = Vec::new();
        for i in 0..3_u8 {
            event(
                &mut t,
                if i == 0 { 0 } else { 240 },
                &[0x90 | row, 60 + row * 3 + i, 100 - i * 10],
            );
            event(&mut t, 240, &[0x80 | row, 60 + row * 3 + i, 0]);
        }
        end(&mut t, 720);
        tracks.push(t);
    }
    smf(1, 480, &tracks)
}
