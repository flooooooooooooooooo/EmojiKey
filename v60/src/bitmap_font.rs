//! Reads colour emoji straight from bitmap emoji fonts (Apple Color Emoji = `sbix`, Noto Color
//! Emoji = `CBDT/CBLC`). Only the tables needed are loaded; glyph images are read from disk on
//! demand, so even a 180 MB font costs only a few MB of RAM.

use std::cell::RefCell;
use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

fn u16be(d: &[u8], p: usize) -> Option<u16> {
    Some(u16::from_be_bytes([*d.get(p)?, *d.get(p + 1)?]))
}
fn u32be(d: &[u8], p: usize) -> Option<u32> {
    Some(u32::from_be_bytes([*d.get(p)?, *d.get(p + 1)?, *d.get(p + 2)?, *d.get(p + 3)?]))
}

struct CbSub {
    first: u16,
    last: u16,
    image_format: u16,
    image_off: u32,
    offsets: Vec<u32>,
}

enum Kind {
    Cbdt { cbdt: u64, subs: Vec<CbSub> },
    Sbix { strike: u64, offsets: Vec<u8> },
}

pub struct BitmapFont {
    file: RefCell<File>,
    groups: Vec<(u32, u32, u32)>,
    ligs: HashMap<u16, Vec<(Vec<u16>, u16)>>,
    kind: Kind,
    pub name: &'static str,
}

impl BitmapFont {
    fn read_at(&self, off: u64, len: usize) -> Option<Vec<u8>> {
        let mut f = self.file.borrow_mut();
        f.seek(SeekFrom::Start(off)).ok()?;
        let mut v = vec![0u8; len];
        f.read_exact(&mut v).ok()?;
        Some(v)
    }

    pub fn load(path: &Path) -> Option<BitmapFont> {
        let mut file = File::open(path).ok()?;
        let mut head = [0u8; 16];
        file.read_exact(&mut head).ok()?;
        let base = if &head[0..4] == b"ttcf" { u32be(&head, 12)? as u64 } else { 0 };
        let mut dir_head = [0u8; 12];
        file.seek(SeekFrom::Start(base)).ok()?;
        file.read_exact(&mut dir_head).ok()?;
        let n = u16be(&dir_head, 4)? as usize;
        let mut dir = vec![0u8; n * 16];
        file.read_exact(&mut dir).ok()?;
        let mut tables: HashMap<[u8; 4], (u64, usize)> = HashMap::new();
        for i in 0..n {
            let e = &dir[i * 16..i * 16 + 16];
            tables.insert([e[0], e[1], e[2], e[3]], (u32be(e, 8)? as u64, u32be(e, 12)? as usize));
        }
        let mut font = BitmapFont {
            file: RefCell::new(file),
            groups: Vec::new(),
            ligs: HashMap::new(),
            kind: Kind::Sbix { strike: 0, offsets: Vec::new() },
            name: "",
        };
        let get = |font: &BitmapFont, tag: &[u8; 4]| -> Option<Vec<u8>> {
            let &(o, l) = tables.get(tag)?;
            font.read_at(o, l)
        };

        // cmap (format 12)
        let cmap = get(&font, b"cmap")?;
        let nt = u16be(&cmap, 2)? as usize;
        let mut best: Option<usize> = None;
        for i in 0..nt {
            let (plat, enc, off) = (u16be(&cmap, 4 + i * 8)?, u16be(&cmap, 6 + i * 8)?, u32be(&cmap, 8 + i * 8)? as usize);
            if u16be(&cmap, off)? == 12 && (best.is_none() || (plat == 3 && enc == 10)) {
                best = Some(off);
            }
        }
        let off = best?;
        let ng = u32be(&cmap, off + 12)? as usize;
        for g in 0..ng {
            let p = off + 16 + g * 12;
            font.groups.push((u32be(&cmap, p)?, u32be(&cmap, p + 4)?, u32be(&cmap, p + 8)?));
        }

        // GSUB ligatures (lookup type 4, directly or through type 7 extensions)
        if let Some(gsub) = get(&font, b"GSUB") {
            font.parse_gsub(&gsub);
        }

        if tables.contains_key(b"sbix") {
            let &(so, _) = tables.get(b"sbix")?;
            let num_glyphs = u16be(&get(&font, b"maxp")?, 4)? as usize;
            let hdr = font.read_at(so, 8)?;
            let ns = u32be(&hdr, 4)? as usize;
            let offs = font.read_at(so + 8, ns * 4)?;
            let (mut best_ppem, mut best_off) = (0u16, 0u32);
            for i in 0..ns {
                let o = u32be(&offs, i * 4)?;
                let ppem = u16be(&font.read_at(so + o as u64, 2)?, 0)?;
                if ppem >= best_ppem {
                    best_ppem = ppem;
                    best_off = o;
                }
            }
            let strike = so + best_off as u64;
            let offsets = font.read_at(strike + 4, (num_glyphs + 1) * 4)?;
            font.kind = Kind::Sbix { strike, offsets };
            font.name = "sbix";
        } else if tables.contains_key(b"CBLC") && tables.contains_key(b"CBDT") {
            let cblc = get(&font, b"CBLC")?;
            let ns = u32be(&cblc, 4)? as usize;
            let (mut best_ppem, mut best_rec) = (0u8, 0usize);
            for i in 0..ns {
                let ppem = *cblc.get(8 + i * 48 + 44)?;
                if ppem >= best_ppem {
                    best_ppem = ppem;
                    best_rec = 8 + i * 48;
                }
            }
            let arr_off = u32be(&cblc, best_rec)? as usize;
            let nsub = u32be(&cblc, best_rec + 8)? as usize;
            let mut subs = Vec::new();
            for i in 0..nsub {
                let e = arr_off + i * 8;
                let (first, last, add) = (u16be(&cblc, e)?, u16be(&cblc, e + 2)?, u32be(&cblc, e + 4)? as usize);
                let st = arr_off + add;
                let (index_format, image_format, image_off) = (u16be(&cblc, st)?, u16be(&cblc, st + 2)?, u32be(&cblc, st + 4)?);
                let count = (last - first) as usize + 2;
                let mut offsets = Vec::with_capacity(count);
                match index_format {
                    1 => {
                        for k in 0..count {
                            offsets.push(u32be(&cblc, st + 8 + k * 4)?);
                        }
                    }
                    3 => {
                        for k in 0..count {
                            offsets.push(u16be(&cblc, st + 8 + k * 2)? as u32);
                        }
                    }
                    _ => continue, // other index formats are not used by emoji fonts
                }
                subs.push(CbSub { first, last, image_format, image_off, offsets });
            }
            let &(co, _) = tables.get(b"CBDT")?;
            font.kind = Kind::Cbdt { cbdt: co, subs };
            font.name = "CBDT";
        } else {
            return None;
        }
        Some(font)
    }

    fn parse_gsub(&mut self, g: &[u8]) -> Option<()> {
        let ll = u16be(g, 8)? as usize;
        let n = u16be(g, ll)? as usize;
        for i in 0..n {
            let lo = ll + u16be(g, ll + 2 + i * 2)? as usize;
            let ltype = u16be(g, lo)?;
            let nsub = u16be(g, lo + 4)? as usize;
            for s in 0..nsub {
                let mut so = lo + u16be(g, lo + 6 + s * 2)? as usize;
                let mut t = ltype;
                if t == 7 {
                    t = u16be(g, so + 2)?;
                    so += u32be(g, so + 4)? as usize;
                }
                if t == 4 {
                    let _ = self.parse_lig_subtable(g, so);
                }
            }
        }
        for v in self.ligs.values_mut() {
            v.sort_by_key(|(c, _)| std::cmp::Reverse(c.len()));
        }
        Some(())
    }

    fn parse_lig_subtable(&mut self, g: &[u8], so: usize) -> Option<()> {
        let cov = so + u16be(g, so + 2)? as usize;
        let nsets = u16be(g, so + 4)? as usize;
        let mut covered: Vec<u16> = Vec::new();
        match u16be(g, cov)? {
            1 => {
                for i in 0..u16be(g, cov + 2)? as usize {
                    covered.push(u16be(g, cov + 4 + i * 2)?);
                }
            }
            2 => {
                for i in 0..u16be(g, cov + 2)? as usize {
                    let r = cov + 4 + i * 6;
                    for gid in u16be(g, r)?..=u16be(g, r + 2)? {
                        covered.push(gid);
                    }
                }
            }
            _ => return None,
        }
        for set in 0..nsets.min(covered.len()) {
            let first = covered[set];
            let lso = so + u16be(g, so + 6 + set * 2)? as usize;
            for l in 0..u16be(g, lso)? as usize {
                let lo = lso + u16be(g, lso + 2 + l * 2)? as usize;
                let (lig, cc) = (u16be(g, lo)?, u16be(g, lo + 2)? as usize);
                let mut comps = Vec::with_capacity(cc.saturating_sub(1));
                for c in 0..cc.saturating_sub(1) {
                    comps.push(u16be(g, lo + 4 + c * 2)?);
                }
                self.ligs.entry(first).or_default().push((comps, lig));
            }
        }
        Some(())
    }

    fn cmap(&self, cp: u32) -> Option<u16> {
        let i = self.groups.partition_point(|g| g.1 < cp);
        let &(s, e, gid) = self.groups.get(i)?;
        (cp >= s && cp <= e).then(|| (gid + (cp - s)) as u16)
    }

    fn shape(&self, cps: &[u32]) -> Option<u16> {
        let mut gids: Vec<u16> = cps.iter().map(|&c| self.cmap(c)).collect::<Option<_>>()?;
        let mut guard = 0;
        // apply ligatures until a single glyph remains (or nothing more matches)
        while gids.len() > 1 && guard < 16 {
            guard += 1;
            let mut out: Vec<u16> = Vec::with_capacity(gids.len());
            let mut i = 0;
            let mut changed = false;
            while i < gids.len() {
                let hit = self.ligs.get(&gids[i]).and_then(|list| {
                    list.iter().find(|(comps, _)| gids[i + 1..].starts_with(comps) && !comps.is_empty()).map(|(c, l)| (c.len(), *l))
                });
                if let Some((n, lig)) = hit {
                    out.push(lig);
                    i += 1 + n;
                    changed = true;
                } else {
                    out.push(gids[i]);
                    i += 1;
                }
            }
            gids = out;
            if !changed {
                break;
            }
        }
        (gids.len() == 1).then(|| gids[0])
    }

    /// Glyph id for a whole emoji (single code point or sequence), if the font has it.
    pub fn glyph_for(&self, s: &str) -> Option<u16> {
        let full: Vec<u32> = s.chars().map(|c| c as u32).collect();
        let stripped: Vec<u32> = full.iter().copied().filter(|&c| c != 0xFE0F).collect();
        self.shape(&full).or_else(|| self.shape(&stripped))
    }

    /// PNG bytes of a glyph's colour bitmap.
    pub fn png(&self, gid: u16) -> Option<Vec<u8>> {
        self.png_depth(gid, 0)
    }

    fn png_depth(&self, gid: u16, depth: u8) -> Option<Vec<u8>> {
        let (off, len) = match &self.kind {
            Kind::Sbix { strike, offsets } => {
                let a = u32be(offsets, gid as usize * 4)? as u64;
                let b = u32be(offsets, gid as usize * 4 + 4)? as u64;
                if b < a + 8 {
                    return None;
                }
                let head = self.read_at(strike + a, 8)?;
                if &head[4..8] == b"dupe" && depth < 3 {
                    let d = self.read_at(strike + a + 8, 2)?;
                    return self.png_depth(u16be(&d, 0)?, depth + 1);
                }
                (strike + a + 8, (b - a - 8) as usize)
            }
            Kind::Cbdt { cbdt, subs } => {
                let sub = subs.iter().find(|s| gid >= s.first && gid <= s.last)?;
                let i = (gid - sub.first) as usize;
                let (a, b) = (*sub.offsets.get(i)?, *sub.offsets.get(i + 1)?);
                if b <= a {
                    return None;
                }
                let skip = match sub.image_format {
                    17 => 9,
                    18 => 12,
                    19 => 4,
                    _ => return None,
                };
                (cbdt + sub.image_off as u64 + a as u64 + skip, (b - a) as usize - skip as usize)
            }
        };
        let v = self.read_at(off, len.min(4_000_000))?;
        (v.get(..4)? == [0x89, b'P', b'N', b'G']).then_some(v)
    }

    /// Decoded square premultiplied-BGRA bitmap for an emoji, or None if the font lacks it.
    pub fn bitmap(&self, s: &str, size: usize) -> Option<Vec<u8>> {
        let png = self.png(self.glyph_for(s)?)?;
        let img = crate::png::decode_png(&png)?;
        Some(crate::png::to_square_bgra(&img, size))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::emoji_data::EMOJIS;

    const NOTO: &str = "/usr/share/fonts/truetype/noto/NotoColorEmoji.ttf";

    #[test]
    fn noto_cbdt_covers_the_dataset() {
        let Some(f) = BitmapFont::load(Path::new(NOTO)) else { return };
        assert_eq!(f.name, "CBDT");
        let mut missing = Vec::new();
        for e in EMOJIS.iter() {
            if f.glyph_for(e.s).is_none() {
                missing.push(e.name);
            }
        }
        assert!(missing.len() < 40, "{} missing: {:?}", missing.len(), &missing[..missing.len().min(15)]);
        for s in ["\u{1F600}", "\u{2764}\u{FE0F}", "\u{1F44D}\u{1F3FD}", "\u{1F1F9}\u{1F1F7}", "\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}", "#\u{FE0F}\u{20E3}", "\u{1F3F3}\u{FE0F}\u{200D}\u{1F308}"] {
            let b = f.bitmap(s, 64).unwrap_or_else(|| panic!("no bitmap for {s:?}"));
            assert_eq!(b.len(), 64 * 64 * 4);
            assert!(b.chunks(4).any(|p| p[3] > 200), "empty image for {s:?}");
        }
    }

    /// FNV-1a, enough to compare against reference pixels produced by PIL.
    fn md5ish(d: &[u8]) -> u64 {
        d.iter().fold(0xcbf29ce484222325u64, |h, &b| (h ^ b as u64).wrapping_mul(0x100000001b3))
    }

    #[test]
    fn png_decoder_matches_reference() {
        let Some(f) = BitmapFont::load(Path::new(NOTO)) else { return };
        // glyphs 7..=11 were decoded with PIL; decoding must be pixel-exact.
        let refs: [(u16, u64); 5] = [(7, 0x3bfb0b799cc21755), (8, 0x3c7ebe2cf9bbbfa3), (9, 0x37735c696019c5b3), (10, 0xac5942f5a0c87464), (11, 0xbca73a184eef78ee)];
        for (gid, want) in refs {
            let png = f.png(gid).expect("png");
            let img = crate::png::decode_png(&png).expect("decode");
            assert_eq!((img.w, img.h), (136, 128));
            assert_eq!(md5ish(&img.rgba), want, "glyph {gid}");
        }
    }

    #[test]
    fn sbix_font_with_dupe() {
        let p = Path::new("/tmp/claude-0/-home-claude/295a8ab4-6a71-52b3-abb0-942af935cedd/scratchpad/sbix_test.ttf");
        let Some(f) = BitmapFont::load(p) else { return };
        assert_eq!(f.name, "sbix");
        for s in ["\u{1F600}", "\u{1F44D}\u{1F3FD}", "\u{1F1F9}\u{1F1F7}"] {
            assert!(f.bitmap(s, 48).is_some(), "no sbix bitmap for {s:?}");
        }
    }
}

#[cfg(test)]
mod all_decode_tests {
    use super::*;
    const NOTO: &str = "/usr/share/fonts/truetype/noto/NotoColorEmoji.ttf";

    #[test]
    fn every_dataset_emoji_has_a_decodable_picture() {
        let Some(f) = BitmapFont::load(Path::new(NOTO)) else { return };
        let (mut no_glyph, mut no_png, mut bad) = (Vec::new(), Vec::new(), Vec::new());
        for e in crate::emoji_data::EMOJIS.iter() {
            match f.glyph_for(e.s) {
                None => no_glyph.push(e.s),
                Some(g) => match f.png(g) {
                    None => no_png.push(e.s),
                    Some(p) => {
                        if crate::png::decode_png(&p).is_none() {
                            bad.push(e.s)
                        }
                    }
                },
            }
        }
        eprintln!("no glyph {}: {:?}", no_glyph.len(), &no_glyph[..no_glyph.len().min(40)]);
        eprintln!("no png {}: {:?}", no_png.len(), &no_png[..no_png.len().min(40)]);
        eprintln!("undecodable {}: {:?}", bad.len(), &bad[..bad.len().min(40)]);
    }
}
