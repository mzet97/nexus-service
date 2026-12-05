//! Pure-Rust ISO/IEC 18004 QR Code (Version 3-L, 29×29 modules, Byte mode)
//! SVG renderer for authorized equipment labels (SPEC-010 / R4).
//!
//! Zero external dependencies and distroless-container safe. Encodes up to
//! 53 UTF-8 bytes (ideal for `/assets/qr/{24-char-token}` or short URLs) with
//! full GF(256) Reed-Solomon error correction (15 EC codewords, Level L).

const SIZE: usize = 29;
const DATA_CODEWORDS: usize = 55;
const EC_CODEWORDS: usize = 15;

/// Renders a crisp, scannable QR Code SVG for `payload` (max 53 bytes).
pub fn render_qr_svg(payload: &str) -> String {
    let matrix = encode_version3_l(payload.as_bytes());
    let quiet = 4_usize;
    let total = SIZE + quiet * 2;
    let mut svg = String::with_capacity(4096);
    svg.push_str(&format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {total} {total}" width="220" height="220" shape-rendering="crispEdges" role="img" aria-label="QR Code do equipamento"><rect width="{total}" height="{total}" fill="#ffffff"/><path fill="#0b0b1a" d=""##
    ));

    for (r, row) in matrix.iter().enumerate() {
        for (c, &dark) in row.iter().enumerate() {
            if dark {
                svg.push_str(&format!("M{} {}h1v1h-1z", c + quiet, r + quiet));
            }
        }
    }
    svg.push_str(r#""/></svg>"#);
    svg
}

fn encode_version3_l(bytes: &[u8]) -> [[bool; SIZE]; SIZE] {
    let capped = if bytes.len() > 53 { &bytes[..53] } else { bytes };

    // 1. Byte mode header (0100) + 8-bit length + payload + terminator + padding.
    let mut bits: Vec<bool> = Vec::with_capacity(DATA_CODEWORDS * 8);
    push_bits(&mut bits, 0b0100, 4);
    push_bits(&mut bits, capped.len() as u32, 8);
    for &b in capped {
        push_bits(&mut bits, u32::from(b), 8);
    }
    let max_bits = DATA_CODEWORDS * 8;
    let term = (max_bits - bits.len()).min(4);
    push_bits(&mut bits, 0, term);
    while !bits.len().is_multiple_of(8) {
        bits.push(false);
    }

    let mut data = Vec::with_capacity(DATA_CODEWORDS);
    for chunk in bits.chunks(8) {
        let mut byte = 0_u8;
        for &bit in chunk {
            byte = (byte << 1) | u8::from(bit);
        }
        data.push(byte);
    }
    let mut pad_toggle = false;
    while data.len() < DATA_CODEWORDS {
        data.push(if pad_toggle { 0x11 } else { 0xEC });
        pad_toggle = !pad_toggle;
    }

    // 2. Reed-Solomon EC codewords (15 bytes for Version 3-L, single block).
    let ec = rs_encode(&data, EC_CODEWORDS);
    let mut codewords = Vec::with_capacity(DATA_CODEWORDS + EC_CODEWORDS);
    codewords.extend_from_slice(&data);
    codewords.extend_from_slice(&ec);

    // 3. Function patterns (finders, timing, alignment at (22, 22), dark module).
    let mut modules = [[false; SIZE]; SIZE];
    let mut reserved = [[false; SIZE]; SIZE];

    place_finder(&mut modules, &mut reserved, 0, 0);
    place_finder(&mut modules, &mut reserved, 0, SIZE - 7);
    place_finder(&mut modules, &mut reserved, SIZE - 7, 0);
    place_alignment(&mut modules, &mut reserved, 22, 22);

    // Timing patterns
    for i in 8..(SIZE - 8) {
        let dark = i % 2 == 0;
        modules[6][i] = dark;
        reserved[6][i] = true;
        modules[i][6] = dark;
        reserved[i][6] = true;
    }

    // Dark module (Version 3: row 4*3 + 9 = 21, col 8)
    modules[21][8] = true;
    reserved[21][8] = true;

    // Reserve format info areas
    for (i, row) in reserved.iter_mut().enumerate().take(9) {
        row[8] = true;
        if i == 8 {
            for cell in row.iter_mut().take(9) {
                *cell = true;
            }
        }
    }
    for row in reserved.iter_mut().skip(SIZE - 8) {
        row[8] = true;
    }
    for cell in reserved[8].iter_mut().skip(SIZE - 8) {
        *cell = true;
    }

    // 4. Zig-zag data placement with Mask 0 ((r + c) % 2 == 0).
    let mut bit_idx = 0_usize;
    let total_bits = codewords.len() * 8;
    let mut col = (SIZE - 1) as isize;
    let mut upward = true;

    while col > 0 {
        if col == 6 {
            col -= 1;
        }
        let rows: Box<dyn Iterator<Item = usize>> = if upward {
            Box::new((0..SIZE).rev())
        } else {
            Box::new(0..SIZE)
        };
        for r in rows {
            for offset in 0..2 {
                let c = (col - offset) as usize;
                if reserved[r][c] {
                    continue;
                }
                let bit = if bit_idx < total_bits {
                    let byte = codewords[bit_idx / 8];
                    ((byte >> (7 - (bit_idx % 8))) & 1) == 1
                } else {
                    false
                };
                bit_idx += 1;
                let mask = (r + c).is_multiple_of(2);
                modules[r][c] = bit ^ mask;
            }
        }
        upward = !upward;
        col -= 2;
    }

    // 5. Write format info for EC Level L (01) + Mask 0 (000) -> 15-bit precomputed 0x77C4.
    write_format_info(&mut modules, 0x77C4);
    modules
}

fn push_bits(out: &mut Vec<bool>, val: u32, len: usize) {
    for i in (0..len).rev() {
        out.push(((val >> i) & 1) == 1);
    }
}

fn place_finder(modules: &mut [[bool; SIZE]; SIZE], reserved: &mut [[bool; SIZE]; SIZE], top: usize, left: usize) {
    for dr in -1_isize..=7 {
        for dc in -1_isize..=7 {
            let r = top as isize + dr;
            let c = left as isize + dc;
            if r < 0 || c < 0 || r >= SIZE as isize || c >= SIZE as isize {
                continue;
            }
            let dark = (0..=6).contains(&dr)
                && (0..=6).contains(&dc)
                && (dr == 0 || dr == 6 || dc == 0 || dc == 6 || ((2..=4).contains(&dr) && (2..=4).contains(&dc)));
            modules[r as usize][c as usize] = dark;
            reserved[r as usize][c as usize] = true;
        }
    }
}

fn place_alignment(modules: &mut [[bool; SIZE]; SIZE], reserved: &mut [[bool; SIZE]; SIZE], cr: usize, cc: usize) {
    for dr in -2_isize..=2 {
        for dc in -2_isize..=2 {
            let r = (cr as isize + dr) as usize;
            let c = (cc as isize + dc) as usize;
            let dark = dr.abs() == 2 || dc.abs() == 2 || (dr == 0 && dc == 0);
            modules[r][c] = dark;
            reserved[r][c] = true;
        }
    }
}

fn write_format_info(modules: &mut [[bool; SIZE]; SIZE], fmt: u16) {
    let bit = |i: usize| ((fmt >> i) & 1) == 1;
    // Around top-left finder
    for (i, cell) in modules[8].iter_mut().enumerate().take(6) {
        *cell = bit(14 - i);
    }
    modules[8][7] = bit(8);
    modules[8][8] = bit(7);
    modules[7][8] = bit(6);
    for (i, row) in modules.iter_mut().enumerate().take(6) {
        row[8] = bit(i);
    }
    // Bottom-left and top-right
    for i in 0..7 {
        modules[SIZE - 1 - i][8] = bit(14 - i);
    }
    for i in 0..8 {
        modules[8][SIZE - 8 + i] = bit(7 - i);
    }
}

fn gf_mul(mut a: u8, mut b: u8) -> u8 {
    let mut res = 0_u8;
    for _ in 0..8 {
        if (b & 1) != 0 {
            res ^= a;
        }
        let hi = (a & 0x80) != 0;
        a <<= 1;
        if hi {
            a ^= 0x1D; // GF(256) primitive polynomial x^8 + x^4 + x^3 + x^2 + 1
        }
        b >>= 1;
    }
    res
}

fn rs_generator(degree: usize) -> Vec<u8> {
    let mut poly = vec![1_u8];
    let mut root = 1_u8;
    for _ in 0..degree {
        let mut next = vec![0_u8; poly.len() + 1];
        for (i, &coef) in poly.iter().enumerate() {
            next[i] ^= coef;
            next[i + 1] ^= gf_mul(coef, root);
        }
        poly = next;
        root = gf_mul(root, 2);
    }
    poly
}

fn rs_encode(data: &[u8], ec_len: usize) -> Vec<u8> {
    let generator = rs_generator(ec_len);
    let mut rem = vec![0_u8; ec_len];
    for &byte in data {
        let factor = byte ^ rem[0];
        rem.rotate_left(1);
        rem[ec_len - 1] = 0;
        for i in 0..ec_len {
            rem[i] ^= gf_mul(generator[i + 1], factor);
        }
    }
    rem
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_valid_version3_qr_svg_with_finder_patterns() {
        let matrix = encode_version3_l(b"/assets/qr/AbCdEf1234567890XyZwVuTs");
        // Top-left finder corners must be dark
        assert!(matrix[0][0]);
        assert!(matrix[0][6]);
        assert!(matrix[6][0]);
        assert!(matrix[3][3]);
        // Separator around top-left finder must be light
        assert!(!matrix[0][7]);
        assert!(!matrix[7][0]);

        let svg = render_qr_svg("/assets/qr/AbCdEf1234567890XyZwVuTs");
        assert!(svg.starts_with("<svg "));
        assert!(svg.ends_with("</svg>"));
        assert!(svg.contains("viewBox=\"0 0 37 37\""));
    }
}
