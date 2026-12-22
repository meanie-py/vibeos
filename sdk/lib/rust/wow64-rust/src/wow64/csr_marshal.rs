//! Table-driven widening of CSR request bodies for 32-bit guests, and narrowing of the
//! replies. The rows are generated from clang's layouts (`csr_layout.rs`, see
//! tools/vibeos-codegen/src/csr_layout.rs); nothing here knows a struct. Slices only, no
//! unsafe: wow64_manual.rs owns the raw message pointers and hands in bounded views.
//! wow64-rust cannot build for the host, so these tests run inside vibeos-codegen's
//! (`csr_layout::runtime`), which includes this file and the table by path.
use super::csr_layout::{
    CsrLayout, CSR_APIS, CSR_CODE, CSR_CONNECT, CSR_COPY, CSR_HANDLE, CSR_POINTEES, CSR_PTR,
    CSR_PTR_STRUCT, CSR_SWORD,
};

/// The layout of an API's request body, if the table converts it field by field.
pub fn api(key: u32) -> Option<&'static CsrLayout> {
    let i = CSR_APIS.binary_search_by_key(&key, |l| l.key).ok()?;
    Some(&CSR_APIS[i]).filter(|l| !l.opaque)
}

/// True when the table lists the API but copies it verbatim (a stub server API, or a
/// struct the generator could not split); wow64 still says so on serial.
pub fn api_is_opaque(key: u32) -> bool {
    CSR_APIS
        .binary_search_by_key(&key, |l| l.key)
        .is_ok_and(|i| CSR_APIS[i].opaque)
}

/// The connection-info layout a server expects at connect, by ServerId.
pub fn connect(server: u32) -> Option<&'static CsrLayout> {
    CSR_CONNECT.iter().find(|l| l.key == server && !l.opaque)
}

fn get(b: &[u8], o: usize, n: usize) -> Option<&[u8]> {
    b.get(o..o.checked_add(n)?)
}

fn get32(b: &[u8], o: usize) -> Option<u32> {
    Some(u32::from_le_bytes(get(b, o, 4)?.try_into().ok()?))
}

fn get64(b: &[u8], o: usize) -> Option<u64> {
    Some(u64::from_le_bytes(get(b, o, 8)?.try_into().ok()?))
}

fn put(b: &mut [u8], o: usize, v: &[u8]) -> Option<()> {
    b.get_mut(o..o.checked_add(v.len())?)?.copy_from_slice(v);
    Some(())
}

/// Widen a 32-bit body into `b64`, zeroing it first so padding is a deliberate zero.
/// Returns how many non-null guest code addresses (`CSR_CODE`) it forwarded, or None when
/// either view is shorter than the layout. A code address is zero-extended like a pointer:
/// csrss starts it with CreateRemoteThread (a console CtrlRoutine), and the target's loader
/// turns a thread whose start lies in no native image into a 32-bit guest thread
/// (ntdll `LdrpDivertWow64Thread`), so the guest's own handlers run.
pub fn widen(l: &CsrLayout, b32: &[u8], b64: &mut [u8]) -> Option<u32> {
    let b32 = b32.get(..l.size32 as usize)?;
    let b64 = b64.get_mut(..l.size64 as usize)?;
    b64.fill(0);
    let mut dropped = 0;
    for f in l.fields {
        let (o32, o64) = (f.o32 as usize, f.o64 as usize);
        match f.kind {
            CSR_COPY => put(b64, o64, get(b32, o32, f.len as usize)?)?,
            CSR_HANDLE | CSR_SWORD => {
                put(b64, o64, &(get32(b32, o32)? as i32 as i64).to_le_bytes())?
            }
            CSR_PTR | CSR_PTR_STRUCT => put(b64, o64, &u64::from(get32(b32, o32)?).to_le_bytes())?,
            CSR_CODE => {
                let v = get32(b32, o32)?;
                put(b64, o64, &u64::from(v).to_le_bytes())?;
                dropped += u32::from(v != 0);
            }
            _ => return None,
        }
    }
    Some(dropped)
}

/// Narrow a 64-bit reply body back into the guest's. Pointer-width values truncate; a
/// guest code address is left as the guest wrote it.
pub fn narrow(l: &CsrLayout, b64: &[u8], b32: &mut [u8]) -> Option<()> {
    let b64 = b64.get(..l.size64 as usize)?;
    let b32 = b32.get_mut(..l.size32 as usize)?;
    for f in l.fields {
        let (o32, o64) = (f.o32 as usize, f.o64 as usize);
        match f.kind {
            CSR_COPY => put(b32, o32, get(b64, o64, f.len as usize)?)?,
            CSR_HANDLE | CSR_SWORD | CSR_PTR | CSR_PTR_STRUCT => {
                put(b32, o32, &(get64(b64, o64)? as u32).to_le_bytes())?
            }
            CSR_CODE => {}
            _ => return None,
        }
    }
    Some(())
}

/// The pointer field at 32-bit body offset `o32`: its 64-bit body offset (how a capture
/// buffer's PointerOffsetArray entry is re-aimed), and the layout of the struct it points
/// at when that struct must be widened rather than copied.
pub fn ptr_slot(l: &CsrLayout, o32: usize) -> Option<(usize, Option<&'static CsrLayout>)> {
    let f = l
        .fields
        .iter()
        .find(|f| (f.kind == CSR_PTR || f.kind == CSR_PTR_STRUCT) && f.o32 as usize == o32)?;
    let pointee = match f.kind {
        CSR_PTR_STRUCT => Some(CSR_POINTEES.get(f.len as usize)?),
        _ => None,
    };
    Some((f.o64 as usize, pointee))
}

/// One datum of a capture buffer: where it starts in the guest's data area and in ours,
/// its guest length, and the layout it is widened by (None: copied).
#[derive(Clone, Copy, Default)]
pub struct CsrItem {
    pub d32: u32,
    pub d64: u32,
    pub len32: u32,
    pub layout: Option<&'static CsrLayout>,
}

/// Lay a capture buffer's data out for the host. `items[..n]` arrive with `d32` and
/// `layout` set, one per pointer the message aims into the data. A datum at 0 is added
/// when none starts there, so each byte belongs to exactly one item, which runs to the
/// next one's start; a datum widened by a layout pushes everything after it up, by a
/// multiple of 8 so the rest keeps its alignment. `items` needs room for one more entry.
/// Returns (item count, host data length).
pub fn plan(items: &mut [CsrItem], n: usize, len32: u32) -> Option<(usize, u32)> {
    let mut n = n;
    if !items[..n].iter().any(|i| i.d32 == 0) {
        *items.get_mut(n)? = CsrItem::default();
        n += 1;
    }
    let v = &mut items[..n];
    v.sort_unstable_by_key(|i| i.d32);
    // Two pointers at one datum must agree on how to convert it.
    let mut m = 0;
    for k in 0..v.len() {
        if m > 0 && v[m - 1].d32 == v[k].d32 {
            match (v[m - 1].layout, v[k].layout) {
                (Some(a), Some(b)) if !core::ptr::eq(a, b) => return None,
                (None, Some(b)) => v[m - 1].layout = Some(b),
                _ => {}
            }
            continue;
        }
        v[m] = v[k];
        m += 1;
    }
    let mut shift = 0u32;
    for k in 0..m {
        let end = if k + 1 < m { v[k + 1].d32 } else { len32 };
        if v[k].d32 > end {
            return None;
        }
        v[k].len32 = end - v[k].d32;
        v[k].d64 = v[k].d32 + shift;
        if let Some(l) = v[k].layout {
            if v[k].len32 < l.size32 as u32 {
                return None;
            }
            shift += (l.size64 as u32 - l.size32 as u32 + 7) & !7;
        }
    }
    Some((m, len32 + shift))
}

/// Where the guest's data offset `d32` landed: a datum's start, or any byte of a copied one.
pub fn map(items: &[CsrItem], d32: u32) -> Option<u32> {
    let i = items
        .iter()
        .find(|i| i.d32 == d32 || (i.d32 < d32 && d32 < i.d32 + i.len32))?;
    (i.layout.is_none() || d32 == i.d32).then_some(i.d64 + (d32 - i.d32))
}

/// Guest data -> host data, by a `plan`. Returns the forwarded code addresses, as `widen`.
pub fn widen_data(items: &[CsrItem], d32: &[u8], d64: &mut [u8]) -> Option<u32> {
    d64.fill(0);
    let mut dropped = 0;
    for i in items {
        let (a, b, n) = (i.d32 as usize, i.d64 as usize, i.len32 as usize);
        let src = get(d32, a, n)?;
        match i.layout {
            Some(l) => {
                let (s32, s64) = (l.size32 as usize, l.size64 as usize);
                dropped += widen(l, src, d64.get_mut(b..)?)?;
                put(d64, b + s64, &src[s32..])?;
            }
            None => put(d64, b, src)?,
        }
    }
    Some(dropped)
}

/// Host data -> guest data, by the same `plan`: what the server wrote, in guest layout.
pub fn narrow_data(items: &[CsrItem], d64: &[u8], d32: &mut [u8]) -> Option<()> {
    for i in items {
        let (a, b, n) = (i.d32 as usize, i.d64 as usize, i.len32 as usize);
        match i.layout {
            Some(l) => {
                let (s32, s64) = (l.size32 as usize, l.size64 as usize);
                narrow(l, d64.get(b..)?, d32.get_mut(a..)?)?;
                put(d32, a + s32, get(d64, b + s64, n - s32)?)?;
            }
            None => put(d32, a, get(d64, b, n)?)?,
        }
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::super::csr_layout::CsrField;
    use super::*;

    const L: CsrLayout = CsrLayout {
        key: 1,
        name: "test",
        size32: 20,
        size64: 40,
        opaque: false,
        fields: &[
            CsrField {
                o32: 0,
                o64: 0,
                len: 0,
                kind: CSR_HANDLE,
            },
            CsrField {
                o32: 4,
                o64: 8,
                len: 0,
                kind: CSR_PTR,
            },
            CsrField {
                o32: 8,
                o64: 16,
                len: 4,
                kind: CSR_COPY,
            },
            CsrField {
                o32: 12,
                o64: 24,
                len: 0,
                kind: CSR_CODE,
            },
            CsrField {
                o32: 16,
                o64: 32,
                len: 0,
                kind: CSR_SWORD,
            },
        ],
    };

    #[test]
    fn widen_then_narrow_round_trips_every_kind() {
        let mut b32 = [0u8; 20];
        b32[0..4].copy_from_slice(&0xffff_fffeu32.to_le_bytes()); // pseudo-handle -2
        b32[4..8].copy_from_slice(&0x8000_1000u32.to_le_bytes()); // high guest pointer
        b32[8..12].copy_from_slice(&0x1234_5678u32.to_le_bytes());
        b32[12..16].copy_from_slice(&0x0040_1000u32.to_le_bytes()); // guest CtrlRoutine
        b32[16..20].copy_from_slice(&(-5i32).to_le_bytes());
        let mut b64 = [0xaau8; 40];
        assert_eq!(widen(&L, &b32, &mut b64), Some(1));
        assert_eq!(get64(&b64, 0), Some(0xffff_ffff_ffff_fffe)); // sign-extended
        assert_eq!(get64(&b64, 8), Some(0x8000_1000)); // zero-extended
        assert_eq!(get32(&b64, 16), Some(0x1234_5678));
        assert_eq!(get64(&b64, 24), Some(0x0040_1000)); // the guest CtrlRoutine, for consrv
        assert_eq!(get64(&b64, 32), Some(-5i64 as u64));
        assert_eq!(get32(&b64, 20), Some(0)); // padding is a deliberate zero

        let mut back = b32;
        back[0..12].fill(0);
        back[16..20].fill(0);
        narrow(&L, &b64, &mut back).unwrap();
        assert_eq!(back, b32);
        assert_eq!(ptr_slot(&L, 4).map(|s| s.0), Some(8));
        assert!(ptr_slot(&L, 0).is_none()); // a handle is not a capture pointer
    }

    #[test]
    fn short_views_are_refused_not_overrun() {
        assert_eq!(widen(&L, &[0; 19], &mut [0; 40]), None);
        assert_eq!(widen(&L, &[0; 20], &mut [0; 39]), None);
        assert_eq!(narrow(&L, &[0; 39], &mut [0; 20]), None);
    }

    #[test]
    fn capture_data_widens_a_struct_datum_and_moves_the_rest_up() {
        // Data: 8 bytes of text at 0, an L (20 -> 40 bytes) at 8, 6 more bytes at 28.
        let mut items = [CsrItem::default(); 4];
        items[0] = CsrItem {
            d32: 28,
            ..Default::default()
        };
        items[1] = CsrItem {
            d32: 8,
            layout: Some(&L),
            ..Default::default()
        };
        let (n, len64) = plan(&mut items, 2, 34).unwrap();
        assert_eq!((n, len64), (3, 34 + 24)); // a datum at 0 was added; 20 bytes of growth -> 24
        let it = &items[..n];
        assert_eq!(map(it, 0), Some(0));
        assert_eq!(map(it, 5), Some(5));
        assert_eq!(map(it, 8), Some(8));
        assert_eq!(map(it, 12), None); // inside a widened struct: no single host byte
        assert_eq!(map(it, 28), Some(52));
        assert_eq!(map(it, 31), Some(55));

        let mut d32 = [0u8; 34];
        d32[..8].copy_from_slice(b"guestTxt");
        d32[8..12].copy_from_slice(&0xffff_fffeu32.to_le_bytes()); // L's handle
        d32[16..20].copy_from_slice(&0x1234_5678u32.to_le_bytes()); // L's copied word
        d32[28..34].copy_from_slice(b"tail!!");
        let mut d64 = [0xaau8; 58];
        assert_eq!(widen_data(it, &d32, &mut d64), Some(0));
        assert_eq!(&d64[..8], b"guestTxt");
        assert_eq!(get64(&d64, 8), Some(0xffff_ffff_ffff_fffe));
        assert_eq!(get32(&d64, 24), Some(0x1234_5678));
        assert_eq!(&d64[52..58], b"tail!!");

        // The server answers in host layout; the guest gets its own layout back.
        d64[24..28].copy_from_slice(&0x0bad_f00du32.to_le_bytes());
        let mut back = d32;
        narrow_data(it, &d64, &mut back).unwrap();
        assert_eq!(get32(&back, 16), Some(0x0bad_f00d));
        assert_eq!(&back[28..34], b"tail!!");
        assert_eq!(&back[..8], b"guestTxt");
    }

    #[test]
    fn a_datum_too_short_for_its_layout_is_refused() {
        let mut items = [CsrItem::default(); 3];
        items[0] = CsrItem {
            d32: 0,
            layout: Some(&L),
            ..Default::default()
        };
        assert!(plan(&mut items, 1, 19).is_none());
        items[0] = CsrItem {
            d32: 0,
            layout: Some(&L),
            ..Default::default()
        };
        assert!(plan(&mut items, 1, 20).is_some());
    }

    #[test]
    fn a_32_bit_cmd_s_console_apis_all_have_field_rows() {
        // Every CONSRV api one 32-bit cmd sent, counted on serial before this table existed.
        for key in [
            0x20200, 0x20208, 0x2020b, 0x20211, 0x2021d, 0x2021e, 0x20223, 0x2023f, 0x20251,
        ] {
            assert!(api(key).is_some(), "{key:#x} has no field row");
        }
        assert!(connect(2).is_some_and(|c| c.size32 == 1592 && c.size64 == 1664));
        // AllocConsole's start info is a struct datum, widened in the capture buffer.
        let (_, start) = ptr_slot(api(0x20224).unwrap(), 0).unwrap();
        assert!(start.is_some_and(|s| s.size32 == 252 && s.size64 == 296));
        // A stub server api is listed, and copied verbatim by design.
        assert!(api(0x2024d).is_none() && api_is_opaque(0x2024d));
    }

    #[test]
    fn generated_rows_are_sorted_and_inside_their_structs() {
        assert!(CSR_APIS.windows(2).all(|w| w[0].key < w[1].key));
        for l in CSR_APIS.iter().chain(CSR_CONNECT).chain(CSR_POINTEES) {
            for f in l.fields {
                let (n32, n64) = match f.kind {
                    CSR_COPY => (f.len, f.len),
                    _ => (4, 8),
                };
                assert!(
                    f.o32 + n32 <= l.size32,
                    "{}: field at {} past i386 size",
                    l.name,
                    f.o32
                );
                assert!(
                    f.o64 + n64 <= l.size64,
                    "{}: field at {} past amd64 size",
                    l.name,
                    f.o64
                );
                assert!(f.kind != CSR_PTR_STRUCT || (f.len as usize) < CSR_POINTEES.len());
            }
        }
    }
}
