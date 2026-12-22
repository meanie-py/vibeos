use super::render::*;
use super::*;
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::PathBuf,
};
fn stage() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/marshal")
}
type Db = HashMap<String, Record>;
fn fixture() -> (
    Db,
    Db,
    HashMap<String, Proto>,
    Vec<String>,
    HashSet<String>,
    HashSet<String>,
) {
    let v: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(stage().join("fixture.json")).unwrap()).unwrap();
    (
        serde_json::from_value(v["db32"].clone()).unwrap(),
        serde_json::from_value(v["db64"].clone()).unwrap(),
        serde_json::from_value(v["protos"].clone()).unwrap(),
        serde_json::from_value(v["manual"].clone()).unwrap(),
        serde_json::from_value(v["linkable"].clone()).unwrap(),
        serde_json::from_value(v["hand"].clone()).unwrap(),
    )
}
#[test]
fn whole_generation_matches_python() {
    let (d32, d64, protos, manual, links, hand) = fixture();
    let g = generate(
        &d32,
        &d64,
        &protos,
        &manual,
        &links,
        &hand,
        "exports-input.txt",
    );
    assert_eq!(
        g.c,
        fs::read_to_string(stage().join("oracle-gen.txt")).unwrap()
    );
    assert_eq!((g.thunks, g.struct_pairs, g.skipped.len()), (2, 2, 5));
}
#[test]
fn callback_generation_matches_python() {
    let (d32, d64, _, _, _, _) = fixture();
    let g = generate_callback(&d32, &d64).unwrap();
    assert_eq!(
        g.c,
        fs::read_to_string(stage().join("oracle-out.txt")).unwrap()
    );
    assert_eq!(
        g.header,
        fs::read_to_string(stage().join("oracle-out-header.txt")).unwrap()
    );
    // 7 message/extra pairs + the 11 table-only HOOKPROC/EVENTPROC structs (CB_HOOK).
    assert_eq!((g.table_messages, g.struct_pairs), (6, 18));
}
#[test]
fn failures_and_helpers() {
    let (d32, d64, p, _, _, _) = fixture();
    assert_eq!(element_size("BYTE[4]", &d32, 4), Some(4));
    assert_eq!(param_slots32(&p["NtFlat"].params[1], &d32), 2);
    assert!(is_deref_pointer("void *", &d32));
    assert!(!is_deref_pointer("HWND", &d32));
    assert!(flat_arg_exprs(&p["NtBig"], &d32).is_none());
    let mut no = d32.clone();
    no.remove("struct _DRAWITEMSTRUCT");
    assert!(generate_callback_with(&no, &d64, &[])
        .unwrap_err()
        .contains("DRAWITEMSTRUCT: not in layout dump"));
}
/// MENUBARINFO's two 1-bit BOOLs share one storage unit that only MOVES between the
/// 32- and 64-bit layouts (28 -> 40). The unit is an ordinary scalar to copy; before
/// bitfield units the whole struct was refused as SEMANTIC and its syscall
/// (NtUserGetMenuBarInfo) shipped with a pointer passed straight through.
#[test]
fn moved_bitfield_unit_is_marshalled_as_one_scalar() {
    let dump = |hm: usize, hw: usize, bits: usize, size: usize| {
        format!(
            "*** Dumping AST Record Layout\n         0 | struct tagRECT\n         0 |   LONG left\n         4 |   LONG top\n         8 |   LONG right\n        12 |   LONG bottom\n           | [sizeof=16, align=4]\n*** Dumping AST Record Layout\n         0 | struct tagMENUBARINFO\n         0 |   DWORD cbSize\n         4 |   struct tagRECT rcBar\n         {hm} |   HMENU hMenu\n         {hw} |   HWND hwndMenu\n    {bits}:0-0 |   BOOL fBarFocused\n    {bits}:1-1 |   BOOL fFocused\n           | [sizeof={size}, align=4]\n"
        )
    };
    let d32 = parse_layout_dump(&dump(20, 24, 28, 32));
    let d64 = parse_layout_dump(&dump(24, 32, 40, 48));
    let r32 = &d32["struct tagMENUBARINFO"];
    assert_eq!(r32.marshal_fields().len(), 5);
    assert_eq!(r32.marshal_fields()[4].name, "fBarFocused/fFocused");
    let v = diff_struct("struct tagMENUBARINFO", &d32, &d64);
    assert_eq!(v.cls, "WIDENING", "{}", v.detail);

    let (mut emitted, mut out) = (Emitted(Vec::new()), Vec::new());
    assert!(gen_struct_marshaller(r32, &d64["struct tagMENUBARINFO"], &d32, &d64, &mut emitted, &mut out));
    let c = out.join("\n");
    assert!(c.contains("WowAmCpy(d + 40, s + 28, 4); /* fBarFocused/fFocused */"), "{c}");
    assert!(c.contains("WowAmSx(d + 24, s + 20); /* hMenu */"), "{c}");

    // Bits that land differently are still refused.
    let mut shifted = d64.clone();
    shifted.get_mut("struct tagMENUBARINFO").unwrap().fields[5].bits = "2-2".into(); // fFocused, was 1-1
    assert_eq!(diff_struct("struct tagMENUBARINFO", &d32, &shifted).cls, "SEMANTIC");
}
#[test]
fn pointer_fields_zero_extend_and_handles_sign_extend() {
    for t in ["HWND", "HANDLE", "HMENU", "LPARAM", "LONG_PTR", "LRESULT", "DWORD"] {
        assert!(widens_signed(t), "{t} must sign-extend");
    }
    for t in [
        "PVOID", "LPVOID", "ULONG_PTR", "DWORD_PTR", "SIZE_T", "WPARAM", "LPWSTR", "PRECT",
        "BYTE *", "const WCHAR *", "struct _FOO *",
    ] {
        assert!(!widens_signed(t), "{t} must zero-extend");
    }
}

/// Every callback struct is a `CbLayout` field table walked by the safe `cb_down`/`cb_up`;
/// the Rust side has no unsafe fns (the C twin keeps its WowCbDown_/WowCbUp_ pairs).
#[test]
fn callback_tables_and_table_only_structs() {
    let (d32, d64, _, _, _, _) = fixture();
    let g = generate_callback_with(&d32, &d64, &["OUTER"]).unwrap();
    assert!(g.rs.contains("pub static WOW64_CB_LAYOUT__WINDOWPOS: CbLayout"), "{}", g.rs);
    assert!(!g.rs.contains("unsafe"), "{}", g.rs);
    assert!(g.rs.contains("Layout: &WOW64_CB_LAYOUT__WINDOWPOS }"), "{}", g.rs);
    assert!(g.rs.contains("pub fn Wow64CbFindMarshal(Msg: c_uint) -> Option<&'static WOW64_CB_MARSHAL>"));
    assert!(g.c.contains("void WowCbDown__WINDOWPOS("));
    assert!(g.rs.contains("pub static WOW64_CB_LAYOUT__OUTER: CbLayout"));
    assert!(g.rs.contains("kind: CbKind::Nested(&WOW64_CB_LAYOUT__INNER)"), "{}", g.rs);
    assert!(g.rs.contains("pub fn cb_down(l: &CbLayout"));
    assert!(generate_callback_with(&d32, &d64, &["NOSUCH"])
        .unwrap_err()
        .contains("NOSUCH: not in layout dump"));
}

/// The interpreter the generated tables run on, exactly as it ships in the prelude.
mod cb_layout {
    include!("render/_cb_layout_rs.txt");

    static INNER: CbLayout = CbLayout {
        size32: 4,
        size64: 8,
        fields: &[CbField { o32: 0, o64: 0, kind: CbKind::Ptr { signed: false, keep_on_up: false } }],
    };
    static OUTER: CbLayout = CbLayout {
        size32: 16,
        size64: 32,
        fields: &[
            CbField { o32: 0, o64: 0, kind: CbKind::Copy(4) },
            CbField { o32: 4, o64: 8, kind: CbKind::Ptr { signed: true, keep_on_up: false } },
            CbField { o32: 8, o64: 16, kind: CbKind::Ptr { signed: false, keep_on_up: true } },
            CbField { o32: 12, o64: 24, kind: CbKind::Nested(&INNER) },
        ],
    };

    #[test]
    fn down_narrows_and_up_widens_by_kind() {
        let mut s64 = [0u8; 32];
        s64[0..4].copy_from_slice(&7u32.to_le_bytes());
        s64[8..16].copy_from_slice(&(-1i64).to_le_bytes()); // HWND_TOPMOST
        s64[16..24].copy_from_slice(&0x1_2345_6789u64.to_le_bytes()); // a kernel pointer
        s64[24..32].copy_from_slice(&0xdead_beefu64.to_le_bytes());
        let mut d32 = [0xAAu8; 16];
        assert!(cb_down(&OUTER, &s64, &mut d32).is_some());
        assert_eq!(u32::from_le_bytes(d32[0..4].try_into().unwrap()), 7);
        assert_eq!(u32::from_le_bytes(d32[4..8].try_into().unwrap()), 0xffff_ffff);
        assert_eq!(u32::from_le_bytes(d32[8..12].try_into().unwrap()), 0x2345_6789);
        assert_eq!(u32::from_le_bytes(d32[12..16].try_into().unwrap()), 0xdead_beef);

        let mut back = s64;
        d32[0..4].copy_from_slice(&9u32.to_le_bytes());
        d32[8..12].copy_from_slice(&0u32.to_le_bytes()); // the guest scribbled on its copy
        d32[12..16].copy_from_slice(&0x8000_0000u32.to_le_bytes());
        assert!(cb_up(&OUTER, &d32, &mut back).is_some());
        assert_eq!(u32::from_le_bytes(back[0..4].try_into().unwrap()), 9);
        assert_eq!(i64::from_le_bytes(back[8..16].try_into().unwrap()), -1, "handles sign-extend");
        assert_eq!(u64::from_le_bytes(back[16..24].try_into().unwrap()), 0x1_2345_6789, "kept");
        assert_eq!(u64::from_le_bytes(back[24..32].try_into().unwrap()), 0x8000_0000, "zero-extend");
    }

    #[test]
    fn short_buffers_are_refused() {
        assert!(cb_down(&OUTER, &[0u8; 31], &mut [0u8; 16]).is_none());
        assert!(cb_down(&OUTER, &[0u8; 32], &mut [0u8; 15]).is_none());
        assert!(cb_up(&OUTER, &[0u8; 15], &mut [0u8; 32]).is_none());
        assert!(cb_up(&OUTER, &[0u8; 16], &mut [0u8; 31]).is_none());
    }
}
