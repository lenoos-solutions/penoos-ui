//! Test-only builders for small font programs, so every parser is tested on bytes it made.

use super::cff_names::STANDARD_STRINGS;

/// A deterministic linear congruential generator for fuzz-style tests.
pub(crate) struct Lcg(u64);

impl Lcg {
    pub(crate) fn new(seed: u64) -> Self {
        Lcg(seed)
    }

    pub(crate) fn next_u32(&mut self) -> u32 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) as u32
    }

    pub(crate) fn below(&mut self, n: usize) -> usize {
        self.next_u32() as usize % n.max(1)
    }
}

/// Calls `check` on `rounds` mutations of `seed`: byte flips, truncations and random tails.
pub(crate) fn fuzz(seed: &[u8], rounds: usize, mut check: impl FnMut(&[u8])) {
    let mut rng = Lcg::new(0x5eed);
    for _ in 0..rounds {
        let mut bytes = seed.to_vec();
        match rng.below(3) {
            0 => {
                for _ in 0..1 + rng.below(8) {
                    let at = rng.below(bytes.len());
                    bytes[at] = rng.next_u32() as u8;
                }
            }
            1 => bytes.truncate(rng.below(bytes.len() + 1)),
            _ => {
                let at = rng.below(bytes.len());
                for b in bytes.iter_mut().skip(at) {
                    *b = rng.next_u32() as u8;
                }
            }
        }
        check(&bytes);
    }
}

fn pad4(out: &mut Vec<u8>) {
    while !out.len().is_multiple_of(4) {
        out.push(0);
    }
}

/// A TrueType glyph: contours of `(x, y, on_curve)` points, or a composite of one component.
pub(crate) struct TtGlyph {
    contours: Vec<Vec<(i16, i16, bool)>>,
    component: Option<(u16, i16, i16, i16)>,
}

impl TtGlyph {
    /// A triangle from (0, 0) to (500, 700).
    pub(crate) fn triangle() -> Self {
        Self {
            contours: vec![vec![(0, 0, true), (500, 0, true), (250, 700, true)]],
            component: None,
        }
    }

    /// One contour with an off-curve control point at (500, 1000).
    pub(crate) fn quad() -> Self {
        Self {
            contours: vec![vec![(0, 0, true), (500, 1000, false), (1000, 0, true)]],
            component: None,
        }
    }

    /// A composite of glyph `gid` moved by (`dx`, `dy`) and scaled by `scale` (in 2.14 units).
    pub(crate) fn composite(gid: u16, dx: i16, dy: i16, scale: i16) -> Self {
        Self {
            contours: Vec::new(),
            component: Some((gid, dx, dy, scale)),
        }
    }

    fn bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        if let Some((gid, dx, dy, scale)) = self.component {
            out.extend_from_slice(&(-1i16).to_be_bytes());
            out.extend_from_slice(&[0; 8]);
            // ARG_1_AND_2_ARE_WORDS | ARGS_ARE_XY_VALUES | WE_HAVE_A_SCALE
            out.extend_from_slice(&(0x0001u16 | 0x0002 | 0x0008).to_be_bytes());
            out.extend_from_slice(&gid.to_be_bytes());
            out.extend_from_slice(&dx.to_be_bytes());
            out.extend_from_slice(&dy.to_be_bytes());
            out.extend_from_slice(&scale.to_be_bytes());
            return out;
        }
        let points: Vec<(i16, i16, bool)> = self.contours.iter().flatten().copied().collect();
        let (mut x0, mut y0, mut x1, mut y1) = (i16::MAX, i16::MAX, i16::MIN, i16::MIN);
        for &(x, y, _) in &points {
            (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
        }
        if points.is_empty() {
            return out;
        }
        out.extend_from_slice(&(self.contours.len() as i16).to_be_bytes());
        for v in [x0, y0, x1, y1] {
            out.extend_from_slice(&v.to_be_bytes());
        }
        let mut end = 0u16;
        for contour in &self.contours {
            end += contour.len() as u16;
            out.extend_from_slice(&(end - 1).to_be_bytes());
        }
        out.extend_from_slice(&0u16.to_be_bytes());
        for &(_, _, on) in &points {
            out.push(u8::from(on));
        }
        let (mut px, mut py) = (0i16, 0i16);
        for &(x, _, _) in &points {
            out.extend_from_slice(&(x - px).to_be_bytes());
            px = x;
        }
        for &(_, y, _) in &points {
            out.extend_from_slice(&(y - py).to_be_bytes());
            py = y;
        }
        out
    }
}

/// A complete sfnt file with the tables `tables`, each given by its tag.
pub(crate) fn sfnt(tables: &[(&[u8; 4], Vec<u8>)]) -> Vec<u8> {
    let mut out = vec![0, 1, 0, 0];
    out.extend_from_slice(&(tables.len() as u16).to_be_bytes());
    out.extend_from_slice(&[0; 6]);
    let mut offset = 12 + 16 * tables.len();
    let mut body = Vec::new();
    for (tag, data) in tables {
        out.extend_from_slice(*tag);
        out.extend_from_slice(&[0; 4]);
        out.extend_from_slice(&(offset as u32).to_be_bytes());
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        body.extend_from_slice(data);
        pad4(&mut body);
        offset = 12 + 16 * tables.len() + body.len();
    }
    out.extend(body);
    out
}

/// A TrueType file: glyph 0 is empty, then `glyphs` in order from glyph 1, with a short `loca`
/// and a format 4 `cmap` that maps each `(code, glyph)` pair.
pub(crate) fn truetype(glyphs: &[TtGlyph], cmap: &[(u32, u16)]) -> Vec<u8> {
    let mut glyf = Vec::new();
    let mut loca = vec![0u16, 0];
    for glyph in glyphs {
        glyf.extend(glyph.bytes());
        pad4(&mut glyf);
        loca.push((glyf.len() / 2) as u16);
    }
    let loca_bytes: Vec<u8> = loca.iter().flat_map(|v| v.to_be_bytes()).collect();

    let mut head = vec![0u8; 54];
    head[18..20].copy_from_slice(&1000u16.to_be_bytes());
    head[50..52].copy_from_slice(&0i16.to_be_bytes());
    let mut maxp = vec![0u8; 6];
    maxp[0..4].copy_from_slice(&0x0000_5000u32.to_be_bytes());
    maxp[4..6].copy_from_slice(&((glyphs.len() + 1) as u16).to_be_bytes());

    let mut pairs: Vec<(u16, u16)> = cmap.iter().map(|&(c, g)| (c as u16, g)).collect();
    pairs.sort_unstable();
    let segments: Vec<(u16, u16, i16, Option<u16>)> = pairs
        .iter()
        .map(|&(c, g)| (c, c, (g as i32 - c as i32) as i16, None))
        .collect();
    let mut cmap_table = vec![0, 0, 0, 1, 0, 3, 0, 1, 0, 0, 0, 12];
    cmap_table.extend(cmap4(&segments));

    sfnt(&[
        (b"head", head),
        (b"maxp", maxp),
        (b"loca", loca_bytes),
        (b"glyf", glyf),
        (b"cmap", cmap_table),
    ])
}

/// A format 4 `cmap` subtable. Each segment is `(start, end, delta, glyphs)`: with `glyphs`
/// the codes map to consecutive glyphs from it (through `idRangeOffset`), else `code + delta`.
pub(crate) fn cmap4(segments: &[(u16, u16, i16, Option<u16>)]) -> Vec<u8> {
    let mut all = segments.to_vec();
    all.push((0xFFFF, 0xFFFF, 1, None));
    let count = all.len();
    let mut glyph_array = Vec::new();
    let mut range_offsets = Vec::new();
    for (i, &(start, end, _, glyphs)) in all.iter().enumerate() {
        match glyphs {
            Some(first) => {
                let cumulative = glyph_array.len() / 2;
                range_offsets.push((2 * (count - i) + 2 * cumulative) as u16);
                for code in start..=end {
                    glyph_array.extend((first + (code - start)).to_be_bytes());
                }
            }
            None => range_offsets.push(0),
        }
    }
    let mut out = Vec::new();
    let length = 16 + 8 * count + glyph_array.len();
    out.extend_from_slice(&4u16.to_be_bytes());
    out.extend_from_slice(&(length as u16).to_be_bytes());
    out.extend_from_slice(&[0; 2]);
    out.extend_from_slice(&((count * 2) as u16).to_be_bytes());
    out.extend_from_slice(&[0; 6]);
    for &(_, end, _, _) in &all {
        out.extend_from_slice(&end.to_be_bytes());
    }
    out.extend_from_slice(&[0; 2]);
    for &(start, _, _, _) in &all {
        out.extend_from_slice(&start.to_be_bytes());
    }
    for &(_, _, delta, glyphs) in &all {
        let delta = if glyphs.is_some() { 0 } else { delta };
        out.extend_from_slice(&delta.to_be_bytes());
    }
    for offset in range_offsets {
        out.extend_from_slice(&offset.to_be_bytes());
    }
    out.extend(glyph_array);
    out
}

/// A Type 2 charstring operand: one byte when small, else `28` and a word.
pub(crate) fn t2_num(v: i32) -> Vec<u8> {
    if (-107..=107).contains(&v) {
        vec![(v + 139) as u8]
    } else {
        let mut out = vec![28];
        out.extend_from_slice(&(v as i16).to_be_bytes());
        out
    }
}

/// A Type 1 charstring operand: one byte when small, `247` to `254` for medium, else `255` and
/// a full word.
pub(crate) fn t1_num(v: i32) -> Vec<u8> {
    match v {
        -107..=107 => vec![(v + 139) as u8],
        108..=1131 => {
            let w = v - 108;
            vec![(w / 256 + 247) as u8, (w % 256) as u8]
        }
        -1131..=-108 => {
            let w = -v - 108;
            vec![(w / 256 + 251) as u8, (w % 256) as u8]
        }
        _ => {
            let mut out = vec![255];
            out.extend_from_slice(&v.to_be_bytes());
            out
        }
    }
}

fn index(items: &[Vec<u8>]) -> Vec<u8> {
    let mut out = (items.len() as u16).to_be_bytes().to_vec();
    if items.is_empty() {
        return out;
    }
    out.push(4);
    let mut offset = 1u32;
    out.extend_from_slice(&offset.to_be_bytes());
    for item in items {
        offset += item.len() as u32;
        out.extend_from_slice(&offset.to_be_bytes());
    }
    for item in items {
        out.extend_from_slice(item);
    }
    out
}

/// A CFF font with one name, glyph 0 `.notdef`, then `names` for glyphs 1 and up. Names that are
/// standard strings use their SID, others go in the String INDEX. Subroutines are `local` and
/// `global`; the Private DICT has no width operands.
pub(crate) fn cff(
    charstrings: &[Vec<u8>],
    names: &[&str],
    local: &[Vec<u8>],
    global: &[Vec<u8>],
) -> Vec<u8> {
    let mut custom = Vec::new();
    let mut sids = Vec::new();
    for name in names {
        match STANDARD_STRINGS.iter().position(|s| s == name) {
            Some(sid) => sids.push(sid as u16),
            None => {
                custom.push(name.as_bytes().to_vec());
                sids.push((391 + custom.len() - 1) as u16);
            }
        }
    }
    let name_index = index(&[b"Test".to_vec()]);
    let top_len = index(&[vec![0; 23]]).len();
    let string_index = index(&custom);
    let global_index = index(global);
    let mut charset = vec![0u8];
    for sid in &sids {
        charset.extend_from_slice(&sid.to_be_bytes());
    }
    let charstring_at = 4 + name_index.len() + top_len + string_index.len() + global_index.len();
    let charstring_index = index(charstrings);
    let charset_at = charstring_at + charstring_index.len();
    let private_at = charset_at + charset.len();
    let private_len = 6;
    let local_at = private_at + private_len;

    let mut top = Vec::new();
    for (value, op) in [(charset_at, 15u8), (charstring_at, 17)] {
        top.push(29);
        top.extend_from_slice(&(value as u32).to_be_bytes());
        top.push(op);
    }
    top.push(29);
    top.extend_from_slice(&(private_len as u32).to_be_bytes());
    top.push(29);
    top.extend_from_slice(&(private_at as u32).to_be_bytes());
    top.push(18);
    let top_index = index(&[top]);
    debug_assert_eq!(top_index.len(), top_len);

    let mut private = vec![29];
    private.extend_from_slice(&((local_at - private_at) as u32).to_be_bytes());
    private.push(19);

    let mut out = vec![1, 0, 4, 4];
    out.extend(name_index);
    out.extend(top_index);
    out.extend(string_index);
    out.extend(global_index);
    out.extend(charstring_index);
    out.extend(charset);
    out.extend(private);
    out.extend(index(local));
    out
}

/// A CID-keyed CFF font: glyph `g` has CID `cids[g]` (`cids[0]` is ignored, as glyph 0 is
/// `.notdef`), and one font dictionary with no subroutines covers every glyph.
pub(crate) fn cid_cff(charstrings: &[Vec<u8>], cids: &[u16]) -> Vec<u8> {
    let top = |charset: usize, charstring: usize, fd_array: usize, fd_select: usize| {
        let mut out = Vec::new();
        for _ in 0..3 {
            out.push(29);
            out.extend_from_slice(&0u32.to_be_bytes());
        }
        out.extend([12, 30]);
        for (value, op) in [
            (charset, vec![15]),
            (charstring, vec![17]),
            (fd_array, vec![12, 36]),
            (fd_select, vec![12, 37]),
        ] {
            out.push(29);
            out.extend_from_slice(&(value as u32).to_be_bytes());
            out.extend(op);
        }
        out
    };
    let name_index = index(&[b"Test".to_vec()]);
    let top_len = index(&[top(0, 0, 0, 0)]).len();
    let charstring_at = 4 + name_index.len() + top_len + 2 + 2;
    let charstring_index = index(charstrings);
    let charset_at = charstring_at + charstring_index.len();
    let mut charset = vec![0u8];
    for cid in &cids[1..] {
        charset.extend_from_slice(&cid.to_be_bytes());
    }
    let fd_select_at = charset_at + charset.len();
    let mut fd_select = vec![0u8];
    fd_select.extend(vec![0u8; charstrings.len()]);
    let fd_array_at = fd_select_at + fd_select.len();
    let private_at = fd_array_at + index(&[vec![0; 11]]).len();
    let mut fd_dict = vec![29];
    fd_dict.extend_from_slice(&0u32.to_be_bytes());
    fd_dict.push(29);
    fd_dict.extend_from_slice(&(private_at as u32).to_be_bytes());
    fd_dict.push(18);

    let mut out = vec![1, 0, 4, 4];
    out.extend(name_index);
    out.extend(index(&[top(
        charset_at,
        charstring_at,
        fd_array_at,
        fd_select_at,
    )]));
    out.extend(index(&[]));
    out.extend(index(&[]));
    out.extend(charstring_index);
    out.extend(charset);
    out.extend(fd_select);
    out.extend(index(&[fd_dict]));
    out
}

/// Encrypts `plain` with the Type 1 cipher and key `key`, after `skip` random-looking bytes.
pub(crate) fn encrypt(plain: &[u8], key: u16, skip: usize) -> Vec<u8> {
    let mut r = key;
    let mut out = Vec::new();
    let mut input = vec![0u8; skip];
    input.extend_from_slice(plain);
    for p in input {
        let c = p ^ (r >> 8) as u8;
        r = (u16::from(c))
            .wrapping_add(r)
            .wrapping_mul(52845)
            .wrapping_add(22719);
        out.push(c);
    }
    out
}

/// A Type 1 font. `charstrings` are `(name, plain charstring)`, `subrs` are plain subroutines,
/// and `binary` picks binary over hex eexec. With `pfb`, the file is in PFB segments. `matrix` is
/// the FontMatrix as written, for example `[0.001 0 0 0.001 0 0]`.
pub(crate) fn type1(
    charstrings: &[(&str, Vec<u8>)],
    subrs: &[Vec<u8>],
    binary: bool,
    pfb: bool,
    matrix: &str,
) -> Vec<u8> {
    let clear = format!(
        "%!PS-AdobeFont-1.0: Test\n/FontMatrix {matrix} readonly def\n\
         /Encoding StandardEncoding def\ncurrentfile eexec\n"
    )
    .into_bytes();
    let mut private = b"dup /Private 8 dict dup begin\n/lenIV 4 def\n/Subrs ".to_vec();
    private.extend(format!("{} array\n", subrs.len()).bytes());
    for (i, subr) in subrs.iter().enumerate() {
        let enc = encrypt(subr, 4330, 4);
        private.extend(format!("dup {i} {} RD ", enc.len()).bytes());
        private.extend(enc);
        private.extend(b" NP\n");
    }
    private.extend(b"ND\n2 index /CharStrings ");
    private.extend(format!("{} dict dup begin\n", charstrings.len()).bytes());
    for (name, plain) in charstrings {
        let enc = encrypt(plain, 4330, 4);
        private.extend(format!("/{name} {} RD ", enc.len()).bytes());
        private.extend(enc);
        private.extend(b" ND\n");
    }
    private.extend(b"end\nend\nreadonly put\nnoaccess put\ndup /FontName get exch definefont pop\nmark currentfile closefile\n");

    let mut cipher = encrypt(&private, 55665, 4);
    if !binary {
        cipher = cipher
            .iter()
            .flat_map(|b| format!("{b:02x}").into_bytes())
            .collect();
        cipher.extend(b"\n");
    }
    if !pfb {
        let mut out = clear;
        out.extend(cipher);
        return out;
    }
    let mut out = Vec::new();
    for (kind, data) in [(1u8, clear), (2u8, cipher)] {
        out.extend_from_slice(&[0x80, kind]);
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend(data);
    }
    out.extend_from_slice(&[0x80, 3]);
    out
}
