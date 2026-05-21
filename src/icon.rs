use crate::sensor::{ThermalLevel, ThermalReading};

const SIZE: i32 = 22;

// 4-wide, 6-tall bitmap for digits 0..=9. Bit 3 is leftmost pixel.
const DIGITS: [[u8; 6]; 10] = [
    [0b0110, 0b1001, 0b1001, 0b1001, 0b1001, 0b0110], // 0
    [0b0010, 0b0110, 0b0010, 0b0010, 0b0010, 0b0111], // 1
    [0b0110, 0b1001, 0b0001, 0b0010, 0b0100, 0b1111], // 2
    [0b1110, 0b0001, 0b0110, 0b0001, 0b1001, 0b0110], // 3
    [0b1010, 0b1010, 0b1010, 0b1111, 0b0010, 0b0010], // 4
    [0b1111, 0b1000, 0b1110, 0b0001, 0b1001, 0b0110], // 5
    [0b0110, 0b1000, 0b1110, 0b1001, 0b1001, 0b0110], // 6
    [0b1111, 0b0001, 0b0010, 0b0010, 0b0100, 0b0100], // 7
    [0b0110, 0b1001, 0b0110, 0b1001, 0b1001, 0b0110], // 8
    [0b0110, 0b1001, 0b1001, 0b0111, 0b0001, 0b0110], // 9
];

const DIGIT_W: i32 = 4;
const DIGIT_H: i32 = 6;
const SCALE: i32 = 2;
const GAP: i32 = 2;

fn level_color(level: ThermalLevel) -> (u8, u8, u8) {
    match level {
        ThermalLevel::Ok => (0x2e, 0xcc, 0x71),       // green
        ThermalLevel::Warm => (0xf3, 0xc1, 0x12),     // yellow
        ThermalLevel::Hot => (0xe6, 0x7e, 0x22),      // orange
        ThermalLevel::Critical => (0xe7, 0x4c, 0x3c), // red
    }
}

pub fn temp_icon(reading: &ThermalReading) -> ksni::Icon {
    let (r, g, b) = level_color(reading.level());
    let mut data = vec![0u8; (SIZE * SIZE * 4) as usize];

    let value = (reading.temp_c.round() as i32).clamp(0, 99);
    let tens = (value / 10) as usize;
    let ones = (value % 10) as usize;

    let digit_w_px = DIGIT_W * SCALE;
    let digit_h_px = DIGIT_H * SCALE;
    let total_w = digit_w_px * 2 + GAP;
    let x_off = (SIZE - total_w) / 2;
    let y_off = (SIZE - digit_h_px) / 2;

    draw_digit(&mut data, tens, x_off, y_off, r, g, b);
    draw_digit(&mut data, ones, x_off + digit_w_px + GAP, y_off, r, g, b);

    ksni::Icon {
        width: SIZE,
        height: SIZE,
        data,
    }
}

fn draw_digit(data: &mut [u8], digit: usize, ox: i32, oy: i32, r: u8, g: u8, b: u8) {
    let bitmap = &DIGITS[digit];
    for (row, bits) in bitmap.iter().enumerate() {
        for col in 0..DIGIT_W {
            let on = (bits >> (DIGIT_W - 1 - col)) & 1 == 1;
            if !on {
                continue;
            }
            for dy in 0..SCALE {
                for dx in 0..SCALE {
                    let x = ox + col * SCALE + dx;
                    let y = oy + row as i32 * SCALE + dy;
                    if x < 0 || x >= SIZE || y < 0 || y >= SIZE {
                        continue;
                    }
                    let idx = ((y * SIZE + x) * 4) as usize;
                    data[idx] = 0xff;
                    data[idx + 1] = r;
                    data[idx + 2] = g;
                    data[idx + 3] = b;
                }
            }
        }
    }
}
