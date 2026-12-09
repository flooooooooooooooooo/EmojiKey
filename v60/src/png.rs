//! Minimal dependency-free PNG decoder (non-interlaced) used to read the bitmaps inside colour
//! emoji fonts, plus a box-filter resampler that produces premultiplied BGRA for Direct2D.

pub struct Image {
    pub w: usize,
    pub h: usize,
    /// Straight-alpha RGBA, row-major.
    pub rgba: Vec<u8>,
}

// ---- inflate (RFC 1951) -------------------------------------------------------------------------

struct Bits<'a> {
    d: &'a [u8],
    pos: usize,
    buf: u32,
    cnt: u32,
}

impl<'a> Bits<'a> {
    fn bit(&mut self) -> Option<u32> {
        if self.cnt == 0 {
            self.buf = *self.d.get(self.pos)? as u32;
            self.pos += 1;
            self.cnt = 8;
        }
        let b = self.buf & 1;
        self.buf >>= 1;
        self.cnt -= 1;
        Some(b)
    }
    fn bits(&mut self, n: u32) -> Option<u32> {
        let mut v = 0;
        for i in 0..n {
            v |= self.bit()? << i;
        }
        Some(v)
    }
}

struct Huff {
    count: [u16; 16],
    symbol: Vec<u16>,
}

fn build(lengths: &[u8]) -> Huff {
    let mut count = [0u16; 16];
    for &l in lengths {
        count[l as usize] += 1;
    }
    count[0] = 0;
    let mut offs = [0u16; 16];
    for i in 1..16 {
        offs[i] = offs[i - 1] + count[i - 1];
    }
    let mut symbol = vec![0u16; lengths.len()];
    for (s, &l) in lengths.iter().enumerate() {
        if l != 0 {
            symbol[offs[l as usize] as usize] = s as u16;
            offs[l as usize] += 1;
        }
    }
    Huff { count, symbol }
}

fn decode(b: &mut Bits, h: &Huff) -> Option<u16> {
    let (mut code, mut first, mut index) = (0i32, 0i32, 0i32);
    for len in 1..16 {
        code |= b.bit()? as i32;
        let count = h.count[len] as i32;
        if code - count < first {
            return h.symbol.get((index + (code - first)) as usize).copied();
        }
        index += count;
        first += count;
        first <<= 1;
        code <<= 1;
    }
    None
}

const LBASE: [u16; 29] = [3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258];
const LEXT: [u8; 29] = [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0];
const DBASE: [u16; 30] = [1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577];
const DEXT: [u8; 30] = [0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13];

fn inflate(data: &[u8], size_hint: usize) -> Option<Vec<u8>> {
    let mut b = Bits { d: data, pos: 0, buf: 0, cnt: 0 };
    let mut out: Vec<u8> = Vec::with_capacity(size_hint);
    loop {
        let last = b.bit()?;
        match b.bits(2)? {
            0 => {
                b.cnt = 0;
                let p = b.pos;
                let len = u16::from_le_bytes([*data.get(p)?, *data.get(p + 1)?]) as usize;
                out.extend_from_slice(data.get(p + 4..p + 4 + len)?);
                b.pos = p + 4 + len;
            }
            t @ (1 | 2) => {
                let (lit, dist) = if t == 1 {
                    let mut l = [0u8; 288];
                    for (i, v) in l.iter_mut().enumerate() {
                        *v = match i {
                            0..=143 => 8,
                            144..=255 => 9,
                            256..=279 => 7,
                            _ => 8,
                        };
                    }
                    (build(&l), build(&[5u8; 30]))
                } else {
                    let nlen = b.bits(5)? as usize + 257;
                    let ndist = b.bits(5)? as usize + 1;
                    let ncode = b.bits(4)? as usize + 4;
                    const ORDER: [usize; 19] = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];
                    let mut cl = [0u8; 19];
                    for &o in ORDER.iter().take(ncode) {
                        cl[o] = b.bits(3)? as u8;
                    }
                    let clh = build(&cl);
                    let mut lengths = vec![0u8; nlen + ndist];
                    let mut i = 0;
                    while i < nlen + ndist {
                        let sym = decode(&mut b, &clh)?;
                        if sym < 16 {
                            lengths[i] = sym as u8;
                            i += 1;
                        } else {
                            let (prev, rep) = match sym {
                                16 => (*lengths.get(i.checked_sub(1)?)?, 3 + b.bits(2)? as usize),
                                17 => (0, 3 + b.bits(3)? as usize),
                                _ => (0, 11 + b.bits(7)? as usize),
                            };
                            if i + rep > nlen + ndist {
                                return None;
                            }
                            for _ in 0..rep {
                                lengths[i] = prev;
                                i += 1;
                            }
                        }
                    }
                    (build(&lengths[..nlen]), build(&lengths[nlen..]))
                };
                loop {
                    let sym = decode(&mut b, &lit)? as usize;
                    if sym < 256 {
                        out.push(sym as u8);
                    } else if sym == 256 {
                        break;
                    } else {
                        let s = sym - 257;
                        if s >= 29 {
                            return None;
                        }
                        let len = LBASE[s] as usize + b.bits(LEXT[s] as u32)? as usize;
                        let ds = decode(&mut b, &dist)? as usize;
                        if ds >= 30 {
                            return None;
                        }
                        let d = DBASE[ds] as usize + b.bits(DEXT[ds] as u32)? as usize;
                        if d > out.len() {
                            return None;
                        }
                        let start = out.len() - d;
                        for k in 0..len {
                            let v = out[start + k];
                            out.push(v);
                        }
                    }
                }
            }
            _ => return None,
        }
        if last == 1 {
            return Some(out);
        }
    }
}

// ---- PNG ----------------------------------------------------------------------------------------

fn be32(d: &[u8], p: usize) -> Option<u32> {
    Some(u32::from_be_bytes([*d.get(p)?, *d.get(p + 1)?, *d.get(p + 2)?, *d.get(p + 3)?]))
}

pub fn decode_png(data: &[u8]) -> Option<Image> {
    if data.get(..8)? != [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A] {
        return None;
    }
    let (mut w, mut h, mut depth, mut ctype, mut interlace) = (0usize, 0usize, 0u8, 0u8, 0u8);
    let mut idat: Vec<u8> = Vec::new();
    let mut plte: Vec<u8> = Vec::new();
    let mut trns: Vec<u8> = Vec::new();
    let mut p = 8;
    while p + 8 <= data.len() {
        let len = be32(data, p)? as usize;
        let tag = data.get(p + 4..p + 8)?;
        let body = data.get(p + 8..p + 8 + len)?;
        match tag {
            b"IHDR" => {
                w = be32(body, 0)? as usize;
                h = be32(body, 4)? as usize;
                depth = *body.get(8)?;
                ctype = *body.get(9)?;
                interlace = *body.get(12)?;
            }
            b"PLTE" => plte = body.to_vec(),
            b"tRNS" => trns = body.to_vec(),
            b"IDAT" => idat.extend_from_slice(body),
            b"IEND" => break,
            _ => {}
        }
        p += 12 + len;
    }
    if w == 0 || h == 0 || w > 8192 || h > 8192 || interlace != 0 || idat.len() < 6 {
        return None;
    }
    let channels = match ctype {
        0 | 3 => 1,
        2 => 3,
        4 => 2,
        6 => 4,
        _ => return None,
    };
    let bpp_bits = channels * depth as usize;
    let stride = (w * bpp_bits).div_ceil(8);
    let raw = inflate(&idat[2..], (stride + 1) * h)?;
    if raw.len() < (stride + 1) * h {
        return None;
    }
    let bpp = (bpp_bits / 8).max(1);
    let mut img = vec![0u8; stride * h];
    for y in 0..h {
        let ft = raw[y * (stride + 1)];
        let src = &raw[y * (stride + 1) + 1..(y + 1) * (stride + 1)];
        for x in 0..stride {
            let a = if x >= bpp { img[y * stride + x - bpp] as i32 } else { 0 };
            let b = if y > 0 { img[(y - 1) * stride + x] as i32 } else { 0 };
            let c = if x >= bpp && y > 0 { img[(y - 1) * stride + x - bpp] as i32 } else { 0 };
            let add = match ft {
                0 => 0,
                1 => a,
                2 => b,
                3 => (a + b) / 2,
                4 => {
                    let pa = (b - c).abs();
                    let pb = (a - c).abs();
                    let pc = (a + b - 2 * c).abs();
                    if pa <= pb && pa <= pc {
                        a
                    } else if pb <= pc {
                        b
                    } else {
                        c
                    }
                }
                _ => return None,
            };
            img[y * stride + x] = (src[x] as i32 + add) as u8;
        }
    }
    let mut rgba = vec![0u8; w * h * 4];
    let sample = |row: &[u8], i: usize| -> u32 {
        // i-th sample of a row for depth 1/2/4/8/16
        match depth {
            8 => row[i] as u32,
            16 => row[i * 2] as u32,
            d => {
                let per = 8 / d as usize;
                let byte = row[i / per];
                let shift = 8 - d as usize * (i % per + 1);
                ((byte >> shift) & ((1 << d) - 1)) as u32
            }
        }
    };
    let scale = |v: u32| -> u8 {
        match depth {
            1 => (v * 255) as u8,
            2 => (v * 85) as u8,
            4 => (v * 17) as u8,
            _ => v as u8,
        }
    };
    for y in 0..h {
        let row = &img[y * stride..(y + 1) * stride];
        for x in 0..w {
            let o = (y * w + x) * 4;
            let px: [u8; 4] = match ctype {
                0 => {
                    let g = scale(sample(row, x));
                    [g, g, g, 255]
                }
                2 => [scale(sample(row, x * 3)), scale(sample(row, x * 3 + 1)), scale(sample(row, x * 3 + 2)), 255],
                3 => {
                    let i = sample(row, x) as usize;
                    let a = trns.get(i).copied().unwrap_or(255);
                    [*plte.get(i * 3)?, *plte.get(i * 3 + 1)?, *plte.get(i * 3 + 2)?, a]
                }
                4 => {
                    let g = scale(sample(row, x * 2));
                    [g, g, g, scale(sample(row, x * 2 + 1))]
                }
                _ => [
                    scale(sample(row, x * 4)),
                    scale(sample(row, x * 4 + 1)),
                    scale(sample(row, x * 4 + 2)),
                    scale(sample(row, x * 4 + 3)),
                ],
            };
            rgba[o..o + 4].copy_from_slice(&px);
        }
    }
    Some(Image { w, h, rgba })
}

/// Fits the image into a `size` x `size` square (keeping the aspect ratio, centred) using an area
/// average, and returns premultiplied BGRA ready for Direct2D.
pub fn to_square_bgra(img: &Image, size: usize) -> Vec<u8> {
    let mut out = vec![0u8; size * size * 4];
    let scale = size as f32 / img.w.max(img.h) as f32;
    let (dw, dh) = (((img.w as f32 * scale).round() as usize).clamp(1, size), ((img.h as f32 * scale).round() as usize).clamp(1, size));
    let (ox, oy) = ((size - dw) / 2, (size - dh) / 2);
    for dy in 0..dh {
        let (sy0, sy1) = (dy as f32 * img.h as f32 / dh as f32, (dy + 1) as f32 * img.h as f32 / dh as f32);
        for dx in 0..dw {
            let (sx0, sx1) = (dx as f32 * img.w as f32 / dw as f32, (dx + 1) as f32 * img.w as f32 / dw as f32);
            let (mut r, mut g, mut b, mut a, mut wsum) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
            let mut y = sy0.floor() as usize;
            while (y as f32) < sy1 && y < img.h {
                let wy = (sy1.min(y as f32 + 1.0) - sy0.max(y as f32)).max(0.0);
                let mut x = sx0.floor() as usize;
                while (x as f32) < sx1 && x < img.w {
                    let wx = (sx1.min(x as f32 + 1.0) - sx0.max(x as f32)).max(0.0);
                    let wgt = wx * wy;
                    let i = (y * img.w + x) * 4;
                    let al = img.rgba[i + 3] as f32 / 255.0;
                    r += img.rgba[i] as f32 * al * wgt;
                    g += img.rgba[i + 1] as f32 * al * wgt;
                    b += img.rgba[i + 2] as f32 * al * wgt;
                    a += al * wgt;
                    wsum += wgt;
                    x += 1;
                }
                y += 1;
            }
            if wsum > 0.0 {
                let o = ((oy + dy) * size + ox + dx) * 4;
                out[o] = (b / wsum).round().min(255.0) as u8;
                out[o + 1] = (g / wsum).round().min(255.0) as u8;
                out[o + 2] = (r / wsum).round().min(255.0) as u8;
                out[o + 3] = (a / wsum * 255.0).round().min(255.0) as u8;
            }
        }
    }
    out
}

/// Minimal PNG writer (RGBA8, uncompressed deflate blocks) used to put an emoji image on the clipboard.
pub fn encode_rgba(w: u32, h: u32, rgba: &[u8]) -> Vec<u8> {
    fn crc(data: &[u8]) -> u32 {
        let mut c = 0xFFFF_FFFFu32;
        for &b in data {
            c ^= b as u32;
            for _ in 0..8 {
                c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
            }
        }
        !c
    }
    fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        let mut body = kind.to_vec();
        body.extend_from_slice(data);
        out.extend_from_slice(&body);
        out.extend_from_slice(&crc(&body).to_be_bytes());
    }
    let mut raw = Vec::with_capacity((w as usize * 4 + 1) * h as usize);
    for row in rgba.chunks_exact(w as usize * 4).take(h as usize) {
        raw.push(0);
        raw.extend_from_slice(row);
    }
    let mut z = vec![0x78, 0x01];
    let blocks: Vec<&[u8]> = raw.chunks(65535).collect();
    for (i, b) in blocks.iter().enumerate() {
        z.push((i + 1 == blocks.len()) as u8);
        z.extend_from_slice(&(b.len() as u16).to_le_bytes());
        z.extend_from_slice(&(!(b.len() as u16)).to_le_bytes());
        z.extend_from_slice(b);
    }
    let (mut s1, mut s2) = (1u32, 0u32);
    for &b in &raw {
        s1 = (s1 + b as u32) % 65521;
        s2 = (s2 + s1) % 65521;
    }
    z.extend_from_slice(&((s2 << 16) | s1).to_be_bytes());
    let mut out = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&w.to_be_bytes());
    ihdr.extend_from_slice(&h.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(&mut out, b"IDAT", &z);
    chunk(&mut out, b"IEND", &[]);
    out
}

#[cfg(test)]
mod encode_tests {
    use super::*;

    #[test]
    fn encode_roundtrip() {
        let px: Vec<u8> = (0..4 * 4 * 4).map(|i| (i * 7) as u8).collect();
        let png = encode_rgba(4, 4, &px);
        let img = decode_png(&png).expect("decodes");
        assert_eq!((img.w, img.h), (4, 4));
    }
}

// ---- compressing PNG writer (LZ77 + fixed Huffman) used to shrink huge emoji fonts ------------------

struct BitW {
    out: Vec<u8>,
    acc: u32,
    n: u32,
}

impl BitW {
    fn put(&mut self, v: u32, bits: u32) {
        self.acc |= v << self.n;
        self.n += bits;
        while self.n >= 8 {
            self.out.push(self.acc as u8);
            self.acc >>= 8;
            self.n -= 8;
        }
    }
    /// Huffman codes go out most-significant bit first.
    fn code(&mut self, v: u32, bits: u32) {
        let mut r = 0;
        for i in 0..bits {
            r |= ((v >> i) & 1) << (bits - 1 - i);
        }
        self.put(r, bits);
    }
    fn lit(&mut self, s: u32) {
        match s {
            0..=143 => self.code(0x30 + s, 8),
            144..=255 => self.code(0x190 + s - 144, 9),
            256..=279 => self.code(s - 256, 7),
            _ => self.code(0xC0 + s - 280, 8),
        }
    }
}

/// Raw deflate stream using the fixed Huffman code and a small hash-chain matcher.
pub fn deflate_fixed(data: &[u8]) -> Vec<u8> {
    const LBASE: [u16; 29] = [3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258];
    const LEXT: [u8; 29] = [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0];
    const DBASE: [u16; 30] = [1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577];
    const DEXT: [u8; 30] = [0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13];
    let mut w = BitW { out: Vec::new(), acc: 0, n: 0 };
    w.put(1, 1); // final block
    w.put(1, 2); // fixed Huffman
    let mut head = vec![u32::MAX; 1 << 15];
    let mut prev = vec![u32::MAX; data.len()];
    let hash = |i: usize| ((data[i] as usize) << 10 ^ (data[i + 1] as usize) << 5 ^ data[i + 2] as usize) & 0x7FFF;
    let mut i = 0;
    while i < data.len() {
        let (mut best_len, mut best_dist) = (0usize, 0usize);
        if i + 3 <= data.len() {
            let h = hash(i);
            let mut c = head[h];
            let mut tries = 24;
            while c != u32::MAX && tries > 0 && i - c as usize <= 32768 {
                let p = c as usize;
                let max = (data.len() - i).min(258);
                let mut l = 0;
                while l < max && data[p + l] == data[i + l] {
                    l += 1;
                }
                if l > best_len {
                    best_len = l;
                    best_dist = i - p;
                    if l == max {
                        break;
                    }
                }
                c = prev[p];
                tries -= 1;
            }
        }
        let step = if best_len >= 3 {
            let lc = LBASE.iter().rposition(|&b| b as usize <= best_len).unwrap();
            w.lit(257 + lc as u32);
            w.put((best_len - LBASE[lc] as usize) as u32, LEXT[lc] as u32);
            let dc = DBASE.iter().rposition(|&b| b as usize <= best_dist).unwrap();
            w.code(dc as u32, 5);
            w.put((best_dist - DBASE[dc] as usize) as u32, DEXT[dc] as u32);
            best_len
        } else {
            w.lit(data[i] as u32);
            1
        };
        for k in i..i + step {
            if k + 3 <= data.len() {
                let h = hash(k);
                prev[k] = head[h];
                head[h] = k as u32;
            }
        }
        i += step;
    }
    w.lit(256);
    if w.n > 0 {
        w.out.push(w.acc as u8);
    }
    w.out
}

/// Compressed RGBA8 PNG (straight alpha) with the Sub filter on every row.
pub fn encode_rgba_compressed(w: u32, h: u32, rgba: &[u8]) -> Vec<u8> {
    let stride = w as usize * 4;
    let mut raw = Vec::with_capacity((stride + 1) * h as usize);
    for row in rgba.chunks_exact(stride).take(h as usize) {
        raw.push(1);
        for (i, &b) in row.iter().enumerate() {
            raw.push(b.wrapping_sub(if i >= 4 { row[i - 4] } else { 0 }));
        }
    }
    let mut z = vec![0x78, 0x9C];
    z.extend(deflate_fixed(&raw));
    let (mut s1, mut s2) = (1u32, 0u32);
    for &b in &raw {
        s1 = (s1 + b as u32) % 65521;
        s2 = (s2 + s1) % 65521;
    }
    z.extend_from_slice(&((s2 << 16) | s1).to_be_bytes());
    let mut out = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&w.to_be_bytes());
    ihdr.extend_from_slice(&h.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
    for (kind, data) in [(b"IHDR", &ihdr[..]), (b"IDAT", &z[..]), (b"IEND", &[][..])] {
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        let mut body = kind.to_vec();
        body.extend_from_slice(data);
        let mut c = 0xFFFF_FFFFu32;
        for &b in &body {
            c ^= b as u32;
            for _ in 0..8 {
                c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
            }
        }
        out.extend_from_slice(&body);
        out.extend_from_slice(&(!c).to_be_bytes());
    }
    out
}

#[cfg(test)]
mod compress_tests {
    use super::*;

    #[test]
    fn compressed_png_roundtrips() {
        let (w, h) = (40usize, 30usize);
        let px: Vec<u8> = (0..w * h * 4).map(|i| ((i / 4 % w) * 6 + (i % 4) * 3) as u8 / if i % 97 == 0 { 1 } else { 2 }).collect();
        let png = encode_rgba_compressed(w as u32, h as u32, &px);
        let img = decode_png(&png).expect("decodes");
        assert_eq!((img.w, img.h), (w, h));
        assert_eq!(img.rgba, px);
        assert!(png.len() < px.len());
    }
}
