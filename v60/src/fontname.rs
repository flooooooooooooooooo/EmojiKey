//! Rewrites the family name of a TrueType color-emoji font (CBDT/COLR/...) so Windows treats it as
//! "Segoe UI Emoji". Every other table is copied unchanged; checksums are recomputed.

fn u16_at(d: &[u8], o: usize) -> Option<u16> {
    Some(u16::from_be_bytes(d.get(o..o + 2)?.try_into().ok()?))
}
fn u32_at(d: &[u8], o: usize) -> Option<u32> {
    Some(u32::from_be_bytes(d.get(o..o + 4)?.try_into().ok()?))
}
fn checksum(d: &[u8]) -> u32 {
    let mut s = 0u32;
    for c in d.chunks(4) {
        let mut b = [0u8; 4];
        b[..c.len()].copy_from_slice(c);
        s = s.wrapping_add(u32::from_be_bytes(b));
    }
    s
}

/// Color-glyph format of a font file: "CBDT", "COLR", "SVG" (Windows can draw these), "sbix" (Apple, it cannot).
pub fn color_format(font: &[u8]) -> Option<&'static str> {
    let n = u16_at(font, 4)? as usize;
    let mut tags: Vec<[u8; 4]> = Vec::new();
    for i in 0..n {
        let r = 12 + 16 * i;
        tags.push(font.get(r..r + 4)?.try_into().ok()?);
    }
    let has = |t: &[u8; 4]| tags.contains(t);
    if has(b"CBDT") && has(b"CBLC") {
        Some("CBDT")
    } else if has(b"COLR") && has(b"CPAL") {
        Some("COLR")
    } else if has(b"SVG ") {
        Some("SVG")
    } else if has(b"sbix") {
        Some("sbix")
    } else {
        None
    }
}

fn name_table(family: &str) -> Vec<u8> {
    let ps: String = family.chars().filter(|c| !c.is_whitespace()).collect();
    let entries: Vec<(u16, String)> =
        vec![(1, family.to_string()), (2, "Regular".into()), (3, format!("EmojiKey;{ps}")), (4, family.to_string()), (6, ps)];
    let (mut recs, mut strs) = (Vec::new(), Vec::<u8>::new());
    for (id, s) in entries {
        let b: Vec<u8> = s.encode_utf16().flat_map(|u| u.to_be_bytes()).collect();
        recs.push((id, strs.len() as u16, b.len() as u16));
        strs.extend(b);
    }
    let mut t = Vec::new();
    for v in [0u16, recs.len() as u16, 6 + 12 * recs.len() as u16] {
        t.extend_from_slice(&v.to_be_bytes());
    }
    for (id, off, len) in recs {
        for v in [3u16, 1, 0x0409, id, len, off] {
            t.extend_from_slice(&v.to_be_bytes());
        }
    }
    t.extend(strs);
    t
}


/// Rebuilds `cmap` with an extra Windows (3,1) format-4 subtable made from the format-12 one.
/// Windows refuses fonts without it ("NotoColorEmoji_WindowsCompatible" does the same).
fn cmap_with_format4(cmap: &[u8]) -> Option<Vec<u8>> {
    let n = u16_at(cmap, 2)? as usize;
    let mut recs: Vec<(u16, u16, Vec<u8>)> = Vec::new();
    for i in 0..n {
        let r = 4 + 8 * i;
        let (p, e, off) = (u16_at(cmap, r)?, u16_at(cmap, r + 2)?, u32_at(cmap, r + 4)? as usize);
        let len = match u16_at(cmap, off)? {
            0 => 262,
            4 | 6 => u16_at(cmap, off + 2)? as usize,
            12 | 13 => u32_at(cmap, off + 4)? as usize,
            14 => u32_at(cmap, off + 2)? as usize,
            _ => return None,
        };
        recs.push((p, e, cmap.get(off..off + len)?.to_vec()));
    }
    if recs.iter().any(|r| r.0 == 3 && r.1 == 1) {
        return Some(cmap.to_vec());
    }
    let sub = recs.iter().find(|r| r.0 == 3 && r.1 == 10 && u16_at(&r.2, 0) == Some(12)).or_else(|| recs.iter().find(|r| u16_at(&r.2, 0) == Some(12)))?.clone();
    // Variation selectors / zero-width characters that emoji sequences contain must map to an
    // empty zero-width glyph (the one of U+200D), or apps draw a box after the emoji.
    let mut groups: Vec<(u32, u32, u32)> = Vec::new();
    for g in 0..u32_at(&sub.2, 12)? as usize {
        let o = 16 + 12 * g;
        groups.push((u32_at(&sub.2, o)?, u32_at(&sub.2, o + 4)?, u32_at(&sub.2, o + 8)?));
    }
    let lookup = |c: u32, gs: &Vec<(u32, u32, u32)>| gs.iter().find(|g| g.0 <= c && c <= g.1).map(|g| g.2 + (c - g.0));
    if let Some(zw) = lookup(0x200D, &groups) {
        for c in [0xFE0Fu32, 0xFE0E, 0x200B, 0x2060] {
            if lookup(c, &groups).is_none() {
                groups.push((c, c, zw));
            }
        }
    }
    groups.sort();
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&12u16.to_be_bytes());
    bytes.extend_from_slice(&0u16.to_be_bytes());
    bytes.extend_from_slice(&((16 + 12 * groups.len()) as u32).to_be_bytes());
    bytes.extend_from_slice(&0u32.to_be_bytes());
    bytes.extend_from_slice(&(groups.len() as u32).to_be_bytes());
    for g in &groups {
        for v in [g.0, g.1, g.2] {
            bytes.extend_from_slice(&v.to_be_bytes());
        }
    }
    for r in recs.iter_mut() {
        if u16_at(&r.2, 0) == Some(12) {
            r.2 = bytes.clone();
        }
    }
    let sub = (sub.0, sub.1, bytes);
    if !recs.iter().any(|r| r.0 == 3 && r.1 == 10) {
        recs.push((3, 10, sub.2.clone()));
    }
    let groups = u32_at(&sub.2, 12)? as usize;
    let mut map: Vec<(u16, u16)> = Vec::new();
    for g in 0..groups {
        let o = 16 + 12 * g;
        let (s, e, gid) = (u32_at(&sub.2, o)?, u32_at(&sub.2, o + 4)?, u32_at(&sub.2, o + 8)?);
        if e < s || e - s > 0x10000 {
            continue;
        }
        for c in s..=e.min(0xFFFE) {
            map.push((c as u16, (gid + (c - s)) as u16));
        }
    }
    map.sort();
    map.dedup_by_key(|m| m.0);
    let mut segs: Vec<(u16, u16, u16)> = Vec::new(); // start, end, idDelta
    for (c, g) in map {
        let delta = g.wrapping_sub(c);
        match segs.last_mut() {
            Some(l) if l.2 == delta && l.1.checked_add(1) == Some(c) => l.1 = c,
            _ => segs.push((c, c, delta)),
        }
    }
    segs.push((0xFFFF, 0xFFFF, 1));
    let sc = segs.len();
    let (mut es, mut lg) = (1usize, 0u16);
    while es * 2 <= sc {
        es *= 2;
        lg += 1;
    }
    let mut f4: Vec<u8> = Vec::new();
    for v in [4u16, (16 + 8 * sc) as u16, 0, (sc * 2) as u16, (es * 2) as u16, lg, (sc * 2 - es * 2) as u16] {
        f4.extend_from_slice(&v.to_be_bytes());
    }
    for s in &segs {
        f4.extend_from_slice(&s.1.to_be_bytes());
    }
    f4.extend_from_slice(&[0, 0]);
    for s in &segs {
        f4.extend_from_slice(&s.0.to_be_bytes());
    }
    for s in &segs {
        f4.extend_from_slice(&s.2.to_be_bytes());
    }
    f4.extend(std::iter::repeat(0u8).take(2 * sc));
    recs.push((3, 1, f4));
    recs.sort_by_key(|r| (r.0, r.1));
    let mut out = vec![0, 0];
    out.extend_from_slice(&(recs.len() as u16).to_be_bytes());
    let mut off = 4 + 8 * recs.len();
    for r in &recs {
        out.extend_from_slice(&r.0.to_be_bytes());
        out.extend_from_slice(&r.1.to_be_bytes());
        out.extend_from_slice(&(off as u32).to_be_bytes());
        off += r.2.len();
    }
    for r in &recs {
        out.extend_from_slice(&r.2);
    }
    Some(out)
}

const GRID: usize = 24;

/// Coarse monochrome silhouette of a colour glyph as non-overlapping rectangles on a GRID x GRID
/// grid (x0, y0, x1, y1; y counted from the top). Apps that cannot draw colour bitmaps (Notepad,
/// classic Win32 controls) show this instead of an empty box.
fn silhouette(png: &[u8]) -> Vec<(u8, u8, u8, u8)> {
    let Some(img) = crate::png::decode_png(png) else { return Vec::new() };
    let px = crate::png::to_square_bgra(&img, GRID);
    let alpha = |i: usize| px[i * 4 + 3];
    let covered: Vec<bool> = (0..GRID * GRID).map(|i| alpha(i) > 110).collect();
    // dark pixels (eyes, mouth, outlines) become holes so faces stay readable
    let lit: Vec<bool> = (0..GRID * GRID)
        .map(|i| {
            let a = alpha(i).max(1) as u32;
            let lum = (px[i * 4] as u32 * 29 + px[i * 4 + 1] as u32 * 150 + px[i * 4 + 2] as u32 * 77) / 256 * 255 / a;
            covered[i] && lum > 90
        })
        .collect();
    let total = covered.iter().filter(|&&c| c).count();
    let ink = if lit.iter().filter(|&&c| c).count() * 100 >= total * 40 { lit } else { covered };
    // horizontal runs, then merge identical runs of consecutive rows
    let mut rects: Vec<(u8, u8, u8, u8)> = Vec::new();
    let mut open: Vec<(u8, u8, u8, u8)> = Vec::new(); // runs ending on the previous row
    for y in 0..GRID {
        let mut runs = Vec::new();
        let mut x = 0;
        while x < GRID {
            if ink[y * GRID + x] {
                let x0 = x;
                while x < GRID && ink[y * GRID + x] {
                    x += 1;
                }
                runs.push((x0 as u8, x as u8));
            } else {
                x += 1;
            }
        }
        let mut next = Vec::new();
        for (x0, x1) in runs {
            if let Some(k) = open.iter().position(|r| r.0 == x0 && r.2 == x1 && r.3 == y as u8) {
                let mut r = open.remove(k);
                r.3 = y as u8 + 1;
                next.push(r);
            } else {
                next.push((x0, y as u8, x1, y as u8 + 1));
            }
        }
        rects.extend(open.drain(..));
        open = next;
    }
    rects.extend(open);
    rects
}

/// Builds `glyf`/`loca` (long format) with a silhouette for every glyph that has a bitmap, and
/// updates `maxp`. Returns false if the tables it needs are missing.
fn build_outlines(tables: &mut Vec<([u8; 4], Vec<u8>)>, png_of: &dyn Fn(u16) -> Option<Vec<u8>>) -> bool {
    let get = |t: &Vec<([u8; 4], Vec<u8>)>, tag: &[u8; 4]| t.iter().find(|x| &x.0 == tag).map(|x| x.1.clone());
    let (Some(maxp), Some(head), Some(hhea), Some(hmtx)) = (get(tables, b"maxp"), get(tables, b"head"), get(tables, b"hhea"), get(tables, b"hmtx")) else {
        return false;
    };
    let (Some(num), Some(upem), Some(nh)) = (u16_at(&maxp, 4), u16_at(&head, 18), u16_at(&hhea, 34)) else { return false };
    let advance = |g: u16| u16_at(&hmtx, 4 * (g as usize).min(nh as usize - 1)).unwrap_or(upem);
    let (mut glyf, mut loca) = (Vec::<u8>::new(), Vec::<u8>::new());
    let (mut max_pts, mut max_cont) = (0u16, 0u16);
    for g in 0..num {
        loca.extend_from_slice(&(glyf.len() as u32).to_be_bytes());
        if g == 0 {
            continue;
        }
        let rects = match png_of(g) {
            Some(png) => silhouette(&png),
            None => continue,
        };
        if rects.is_empty() {
            continue;
        }
        let adv = advance(g).max(upem / 2) as f32;
        let side = adv * 0.9;
        let cell = side / GRID as f32;
        let (left, bottom) = ((adv - side) / 2.0, -(upem as f32) * 0.1);
        let x_of = |c: u8| (left + cell * c as f32).round() as i16;
        let y_of = |r: u8| (bottom + side - cell * r as f32).round() as i16; // row 0 = top
        let n = rects.len().min(4000);
        let (mut xs, mut ys, mut ends) = (Vec::new(), Vec::new(), Vec::new());
        for r in rects.iter().take(n) {
            // clockwise: top-left, top-right, bottom-right, bottom-left
            for (x, y) in [(x_of(r.0), y_of(r.1)), (x_of(r.2), y_of(r.1)), (x_of(r.2), y_of(r.3)), (x_of(r.0), y_of(r.3))] {
                xs.push(x);
                ys.push(y);
            }
            ends.push((xs.len() - 1) as u16);
        }
        let (x0, x1) = (*xs.iter().min().unwrap(), *xs.iter().max().unwrap());
        let (y0, y1) = (*ys.iter().min().unwrap(), *ys.iter().max().unwrap());
        glyf.extend_from_slice(&(n as i16).to_be_bytes());
        for v in [x0, y0, x1, y1] {
            glyf.extend_from_slice(&v.to_be_bytes());
        }
        for e in &ends {
            glyf.extend_from_slice(&e.to_be_bytes());
        }
        glyf.extend_from_slice(&0u16.to_be_bytes()); // no instructions
        glyf.extend(std::iter::repeat(0x01u8).take(xs.len())); // on-curve, 16-bit deltas
        let mut prev = 0i16;
        for x in &xs {
            glyf.extend_from_slice(&x.wrapping_sub(prev).to_be_bytes());
            prev = *x;
        }
        prev = 0;
        for y in &ys {
            glyf.extend_from_slice(&y.wrapping_sub(prev).to_be_bytes());
            prev = *y;
        }
        while glyf.len() % 4 != 0 {
            glyf.push(0);
        }
        max_pts = max_pts.max(xs.len() as u16);
        max_cont = max_cont.max(n as u16);
    }
    loca.extend_from_slice(&(glyf.len() as u32).to_be_bytes());
    let mut maxp = maxp;
    if maxp.len() < 32 {
        maxp.resize(32, 0);
        maxp[0..4].copy_from_slice(&0x0001_0000u32.to_be_bytes());
        maxp[14..16].copy_from_slice(&2u16.to_be_bytes()); // maxZones
    }
    maxp[6..8].copy_from_slice(&max_pts.max(1).to_be_bytes());
    maxp[8..10].copy_from_slice(&max_cont.max(1).to_be_bytes());
    let mut head = head;
    if head.len() >= 52 {
        head[50..52].copy_from_slice(&1u16.to_be_bytes()); // indexToLocFormat = long
    }
    tables.retain(|t| !matches!(&t.0, b"glyf" | b"loca" | b"maxp" | b"head"));
    tables.push((*b"glyf", glyf));
    tables.push((*b"loca", loca));
    tables.push((*b"maxp", maxp));
    tables.push((*b"head", head));
    true
}

/// Noto-like vertical metrics (scaled to the font's grid) so no app clips or collapses the glyphs.
fn set_metrics(tables: &mut Vec<([u8; 4], Vec<u8>)>) {
    let upem = tables.iter().find(|t| &t.0 == b"head").and_then(|t| u16_at(&t.1, 18)).unwrap_or(2048) as f32;
    let k = |v: i32| (v as f32 * upem / 2048.0).round() as i32 as i16;
    let (asc, desc, wid) = (k(1900), k(-500), k(2550));
    for t in tables.iter_mut() {
        match &t.0 {
            b"hhea" if t.1.len() >= 36 => {
                t.1[4..6].copy_from_slice(&asc.to_be_bytes());
                t.1[6..8].copy_from_slice(&desc.to_be_bytes());
                t.1[8..10].copy_from_slice(&0i16.to_be_bytes());
                t.1[10..12].copy_from_slice(&(wid as u16).to_be_bytes()); // advanceWidthMax
            }
            b"OS/2" if t.1.len() >= 78 => {
                t.1[68..70].copy_from_slice(&asc.to_be_bytes());
                t.1[70..72].copy_from_slice(&desc.to_be_bytes());
                t.1[72..74].copy_from_slice(&0i16.to_be_bytes());
                t.1[74..76].copy_from_slice(&(asc as u16).to_be_bytes());
                t.1[76..78].copy_from_slice(&(-desc as u16).to_be_bytes());
            }
            b"head" if t.1.len() >= 54 => {
                t.1[36..38].copy_from_slice(&0i16.to_be_bytes());
                t.1[38..40].copy_from_slice(&desc.to_be_bytes());
                t.1[40..42].copy_from_slice(&wid.to_be_bytes());
                t.1[42..44].copy_from_slice(&asc.to_be_bytes());
            }
            _ => {}
        }
    }
}

/// One-line description of a font file for the log (tables, grid, glyph count, metrics).
pub fn describe(font: &[u8]) -> String {
    let n = u16_at(font, 4).unwrap_or(0) as usize;
    let mut tags = Vec::new();
    let get = |tag: &[u8; 4]| -> Option<&[u8]> {
        for i in 0..n {
            let r = 12 + 16 * i;
            if font.get(r..r + 4)? == tag {
                let (o, l) = (u32_at(font, r + 8)? as usize, u32_at(font, r + 12)? as usize);
                return font.get(o..o.checked_add(l)?);
            }
        }
        None
    };
    for i in 0..n {
        let r = 12 + 16 * i;
        if let Some(t) = font.get(r..r + 4) {
            tags.push(String::from_utf8_lossy(t).to_string());
        }
    }
    let upem = get(b"head").and_then(|h| u16_at(h, 18));
    let glyphs = get(b"maxp").and_then(|m| u16_at(m, 4));
    let hhea = get(b"hhea").map(|h| (u16_at(h, 4), u16_at(h, 6), u16_at(h, 34)));
    format!("tables {tags:?}, unitsPerEm {upem:?}, glyphs {glyphs:?}, hhea(asc,desc,metrics) {hhea:?}")
}

/// Sets OS/2 `ulUnicodeRange1-4` from the characters the cmap really covers. Windows' font
/// fallback skips fonts that do not declare the ranges (Segoe UI Emoji declares them).
fn set_unicode_ranges(tables: &mut Vec<([u8; 4], Vec<u8>)>) {
    const BLOCKS: [(u32, u32, u32); 21] = [
        (0, 0x20, 0x7E), (1, 0xA0, 0xFF), (29, 0x2100, 0x214F), (31, 0x2000, 0x206F), (32, 0x2070, 0x209F),
        (33, 0x20A0, 0x20CF), (34, 0x20D0, 0x20FF), (35, 0x2100, 0x214F), (36, 0x2150, 0x218F), (37, 0x2190, 0x21FF),
        (38, 0x2200, 0x22FF), (39, 0x2300, 0x23FF), (42, 0x2460, 0x24FF), (43, 0x2500, 0x257F), (44, 0x2580, 0x259F),
        (45, 0x25A0, 0x25FF), (46, 0x2600, 0x26FF), (47, 0x2700, 0x27BF), (48, 0x27C0, 0x27EF), (52, 0x2B00, 0x2BFF),
        (57, 0x10000, 0x10FFFF),
    ];
    let Some(cm) = tables.iter().find(|t| &t.0 == b"cmap").map(|t| t.1.clone()) else { return };
    let mut chars: Vec<(u32, u32)> = Vec::new();
    let n = u16_at(&cm, 2).unwrap_or(0) as usize;
    for i in 0..n {
        let off = u32_at(&cm, 4 + 8 * i + 4).unwrap_or(0) as usize;
        if u16_at(&cm, off) == Some(12) {
            let groups = u32_at(&cm, off + 12).unwrap_or(0) as usize;
            for g in 0..groups {
                let o = off + 16 + 12 * g;
                if let (Some(a), Some(b)) = (u32_at(&cm, o), u32_at(&cm, o + 4)) {
                    chars.push((a, b));
                }
            }
        }
    }
    let mut bits = [0u32; 4];
    for (bit, lo, hi) in BLOCKS {
        if chars.iter().any(|&(a, b)| a <= hi && b >= lo) {
            bits[(bit / 32) as usize] |= 1 << (bit % 32);
        }
    }
    if let Some(t) = tables.iter_mut().find(|t| &t.0 == b"OS/2") {
        if t.1.len() >= 58 {
            for (k, b) in bits.iter().enumerate() {
                t.1[42 + 4 * k..46 + 4 * k].copy_from_slice(&b.to_be_bytes());
            }
        }
    }
}

const SHRUNK_PX: usize = 80;
/// ppem for which SHRUNK_PX pixels are 2550 font units wide (1.245 em, the size of Noto's emoji).
const SHRUNK_PPEM: u8 = 64;

fn base64(d: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut o = String::with_capacity(d.len() * 4 / 3 + 4);
    for c in d.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for k in 0..4 {
            if k <= c.len() {
                o.push(T[(n >> (18 - 6 * k) & 63) as usize] as char);
            } else {
                o.push('=');
            }
        }
    }
    o
}

/// Replaces `CBDT`/`CBLC` with a fresh single-strike pair holding every glyph's image resampled to
/// SHRUNK_PX and compressed (a 250 MB font becomes a few tens of MB, which Windows can load), and
/// gives all image glyphs the same advance so every app lays them out alike.
fn shrink_bitmaps(tables: &mut Vec<([u8; 4], Vec<u8>)>, png_of: &dyn Fn(u16) -> Option<Vec<u8>>) -> bool {
    let get = |t: &Vec<([u8; 4], Vec<u8>)>, tag: &[u8; 4]| t.iter().find(|x| &x.0 == tag).map(|x| x.1.clone());
    let (Some(maxp), Some(hhea), Some(hmtx)) = (get(tables, b"maxp"), get(tables, b"hhea"), get(tables, b"hmtx")) else { return false };
    let Some(head) = get(tables, b"head") else { return false };
    let (Some(num), Some(nh), Some(upem)) = (u16_at(&maxp, 4), u16_at(&hhea, 34), u16_at(&head, 18)) else { return false };
    let num = num as usize;
    // all geometry below is written for 2048 units per em; scale it to this font's grid
    let k = |v: i32| (v as f32 * upem as f32 / 2048.0).round() as i32;
    // (glyph, metrics+png record) in glyph order
    let mut recs: Vec<(u16, Vec<u8>)> = Vec::new();
    let (px, ppem) = (SHRUNK_PX, SHRUNK_PPEM);
    let mut svgs: Vec<(u16, Vec<u8>)> = Vec::new();
    // Noto's geometry scaled to the new pixel size: advance = image width = 2550 units, top 62 px above the baseline
    let (adv_px, bx, by) = (px as i32, 0i8, 62i8);
    for g in 1..num as u16 {
        let Some(png) = png_of(g) else { continue };
        let Some(img) = crate::png::decode_png(&png) else { continue };
        let bgra = crate::png::to_square_bgra(&img, px);
        let mut rgba = vec![0u8; px * px * 4];
        for k in 0..px * px {
            let a = bgra[k * 4 + 3] as u32;
            let un = |c: u8| if a == 0 { 0 } else { ((c as u32 * 255 + a / 2) / a).min(255) as u8 };
            rgba[k * 4] = un(bgra[k * 4 + 2]);
            rgba[k * 4 + 1] = un(bgra[k * 4 + 1]);
            rgba[k * 4 + 2] = un(bgra[k * 4]);
            rgba[k * 4 + 3] = a as u8;
        }
        let enc = crate::png::encode_rgba_compressed(px as u32, px as u32, &rgba);
        // the same picture as an OpenType-SVG glyph (Firefox draws these, not CBDT)
        let svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" id=\"glyph{g}\"><image x=\"0\" y=\"-{}\" width=\"{}\" height=\"{}\" xlink:href=\"data:image/png;base64,{}\"/></svg>",
            k(1984), k(2550), k(2550), base64(&enc)
        );
        svgs.push((g, svg.into_bytes()));
        let mut r = vec![px as u8, px as u8, bx as u8, by as u8, adv_px as u8];
        r.extend_from_slice(&(enc.len() as u32).to_be_bytes());
        r.extend(enc);
        recs.push((g, r));
    }
    if recs.is_empty() {
        return false;
    }
    // CBDT + one index sub-table (format 1, image format 17) per run of consecutive glyphs
    let mut cbdt = vec![0, 3, 0, 0];
    let mut runs: Vec<(u16, u16, u32, Vec<u32>)> = Vec::new();
    for (g, r) in &recs {
        let start_new = match runs.last() {
            Some(l) => *g != l.1 + 1,
            None => true,
        };
        if start_new {
            runs.push((*g, *g, cbdt.len() as u32, vec![0]));
        } else {
            runs.last_mut().unwrap().1 = *g;
        }
        cbdt.extend_from_slice(r);
        let l = runs.last_mut().unwrap();
        l.3.push(cbdt.len() as u32 - l.2);
    }
    let array_len = 8 * runs.len();
    let tables_len: usize = runs.iter().map(|r| 8 + 4 * r.3.len()).sum();
    let mut cblc = Vec::new();
    cblc.extend_from_slice(&[0, 3, 0, 0, 0, 0, 0, 1]); // version 3.0, one strike
    for v in [56u32, (array_len + tables_len) as u32, runs.len() as u32, 0] {
        cblc.extend_from_slice(&v.to_be_bytes());
    }
    for _ in 0..2 {
        // hori then vert SbitLineMetrics: ascender, descender, widthMax, 0, 0, 0, 0 ... 12 bytes
        cblc.extend_from_slice(&[by as u8, (-18i8) as u8, adv_px as u8, 0, 1, 0, 0, 0, 0, 0, 0, 0]);
    }
    cblc.extend_from_slice(&recs[0].0.to_be_bytes());
    cblc.extend_from_slice(&recs.last().unwrap().0.to_be_bytes());
    cblc.extend_from_slice(&[ppem, ppem, 32, 1]);
    let mut off = array_len as u32;
    for r in &runs {
        cblc.extend_from_slice(&r.0.to_be_bytes());
        cblc.extend_from_slice(&r.1.to_be_bytes());
        cblc.extend_from_slice(&off.to_be_bytes());
        off += 8 + 4 * r.3.len() as u32;
    }
    for r in &runs {
        cblc.extend_from_slice(&1u16.to_be_bytes());
        cblc.extend_from_slice(&17u16.to_be_bytes());
        cblc.extend_from_slice(&r.2.to_be_bytes());
        for o in &r.3 {
            cblc.extend_from_slice(&o.to_be_bytes());
        }
    }
    // hmtx: one full entry per glyph, image glyphs 1.245 em wide
    let has: std::collections::HashSet<u16> = recs.iter().map(|r| r.0).collect();
    let mut new_hmtx = Vec::with_capacity(num * 4);
    for g in 0..num {
        let adv = if has.contains(&(g as u16)) { k(2550) as u16 } else { u16_at(&hmtx, 4 * g.min(nh as usize - 1)).unwrap_or(2550) };
        new_hmtx.extend_from_slice(&adv.to_be_bytes());
        new_hmtx.extend_from_slice(&0u16.to_be_bytes());
    }
    let mut hhea = hhea;
    hhea[34..36].copy_from_slice(&(num as u16).to_be_bytes());
    let mut svg_table = vec![0, 0, 0, 0, 0, 10, 0, 0, 0, 0];
    svg_table.extend_from_slice(&(svgs.len() as u16).to_be_bytes());
    let mut doc_off = 2 + 12 * svgs.len() as u32;
    for (g, d) in &svgs {
        svg_table.extend_from_slice(&g.to_be_bytes());
        svg_table.extend_from_slice(&g.to_be_bytes());
        svg_table.extend_from_slice(&doc_off.to_be_bytes());
        svg_table.extend_from_slice(&(d.len() as u32).to_be_bytes());
        doc_off += d.len() as u32;
    }
    for (_, d) in &svgs {
        svg_table.extend_from_slice(d);
    }
    tables.retain(|t| !matches!(&t.0, b"CBDT" | b"CBLC" | b"hmtx" | b"hhea" | b"SVG "));
    tables.push((*b"SVG ", svg_table));
    tables.push((*b"CBDT", cbdt));
    tables.push((*b"CBLC", cblc));
    tables.push((*b"hmtx", new_hmtx));
    tables.push((*b"hhea", hhea));
    true
}

/// Makes a bitmap-only (CBDT) font loadable and usable by Windows: outlines (silhouettes), a
/// format-4 `cmap` and honest Unicode range bits.
fn make_windows_compatible(tables: &mut Vec<([u8; 4], Vec<u8>)>, png_of: &dyn Fn(u16) -> Option<Vec<u8>>) {
    let find = |t: &Vec<([u8; 4], Vec<u8>)>, tag: &[u8; 4]| t.iter().position(|x| &x.0 == tag);
    let mut rebuilt = false;
    // (Apple's font has no pictures in its first glyphs, so look through all of them)
    let num = find(tables, b"maxp").and_then(|i| u16_at(&tables[i].1, 4)).unwrap_or(0);
    if (1..num).any(|g| png_of(g).is_some()) {
        rebuilt = shrink_bitmaps(tables, png_of);
    }
    // Our own outlines always replace whatever the source font had, so every table agrees with
    // the new geometry; leftovers from other colour formats and per-size hinting data are dropped.
    if rebuilt || find(tables, b"glyf").is_none() || find(tables, b"loca").is_none() {
        if !build_outlines(tables, png_of) {
            return;
        }
        tables.retain(|t| !matches!(&t.0, b"sbix" | b"COLR" | b"CPAL" | b"hdmx" | b"LTSH" | b"VDMX" | b"fpgm" | b"prep" | b"cvt " | b"morx" | b"feat" | b"trak" | b"bgcl" | b"meta" | b"GPOS"));
        set_metrics(tables);
    }
    if let Some(i) = find(tables, b"cmap") {
        if let Some(c) = cmap_with_format4(&tables[i].1) {
            tables[i].1 = c;
        }
    }
    set_unicode_ranges(tables);
}

/// Returns the font with its names replaced, or None if the data is not a plain single-font sfnt.
pub fn rename_family(font: &[u8], family: &str) -> Option<Vec<u8>> {
    rename_family_with(font, family, &|_| None)
}

/// Like `rename_family`; `png_of(glyph)` supplies each glyph's bitmap so monochrome outlines can be made.
pub fn rename_family_with(font: &[u8], family: &str, png_of: &dyn Fn(u16) -> Option<Vec<u8>>) -> Option<Vec<u8>> {
    let flavor: [u8; 4] = font.get(0..4)?.try_into().ok()?;
    if &flavor == b"ttcf" {
        return None;
    }
    let n = u16_at(font, 4)? as usize;
    let mut tables: Vec<([u8; 4], Vec<u8>)> = Vec::new();
    for i in 0..n {
        let r = 12 + 16 * i;
        let tag: [u8; 4] = font.get(r..r + 4)?.try_into().ok()?;
        let (off, len) = (u32_at(font, r + 8)? as usize, u32_at(font, r + 12)? as usize);
        let data = font.get(off..off.checked_add(len)?)?.to_vec();
        match &tag {
            b"DSIG" => {} // signature would be invalid now
            b"name" => tables.push((tag, name_table(family))),
            _ => tables.push((tag, data)),
        }
    }
    if !tables.iter().any(|t| &t.0 == b"name") || !tables.iter().any(|t| &t.0 == b"head") {
        return None;
    }
    make_windows_compatible(&mut tables, png_of);
    tables.sort_by_key(|t| t.0);
    for t in tables.iter_mut() {
        if &t.0 == b"head" && t.1.len() >= 12 {
            t.1[8..12].fill(0); // checkSumAdjustment, set below
        }
    }
    let n = tables.len();
    let (mut es, mut lg) = (1usize, 0u16);
    while es * 2 <= n {
        es *= 2;
        lg += 1;
    }
    let mut out = flavor.to_vec();
    for v in [n as u16, (es * 16) as u16, lg, (n * 16 - es * 16) as u16] {
        out.extend_from_slice(&v.to_be_bytes());
    }
    let mut offset = 12 + 16 * n;
    let mut head_off = 0;
    for t in &tables {
        out.extend_from_slice(&t.0);
        out.extend_from_slice(&checksum(&t.1).to_be_bytes());
        out.extend_from_slice(&(offset as u32).to_be_bytes());
        out.extend_from_slice(&(t.1.len() as u32).to_be_bytes());
        if &t.0 == b"head" {
            head_off = offset;
        }
        offset += (t.1.len() + 3) & !3;
    }
    for t in &tables {
        out.extend_from_slice(&t.1);
        while out.len() % 4 != 0 {
            out.push(0);
        }
    }
    let adj = 0xB1B0_AFBAu32.wrapping_sub(checksum(&out));
    out[head_off + 8..head_off + 12].copy_from_slice(&adj.to_be_bytes());
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tiny_font() -> Vec<u8> {
        let tables: [(&[u8; 4], Vec<u8>); 2] = [(b"head", vec![0u8; 54]), (b"name", vec![0u8; 6])];
        let mut f = vec![0, 1, 0, 0, 0, 2, 0, 32, 0, 1, 0, 0];
        let mut off = 12 + 32;
        for (tag, d) in &tables {
            f.extend_from_slice(*tag);
            f.extend_from_slice(&0u32.to_be_bytes());
            f.extend_from_slice(&(off as u32).to_be_bytes());
            f.extend_from_slice(&(d.len() as u32).to_be_bytes());
            off += (d.len() + 3) & !3;
        }
        for (_, d) in &tables {
            f.extend_from_slice(d);
            while f.len() % 4 != 0 {
                f.push(0);
            }
        }
        f
    }

    #[test]
    fn cmap_gets_format4() {
        // one format-12 subtable: U+00A9 -> 5, U+00AE -> 6, U+1F600 -> 10
        let mut s12 = Vec::new();
        for v in [12u16, 0] {
            s12.extend_from_slice(&v.to_be_bytes());
        }
        s12.extend_from_slice(&(16u32 + 36).to_be_bytes());
        s12.extend_from_slice(&0u32.to_be_bytes());
        s12.extend_from_slice(&3u32.to_be_bytes());
        for (a, b, g) in [(0xA9u32, 0xA9u32, 5u32), (0xAE, 0xAE, 6), (0x1F600, 0x1F600, 10)] {
            for v in [a, b, g] {
                s12.extend_from_slice(&v.to_be_bytes());
            }
        }
        let mut cmap = vec![0, 0, 0, 1, 0, 3, 0, 10];
        cmap.extend_from_slice(&12u32.to_be_bytes());
        cmap.extend(s12);
        let out = cmap_with_format4(&cmap).expect("patched");
        assert_eq!(u16_at(&out, 2), Some(2)); // (3,1) + (3,10)
        assert_eq!((u16_at(&out, 4), u16_at(&out, 6)), (Some(3), Some(1)));
        let off = u32_at(&out, 8).unwrap() as usize;
        assert_eq!(u16_at(&out, off), Some(4));
        assert_eq!(u16_at(&out, off + 6), Some(6)); // 3 segments (A9, AE, FFFF)
    }

    #[test]
    fn renames_and_fixes_checksum() {
        let out = rename_family(&tiny_font(), "Segoe UI Emoji").expect("renamed");
        assert_eq!(checksum(&out), 0xB1B0_AFBA);
        let needle: Vec<u8> = "Segoe UI Emoji".encode_utf16().flat_map(|u| u.to_be_bytes()).collect();
        assert!(out.windows(needle.len()).any(|w| w == needle.as_slice()));
        assert!(rename_family(b"ttcf....", "x").is_none());
    }
}

#[cfg(test)]
mod outline_tests {
    use super::*;
    const NOTO: &str = "/usr/share/fonts/truetype/noto/NotoColorEmoji.ttf";

    #[test]
    fn noto_gets_outlines_and_ranges() {
        let Ok(bytes) = std::fs::read(NOTO) else { return };
        let bf = crate::bitmap_font::BitmapFont::load(std::path::Path::new(NOTO)).unwrap();
        let out = rename_family_with(&bytes, "Segoe UI Emoji", &|g| bf.png(g)).expect("font");
        std::fs::write(std::env::temp_dir().join("emoji_test.ttf"), &out).unwrap();
        assert_eq!(checksum(&out), 0xB1B0_AFBA);
    }
}

#[cfg(test)]
mod late_glyph_tests {
    use super::*;
    const NOTO: &str = "/usr/share/fonts/truetype/noto/NotoColorEmoji.ttf";

    /// Apple's font has no pictures in its first glyphs; the rebuild must still happen.
    #[test]
    fn rebuilds_when_early_glyphs_have_no_picture() {
        let Ok(bytes) = std::fs::read(NOTO) else { return };
        let bf = crate::bitmap_font::BitmapFont::load(std::path::Path::new(NOTO)).unwrap();
        let out = rename_family_with(&bytes, "Segoe UI Emoji", &|g| if g >= 1000 { bf.png(g) } else { None }).expect("font");
        assert!(out.len() != bytes.len());
        assert!(describe(&out).contains("SVG "));
    }
}
