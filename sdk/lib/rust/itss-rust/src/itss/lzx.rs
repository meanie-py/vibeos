use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut extra_bits: [UBYTE; 51] = [
    0 as ::core::ffi::c_int as UBYTE,
    0 as ::core::ffi::c_int as UBYTE,
    0 as ::core::ffi::c_int as UBYTE,
    0 as ::core::ffi::c_int as UBYTE,
    1 as ::core::ffi::c_int as UBYTE,
    1 as ::core::ffi::c_int as UBYTE,
    2 as ::core::ffi::c_int as UBYTE,
    2 as ::core::ffi::c_int as UBYTE,
    3 as ::core::ffi::c_int as UBYTE,
    3 as ::core::ffi::c_int as UBYTE,
    4 as ::core::ffi::c_int as UBYTE,
    4 as ::core::ffi::c_int as UBYTE,
    5 as ::core::ffi::c_int as UBYTE,
    5 as ::core::ffi::c_int as UBYTE,
    6 as ::core::ffi::c_int as UBYTE,
    6 as ::core::ffi::c_int as UBYTE,
    7 as ::core::ffi::c_int as UBYTE,
    7 as ::core::ffi::c_int as UBYTE,
    8 as ::core::ffi::c_int as UBYTE,
    8 as ::core::ffi::c_int as UBYTE,
    9 as ::core::ffi::c_int as UBYTE,
    9 as ::core::ffi::c_int as UBYTE,
    10 as ::core::ffi::c_int as UBYTE,
    10 as ::core::ffi::c_int as UBYTE,
    11 as ::core::ffi::c_int as UBYTE,
    11 as ::core::ffi::c_int as UBYTE,
    12 as ::core::ffi::c_int as UBYTE,
    12 as ::core::ffi::c_int as UBYTE,
    13 as ::core::ffi::c_int as UBYTE,
    13 as ::core::ffi::c_int as UBYTE,
    14 as ::core::ffi::c_int as UBYTE,
    14 as ::core::ffi::c_int as UBYTE,
    15 as ::core::ffi::c_int as UBYTE,
    15 as ::core::ffi::c_int as UBYTE,
    16 as ::core::ffi::c_int as UBYTE,
    16 as ::core::ffi::c_int as UBYTE,
    17 as ::core::ffi::c_int as UBYTE,
    17 as ::core::ffi::c_int as UBYTE,
    17 as ::core::ffi::c_int as UBYTE,
    17 as ::core::ffi::c_int as UBYTE,
    17 as ::core::ffi::c_int as UBYTE,
    17 as ::core::ffi::c_int as UBYTE,
    17 as ::core::ffi::c_int as UBYTE,
    17 as ::core::ffi::c_int as UBYTE,
    17 as ::core::ffi::c_int as UBYTE,
    17 as ::core::ffi::c_int as UBYTE,
    17 as ::core::ffi::c_int as UBYTE,
    17 as ::core::ffi::c_int as UBYTE,
    17 as ::core::ffi::c_int as UBYTE,
    17 as ::core::ffi::c_int as UBYTE,
    17 as ::core::ffi::c_int as UBYTE,
];

static mut position_base: [ULONG; 51] = [
    0 as ::core::ffi::c_int as ULONG,
    1 as ::core::ffi::c_int as ULONG,
    2 as ::core::ffi::c_int as ULONG,
    3 as ::core::ffi::c_int as ULONG,
    4 as ::core::ffi::c_int as ULONG,
    6 as ::core::ffi::c_int as ULONG,
    8 as ::core::ffi::c_int as ULONG,
    12 as ::core::ffi::c_int as ULONG,
    16 as ::core::ffi::c_int as ULONG,
    24 as ::core::ffi::c_int as ULONG,
    32 as ::core::ffi::c_int as ULONG,
    48 as ::core::ffi::c_int as ULONG,
    64 as ::core::ffi::c_int as ULONG,
    96 as ::core::ffi::c_int as ULONG,
    128 as ::core::ffi::c_int as ULONG,
    192 as ::core::ffi::c_int as ULONG,
    256 as ::core::ffi::c_int as ULONG,
    384 as ::core::ffi::c_int as ULONG,
    512 as ::core::ffi::c_int as ULONG,
    768 as ::core::ffi::c_int as ULONG,
    1024 as ::core::ffi::c_int as ULONG,
    1536 as ::core::ffi::c_int as ULONG,
    2048 as ::core::ffi::c_int as ULONG,
    3072 as ::core::ffi::c_int as ULONG,
    4096 as ::core::ffi::c_int as ULONG,
    6144 as ::core::ffi::c_int as ULONG,
    8192 as ::core::ffi::c_int as ULONG,
    12288 as ::core::ffi::c_int as ULONG,
    16384 as ::core::ffi::c_int as ULONG,
    24576 as ::core::ffi::c_int as ULONG,
    32768 as ::core::ffi::c_int as ULONG,
    49152 as ::core::ffi::c_int as ULONG,
    65536 as ::core::ffi::c_int as ULONG,
    98304 as ::core::ffi::c_int as ULONG,
    131072 as ::core::ffi::c_int as ULONG,
    196608 as ::core::ffi::c_int as ULONG,
    262144 as ::core::ffi::c_int as ULONG,
    393216 as ::core::ffi::c_int as ULONG,
    524288 as ::core::ffi::c_int as ULONG,
    655360 as ::core::ffi::c_int as ULONG,
    786432 as ::core::ffi::c_int as ULONG,
    917504 as ::core::ffi::c_int as ULONG,
    1048576 as ::core::ffi::c_int as ULONG,
    1179648 as ::core::ffi::c_int as ULONG,
    1310720 as ::core::ffi::c_int as ULONG,
    1441792 as ::core::ffi::c_int as ULONG,
    1572864 as ::core::ffi::c_int as ULONG,
    1703936 as ::core::ffi::c_int as ULONG,
    1835008 as ::core::ffi::c_int as ULONG,
    1966080 as ::core::ffi::c_int as ULONG,
    2097152 as ::core::ffi::c_int as ULONG,
];

pub type UBYTE = u8;
pub type UWORD = u16;

pub const LZX_MIN_MATCH: i32 = 2;
pub const LZX_MAX_MATCH: i32 = 257;
pub const LZX_NUM_CHARS: i32 = 256;
pub const LZX_BLOCKTYPE_INVALID: i32 = 0;
pub const LZX_BLOCKTYPE_VERBATIM: i32 = 1;
pub const LZX_BLOCKTYPE_ALIGNED: i32 = 2;
pub const LZX_BLOCKTYPE_UNCOMPRESSED: i32 = 3;
pub const LZX_PRETREE_NUM_ELEMENTS: i32 = 20;
pub const LZX_ALIGNED_NUM_ELEMENTS: i32 = 8;
pub const LZX_NUM_PRIMARY_LENGTHS: i32 = 7;
pub const LZX_NUM_SECONDARY_LENGTHS: i32 = 249;
pub const LZX_PRETREE_MAXSYMBOLS: i32 = LZX_PRETREE_NUM_ELEMENTS;
pub const LZX_PRETREE_TABLEBITS: i32 = 6;
pub const LZX_MAINTREE_MAXSYMBOLS: i32 = LZX_NUM_CHARS + 50 * 8;
pub const LZX_MAINTREE_TABLEBITS: i32 = 12;
pub const LZX_LENGTH_MAXSYMBOLS: i32 = LZX_NUM_SECONDARY_LENGTHS + 1;
pub const LZX_LENGTH_TABLEBITS: i32 = 12;
pub const LZX_ALIGNED_MAXSYMBOLS: i32 = LZX_ALIGNED_NUM_ELEMENTS;
pub const LZX_ALIGNED_TABLEBITS: i32 = 7;
pub const LZX_LENTABLE_SAFETY: i32 = 64;
pub const ULONG_BITS: u32 = 32;

#[repr(C)]
#[allow(non_snake_case, non_camel_case_types)]
pub struct lzx_bits {
    pub bb: ULONG,
    pub bl: i32,
    pub ip: *mut UBYTE,
}
#[no_mangle]
pub unsafe extern "C" fn LZXinit(mut wndsize: ::core::ffi::c_int) -> *mut LZXstate {
    let mut pState: *mut LZXstate = ::core::ptr::null_mut::<LZXstate>();
    let mut i: ::core::ffi::c_int = 0;
    let mut posn_slots: ::core::ffi::c_int = 0;

    /* allocate state and associated window */
    pState = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        ::core::mem::size_of::<LZXstate>() as SIZE_T,
    ) as *mut LZXstate;
    (*pState).window = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        wndsize as SIZE_T,
    ) as *mut UBYTE;
    if (*pState).window.is_null() {
        HeapFree(
            GetProcessHeap(),
            0 as DWORD,
            pState as PVOID,
        );
        return ::core::ptr::null_mut::<LZXstate>();
    }
    (*pState).actual_size = wndsize as ULONG;
    (*pState).window_size = wndsize as ULONG;

    /* calculate required position slots */
    i = 0 as ::core::ffi::c_int;
    posn_slots = i;
    while i < wndsize {
        let fresh0 = posn_slots;
        posn_slots = posn_slots + 1;
        i += (1 as ::core::ffi::c_int)
            << extra_bits[fresh0 as usize] as ::core::ffi::c_int;
    }

    /* initialize other state */
    (*pState).R0 = 1 as ULONG;
    (*pState).R1 = (*pState).R0;
    (*pState).R2 = (*pState).R1;
    (*pState).main_elements =
        (LZX_NUM_CHARS as ::core::ffi::c_int
            + (posn_slots << (3 as ::core::ffi::c_int)))
            as UWORD;
    (*pState).header_read = 0 as ::core::ffi::c_int;
    (*pState).frames_read = 0 as ULONG;
    (*pState).block_remaining = 0 as ULONG;
    (*pState).block_type = LZX_BLOCKTYPE_INVALID as UWORD;
    (*pState).intel_curpos = 0 as LONG;
    (*pState).intel_started = 0 as ::core::ffi::c_int;
    (*pState).window_posn = 0 as ULONG;

    /* initialise tables to 0 (because deltas will be applied to them) */
    i = 0 as ::core::ffi::c_int;
    while i < LZX_MAINTREE_MAXSYMBOLS as ::core::ffi::c_int {
        (*pState).MAINTREE_len[i as usize] = 0 as UBYTE;
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < LZX_LENGTH_MAXSYMBOLS as ::core::ffi::c_int {
        (*pState).LENGTH_len[i as usize] = 0 as UBYTE;
        i += 1;
    }

    return pState;
}
#[no_mangle]
pub unsafe extern "C" fn LZXteardown(mut pState: *mut LZXstate) {
    if !pState.is_null() {
        HeapFree(GetProcessHeap(), 0 as DWORD, (*pState).window as PVOID);
        HeapFree(GetProcessHeap(), 0 as DWORD, pState as PVOID);
    }
}
#[no_mangle]
pub unsafe extern "C" fn LZXreset(pState: *mut LZXstate) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;

    (*pState).R2 = 1 as ULONG;
    (*pState).R1 = (*pState).R2;
    (*pState).R0 = (*pState).R1;
    (*pState).header_read = 0 as ::core::ffi::c_int;
    (*pState).frames_read = 0 as ULONG;
    (*pState).block_remaining = 0 as ULONG;
    (*pState).block_type = LZX_BLOCKTYPE_INVALID as UWORD;
    (*pState).intel_curpos = 0 as LONG;
    (*pState).intel_started = 0 as ::core::ffi::c_int;
    (*pState).window_posn = 0 as ULONG;

    i = 0 as ::core::ffi::c_int;
    while i < (LZX_MAINTREE_MAXSYMBOLS + LZX_LENTABLE_SAFETY) as ::core::ffi::c_int {
        (*pState).MAINTREE_len[i as usize] = 0 as UBYTE;
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < (LZX_LENGTH_MAXSYMBOLS + LZX_LENTABLE_SAFETY) as ::core::ffi::c_int {
        (*pState).LENGTH_len[i as usize] = 0 as UBYTE;
        i += 1;
    }

    return (DECR_OK as i32);
}

// lzx.c's bitstream and Huffman macros, HAND-PORTED.
//
// Generated per function by `lzx_bitstream_macros!(bitbuf, bitsleft, inpos, hufftbl, pState,
// lb, i, j)`, called after the locals are declared. The C macros read and write the CALLER's `bitbuf`, `bitsleft`, `inpos`,
// `hufftbl`, `i`, `j`, `lb` and `pState`; a macro_rules! resolves a bare local name at its
// DEFINITION site, so defining these at crate level (where `port macros` put them) leaves
// every one of those names unresolved. Passing the caller's own identifiers in gives the
// inner macros the caller's names (the inner `$n`-style metavariables are unbound in the outer
// transcriber, so it emits them literally), which is what the C means.
//
// The C pastes tokens (`tbl##_table`, `LZX_##tbl##_TABLEBITS`); stable macro_rules cannot, so
// the four per-table macros spell out one arm per table (PRETREE, MAINTREE, LENGTH, ALIGNED).
//
// Shifts are wrapping: `PEEK_BITS(0)` would be `bitbuf >> 32` in the C, which every target we
// build for masks to `>> 0`; wrapping_shr is that masking, and cannot panic.
macro_rules! lzx_bitstream_macros {
    ($bitbuf:ident, $bitsleft:ident, $inpos:ident, $hufftbl:ident, $pState:ident, $lb:ident, $i:ident, $j:ident) => {
        #[allow(unused_macros)]
        macro_rules! TABLEBITS {
            (PRETREE) => { LZX_PRETREE_TABLEBITS };
            (MAINTREE) => { LZX_MAINTREE_TABLEBITS };
            (LENGTH) => { LZX_LENGTH_TABLEBITS };
            (ALIGNED) => { LZX_ALIGNED_TABLEBITS };
        }
        #[allow(unused_macros)]
        macro_rules! MAXSYMBOLS {
            (PRETREE) => { LZX_PRETREE_MAXSYMBOLS };
            (MAINTREE) => { LZX_MAINTREE_MAXSYMBOLS };
            (LENGTH) => { LZX_LENGTH_MAXSYMBOLS };
            (ALIGNED) => { LZX_ALIGNED_MAXSYMBOLS };
        }
        #[allow(unused_macros)]
        macro_rules! SYMTABLE {
            (PRETREE) => { (*$pState).PRETREE_table.as_mut_ptr() };
            (MAINTREE) => { (*$pState).MAINTREE_table.as_mut_ptr() };
            (LENGTH) => { (*$pState).LENGTH_table.as_mut_ptr() };
            (ALIGNED) => { (*$pState).ALIGNED_table.as_mut_ptr() };
        }
        #[allow(unused_macros)]
        macro_rules! LENTABLE {
            (PRETREE) => { (*$pState).PRETREE_len.as_mut_ptr() };
            (MAINTREE) => { (*$pState).MAINTREE_len.as_mut_ptr() };
            (LENGTH) => { (*$pState).LENGTH_len.as_mut_ptr() };
            (ALIGNED) => { (*$pState).ALIGNED_len.as_mut_ptr() };
        }

        // #define INIT_BITSTREAM do { bitsleft = 0; bitbuf = 0; } while (0)
        #[allow(unused_macros)]
        macro_rules! INIT_BITSTREAM {
            () => {{
                $bitsleft = 0;
                $bitbuf = 0;
            }};
        }

        // #define ENSURE_BITS(n) while (bitsleft < (n)) {
        //   bitbuf |= ((inpos[1]<<8)|inpos[0]) << (ULONG_BITS-16 - bitsleft); bitsleft += 16; inpos+=2; }
        #[allow(unused_macros)]
        macro_rules! ENSURE_BITS {
            ($n:expr) => {{
                while $bitsleft < ($n) as ::core::ffi::c_int {
                    $bitbuf |= (((*$inpos.add(1)) as ULONG) << 8 | (*$inpos) as ULONG)
                        .wrapping_shl(ULONG_BITS - 16 - $bitsleft as u32);
                    $bitsleft += 16;
                    $inpos = $inpos.add(2);
                }
            }};
        }

        // #define PEEK_BITS(n)   (bitbuf >> (ULONG_BITS - (n)))
        #[allow(unused_macros)]
        macro_rules! PEEK_BITS {
            ($n:expr) => {
                $bitbuf.wrapping_shr(ULONG_BITS - ($n) as u32)
            };
        }

        // #define REMOVE_BITS(n) ((bitbuf <<= (n)), (bitsleft -= (n)))
        #[allow(unused_macros)]
        macro_rules! REMOVE_BITS {
            ($n:expr) => {{
                $bitbuf = $bitbuf.wrapping_shl(($n) as u32);
                $bitsleft -= ($n) as ::core::ffi::c_int;
            }};
        }

        // #define READ_BITS(v,n) do { ENSURE_BITS(n); (v) = PEEK_BITS(n); REMOVE_BITS(n); } while (0)
        #[allow(unused_macros)]
        macro_rules! READ_BITS {
            ($v:expr, $n:expr) => {{
                ENSURE_BITS!($n);
                $v = PEEK_BITS!($n) as _;
                REMOVE_BITS!($n);
            }};
        }

        // #define BUILD_TABLE(tbl) if (make_decode_table(MAXSYMBOLS(tbl), TABLEBITS(tbl),
        //   LENTABLE(tbl), SYMTABLE(tbl))) { return DECR_ILLEGALDATA; }
        #[allow(unused_macros)]
        macro_rules! BUILD_TABLE {
            ($tbl:ident) => {{
                if make_decode_table(
                    MAXSYMBOLS!($tbl) as _,
                    TABLEBITS!($tbl) as _,
                    LENTABLE!($tbl),
                    SYMTABLE!($tbl),
                ) != 0
                {
                    return DECR_ILLEGALDATA as ::core::ffi::c_int;
                }
            }};
        }

        // #define READ_HUFFSYM(tbl,var) do {
        //   ENSURE_BITS(16);
        //   hufftbl = SYMTABLE(tbl);
        //   if ((i = hufftbl[PEEK_BITS(TABLEBITS(tbl))]) >= MAXSYMBOLS(tbl)) {
        //     j = 1 << (ULONG_BITS - TABLEBITS(tbl));
        //     do {
        //       j >>= 1; i <<= 1; i |= (bitbuf & j) ? 1 : 0;
        //       if (!j) { return DECR_ILLEGALDATA; }
        //     } while ((i = hufftbl[i]) >= MAXSYMBOLS(tbl));
        //   }
        //   j = LENTABLE(tbl)[(var) = i];
        //   REMOVE_BITS(j);
        // } while (0)
        #[allow(unused_macros)]
        macro_rules! READ_HUFFSYM {
            ($tbl:ident, $var:expr) => {{
                ENSURE_BITS!(16);
                $hufftbl = SYMTABLE!($tbl);
                $i = *$hufftbl.add(PEEK_BITS!(TABLEBITS!($tbl)) as usize) as ULONG;
                if $i >= MAXSYMBOLS!($tbl) as ULONG {
                    $j = (1 as ULONG) << (ULONG_BITS - TABLEBITS!($tbl) as u32);
                    loop {
                        $j >>= 1;
                        $i <<= 1;
                        $i |= if $bitbuf & $j != 0 { 1 } else { 0 };
                        if $j == 0 {
                            return DECR_ILLEGALDATA as ::core::ffi::c_int;
                        }
                        $i = *$hufftbl.add($i as usize) as ULONG;
                        if $i < MAXSYMBOLS!($tbl) as ULONG {
                            break;
                        }
                    }
                }
                $var = $i as _;
                $j = *LENTABLE!($tbl).add($i as usize) as ULONG;
                REMOVE_BITS!($j);
            }};
        }

        // #define READ_LENGTHS(tbl,first,last) do {
        //   lb.bb = bitbuf; lb.bl = bitsleft; lb.ip = inpos;
        //   if (lzx_read_lens(pState, LENTABLE(tbl),(first),(last),&lb)) { return DECR_ILLEGALDATA; }
        //   bitbuf = lb.bb; bitsleft = lb.bl; inpos = lb.ip;
        // } while (0)
        #[allow(unused_macros)]
        macro_rules! READ_LENGTHS {
            ($tbl:ident, $first:expr, $last:expr) => {{
                $lb.bb = $bitbuf;
                $lb.bl = $bitsleft;
                $lb.ip = $inpos;
                if lzx_read_lens($pState, LENTABLE!($tbl), ($first) as _, ($last) as _, &mut $lb) != 0 {
                    return DECR_ILLEGALDATA as ::core::ffi::c_int;
                }
                $bitbuf = $lb.bb;
                $bitsleft = $lb.bl;
                $inpos = $lb.ip;
            }};
        }
    };
}

unsafe extern "C" fn make_decode_table(
    nsyms: ULONG,
    nbits: ULONG,
    length: *mut UBYTE,
    table: *mut UWORD,
) -> ::core::ffi::c_int {
    let mut sym: UWORD = 0;
    let mut leaf: ULONG = 0;
    let mut bit_num: UBYTE = 1;
    let mut fill: ULONG = 0;
    let mut pos: ULONG = 0;
    let mut table_mask: ULONG = 1 << nbits;
    let mut bit_mask: ULONG = table_mask >> 1;
    let mut next_symbol: ULONG = bit_mask;

    while (bit_num as ULONG) <= nbits {
        sym = 0;
        while (sym as ULONG) < nsyms {
            if *length.offset(sym as isize) as ::core::ffi::c_int == bit_num as ::core::ffi::c_int {
                leaf = pos;
                pos = pos.wrapping_add(bit_mask);
                if pos > table_mask {
                    return 1;
                }
                fill = bit_mask;
                loop {
                    let fresh_fill = fill;
                    fill = fill.wrapping_sub(1);
                    if !(fresh_fill > 0) {
                        break;
                    }
                    let fresh_leaf = leaf;
                    leaf = leaf.wrapping_add(1);
                    *table.offset(fresh_leaf as isize) = sym;
                }
            }
            sym = sym.wrapping_add(1);
        }
        bit_mask >>= 1;
        bit_num = bit_num.wrapping_add(1);
    }

    if pos != table_mask {
        sym = pos as UWORD;
        while (sym as ULONG) < table_mask {
            *table.offset(sym as isize) = 0;
            sym = sym.wrapping_add(1);
        }

        pos <<= 16;
        table_mask <<= 16;
        bit_mask = 1 << 15;

        while (bit_num as ULONG) <= 16 {
            sym = 0;
            while (sym as ULONG) < nsyms {
                if *length.offset(sym as isize) as ::core::ffi::c_int == bit_num as ::core::ffi::c_int {
                    leaf = pos >> 16;
                    fill = 0;
                    while fill < (bit_num as ULONG).wrapping_sub(nbits) {
                        if *table.offset(leaf as isize) as ::core::ffi::c_int == 0 {
                            *table.offset((next_symbol << 1) as isize) = 0;
                            *table.offset(
                                ((next_symbol << 1).wrapping_add(1)) as isize,
                            ) = 0;
                            let fresh_sym = next_symbol;
                            next_symbol = next_symbol.wrapping_add(1);
                            *table.offset(leaf as isize) = fresh_sym as UWORD;
                        }
                        leaf = (*table.offset(leaf as isize) as ULONG) << 1;
                        if ((pos >> (15 - fill)) & 1) != 0 {
                            leaf = leaf.wrapping_add(1);
                        }
                        fill = fill.wrapping_add(1);
                    }
                    *table.offset(leaf as isize) = sym;

                    pos = pos.wrapping_add(bit_mask);
                    if pos > table_mask {
                        return 1;
                    }
                }
                sym = sym.wrapping_add(1);
            }
            bit_mask >>= 1;
            bit_num = bit_num.wrapping_add(1);
        }
    }

    if pos == table_mask {
        return 0;
    }

    sym = 0;
    while (sym as ULONG) < nsyms {
        if *length.offset(sym as isize) != 0 {
            return 1;
        }
        sym = sym.wrapping_add(1);
    }
    return 0;
}

unsafe extern "C" fn lzx_read_lens(
    pState: *mut LZXstate,
    lens: *mut UBYTE,
    first: ULONG,
    last: ULONG,
    lb: *mut lzx_bits,
) -> ::core::ffi::c_int {
    let mut i: ULONG = 0;
    let mut j: ULONG = 0;
    let mut x: ULONG = 0;
    let mut y: ULONG = 0;
    let mut z: ::core::ffi::c_int = 0;
    let mut bitbuf: ULONG = (*lb).bb;
    let mut bitsleft: ::core::ffi::c_int = (*lb).bl;
    let mut inpos: *mut UBYTE = (*lb).ip;
    let mut hufftbl: *mut UWORD = core::ptr::null_mut();

    // The C's bitstream macros use these locals by name.
    lzx_bitstream_macros!(bitbuf, bitsleft, inpos, hufftbl, pState, lb, i, j);

    x = 0 as ULONG;
    while x < 20 as ULONG {
        READ_BITS!(y, 4);
        *LENTABLE!(PRETREE).add(x as usize) = y as UBYTE;
        x = x.wrapping_add(1);
    }
    BUILD_TABLE!(PRETREE);

    x = first;
    while x < last {
        READ_HUFFSYM!(PRETREE, z);
        if z == 17 as ::core::ffi::c_int {
            READ_BITS!(y, 4);
            y = y.wrapping_add(4 as ULONG);
            loop {
                let t = y;
                y = y.wrapping_sub(1);
                if !(t != 0) {
                    break;
                }
                *lens.offset(x as isize) = 0 as UBYTE;
                x = x.wrapping_add(1);
            }
        } else if z == 18 as ::core::ffi::c_int {
            READ_BITS!(y, 5);
            y = y.wrapping_add(20 as ULONG);
            loop {
                let t = y;
                y = y.wrapping_sub(1);
                if !(t != 0) {
                    break;
                }
                *lens.offset(x as isize) = 0 as UBYTE;
                x = x.wrapping_add(1);
            }
        } else if z == 19 as ::core::ffi::c_int {
            READ_BITS!(y, 1);
            y = y.wrapping_add(4 as ULONG);
            READ_HUFFSYM!(PRETREE, z);
            z = *lens.offset(x as isize) as ::core::ffi::c_int - z;
            if z < 0 as ::core::ffi::c_int {
                z += 17 as ::core::ffi::c_int;
            }
            loop {
                let t = y;
                y = y.wrapping_sub(1);
                if !(t != 0) {
                    break;
                }
                *lens.offset(x as isize) = z as UBYTE;
                x = x.wrapping_add(1);
            }
        } else {
            z = *lens.offset(x as isize) as ::core::ffi::c_int - z;
            if z < 0 as ::core::ffi::c_int {
                z += 17 as ::core::ffi::c_int;
            }
            *lens.offset(x as isize) = z as UBYTE;
            x = x.wrapping_add(1);
        }
    }

    (*lb).bb = bitbuf;
    (*lb).bl = bitsleft;
    (*lb).ip = inpos;
    return 0 as ::core::ffi::c_int;
}

#[no_mangle]
pub unsafe extern "C" fn LZXdecompress(
    pState: *mut LZXstate,
    mut inpos: *mut UBYTE,
    mut outpos: *mut UBYTE,
    inlen: ::core::ffi::c_int,
    outlen: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut endinp: *mut UBYTE = inpos.offset(inlen as isize);
    let mut window: *mut UBYTE = (*pState).window;
    let mut runsrc: *mut UBYTE = ::core::ptr::null_mut::<UBYTE>();
    let mut rundest: *mut UBYTE = ::core::ptr::null_mut::<UBYTE>();
    let mut hufftbl: *mut UWORD = ::core::ptr::null_mut::<UWORD>();

    let mut window_posn: ULONG = (*pState).window_posn;
    let mut window_size: ULONG = (*pState).window_size;
    let mut R0: ULONG = (*pState).R0;
    let mut R1: ULONG = (*pState).R1;
    let mut R2: ULONG = (*pState).R2;

    let mut bitbuf: ULONG = 0;
    let mut bitsleft: ::core::ffi::c_int = 0;
    let mut match_offset: ULONG = 0;
    let mut i: ULONG = 0;
    let mut j: ULONG = 0;
    let mut k: ULONG = 0;
    let mut lb: lzx_bits = lzx_bits {
        bb: 0,
        bl: 0,
        ip: ::core::ptr::null_mut::<UBYTE>(),
    };

    let mut togo: ::core::ffi::c_int = outlen;
    let mut this_run: ::core::ffi::c_int = 0;
    let mut main_element: ::core::ffi::c_int = 0;
    let mut aligned_bits: ::core::ffi::c_int = 0;
    let mut match_length: ::core::ffi::c_int = 0;
    let mut length_footer: ::core::ffi::c_int = 0;
    let mut extra: ::core::ffi::c_int = 0;
    let mut verbatim_bits: ::core::ffi::c_int = 0;
    let mut copy_length: ::core::ffi::c_int = 0;

    // The C's bitstream macros use these locals by name.
    lzx_bitstream_macros!(bitbuf, bitsleft, inpos, hufftbl, pState, lb, i, j);

    INIT_BITSTREAM!();

    /* read header if necessary */
    if (*pState).header_read == 0 {
        j = 0;
        i = j;
        READ_BITS!(k, 1);
        if k != 0 {
            READ_BITS!(i, 16);
            READ_BITS!(j, 16);
        }
        (*pState).intel_filesize = (((i << 16) | j) as LONG);
        (*pState).header_read = 1;
    }

    /* main decoding loop */
    while togo > 0 {
        /* last block finished, new block expected */
        if (*pState).block_remaining == 0 {
            if (*pState).block_type == (LZX_BLOCKTYPE_UNCOMPRESSED as u16) {
                if ((*pState).block_length & 1) != 0 {
                    inpos = inpos.offset(1);
                } /* realign bitstream to word */
                INIT_BITSTREAM!();
            }

            READ_BITS!((*pState).block_type, 3);
            READ_BITS!(i, 16);
            READ_BITS!(j, 8);
            (*pState).block_length = (i << 8) | j;
            (*pState).block_remaining = (*pState).block_length;

            let mut current_block_156: u64;
            match (*pState).block_type as ::core::ffi::c_int {
                LZX_BLOCKTYPE_ALIGNED => {
                    i = 0;
                    while i < 8 {
                        READ_BITS!(j, 3);
                        *LENTABLE!(ALIGNED).add(i as usize) = j as UBYTE;
                        i += 1;
                    }
                    BUILD_TABLE!(ALIGNED);
                    /* rest of aligned header is same as verbatim */
                    current_block_156 = 10649213382288798138;
                }
                LZX_BLOCKTYPE_VERBATIM => {
                    current_block_156 = 10649213382288798138;
                }
                LZX_BLOCKTYPE_UNCOMPRESSED => {
                    (*pState).intel_started = 1; /* because we can't assume otherwise */
                    ENSURE_BITS!(16); /* get up to 16 pad bits into the buffer */
                    if bitsleft > 16 {
                        inpos = inpos.offset(-(2 as isize));
                    } /* and align the bitstream! */
                    R0 = (*inpos.add(0 as usize) as ULONG)
                        | ((*inpos.add(1 as usize) as ULONG) << 8)
                        | ((*inpos.add(2 as usize) as ULONG) << 16)
                        | ((*inpos.add(3 as usize) as ULONG) << 24);
                    inpos = inpos.add(4 as usize);
                    R1 = (*inpos.add(0 as usize) as ULONG)
                        | ((*inpos.add(1 as usize) as ULONG) << 8)
                        | ((*inpos.add(2 as usize) as ULONG) << 16)
                        | ((*inpos.add(3 as usize) as ULONG) << 24);
                    inpos = inpos.add(4 as usize);
                    R2 = (*inpos.add(0 as usize) as ULONG)
                        | ((*inpos.add(1 as usize) as ULONG) << 8)
                        | ((*inpos.add(2 as usize) as ULONG) << 16)
                        | ((*inpos.add(3 as usize) as ULONG) << 24);
                    inpos = inpos.add(4 as usize);
                    current_block_156 = 228501038991332163;
                }
                _ => return (DECR_ILLEGALDATA as i32),
            }
            match current_block_156 {
                10649213382288798138 => {
                    READ_LENGTHS!(MAINTREE, 0, 256);
                    READ_LENGTHS!(MAINTREE, 256, (*pState).main_elements);
                    BUILD_TABLE!(MAINTREE);
                    // An element index, not a byte offset: C's LENTABLE(MAINTREE)[0xE8], the
                    // length of main-tree symbol 0xE8 (the x86 CALL opcode whose presence
                    // switches on E8 call translation).
                    if *LENTABLE!(MAINTREE).add(0xE8 as usize) != 0 { // nolint: magic-offset
                        (*pState).intel_started = 1;
                    }
                    READ_LENGTHS!(LENGTH, 0, LZX_NUM_SECONDARY_LENGTHS);
                    BUILD_TABLE!(LENGTH);
                }
                _ => {}
            }
        }

        /* buffer exhaustion check */
        if inpos > endinp {
            /* it's possible to have a file where the next run is less than
             * 16 bits in size. In this case, the READ_HUFFSYM!() macro used
             * in building the tables will exhaust the buffer, so we should
             * allow for this, but not allow those accidentally read bits to
             * be used (so we check that there are at least 16 bits
             * remaining - in this boundary case they aren't really part of
             * the compressed data)
             */
            if inpos > endinp.offset(2 as isize) || bitsleft < 16 {
                return (DECR_ILLEGALDATA as i32);
            }
        }

        loop {
            this_run = (*pState).block_remaining as ::core::ffi::c_int;
            if !(this_run > 0 && togo > 0) {
                break;
            }
            if this_run > togo {
                this_run = togo;
            }
            togo -= this_run;
            (*pState).block_remaining = (*pState).block_remaining.wrapping_sub(this_run as ULONG);

            /* apply 2^x-1 mask */
            window_posn &= window_size.wrapping_sub(1);
            /* runs can't straddle the window wraparound */
            if window_posn.wrapping_add(this_run as ULONG) > window_size {
                return (DECR_DATAFORMAT as i32);
            }

            match (*pState).block_type as ::core::ffi::c_int {
                LZX_BLOCKTYPE_VERBATIM => {
                    while this_run > 0 {
                        READ_HUFFSYM!(MAINTREE, main_element);

                        if main_element < LZX_NUM_CHARS {
                            /* literal: 0 to LZX_NUM_CHARS-1 */
                            *window.offset(window_posn as isize) = main_element as UBYTE;
                            window_posn = window_posn.wrapping_add(1);
                            this_run -= 1;
                        } else {
                            /* match: LZX_NUM_CHARS + ((slot<<3) | length_header (3 bits)) */
                            main_element -= LZX_NUM_CHARS;

                            match_length = main_element & LZX_NUM_PRIMARY_LENGTHS;
                            if match_length == LZX_NUM_PRIMARY_LENGTHS {
                                READ_HUFFSYM!(LENGTH, length_footer);
                                match_length += length_footer;
                            }
                            match_length += LZX_MIN_MATCH;

                            match_offset = (main_element >> 3) as ULONG;

                            if match_offset > 2 {
                                /* not repeated offset */
                                if match_offset != 3 {
                                    extra = extra_bits[match_offset as usize] as ::core::ffi::c_int;
                                    READ_BITS!(verbatim_bits, (extra) as u32);
                                    match_offset = position_base[match_offset as usize]
                                        .wrapping_sub(2)
                                        .wrapping_add(verbatim_bits as ULONG);
                                } else {
                                    match_offset = 1;
                                }

                                /* update repeated offset LRU queue */
                                R2 = R1;
                                R1 = R0;
                                R0 = match_offset;
                            } else if match_offset == 0 {
                                match_offset = R0;
                            } else if match_offset == 1 {
                                match_offset = R1;
                                R1 = R0;
                                R0 = match_offset;
                            } else /* match_offset == 2 */ {
                                match_offset = R2;
                                R2 = R0;
                                R0 = match_offset;
                            }

                            rundest = window.offset(window_posn as isize);
                            this_run -= match_length;

                            /* copy any wrapped around source data */
                            if window_posn >= match_offset {
                                /* no wrap */
                                runsrc = rundest.offset(-(match_offset as isize));
                            } else {
                                runsrc = rundest.offset(window_size.wrapping_sub(match_offset) as isize);
                                copy_length = match_offset.wrapping_sub(window_posn) as ::core::ffi::c_int;
                                if copy_length < match_length {
                                    match_length -= copy_length;
                                    window_posn = window_posn.wrapping_add(copy_length as ULONG);
                                    loop {
                                        let fresh1 = copy_length;
                                        copy_length -= 1;
                                        if !(fresh1 > 0) {
                                            break;
                                        }
                                        *rundest = *runsrc;
                                        rundest = rundest.offset(1);
                                        runsrc = runsrc.offset(1);
                                    }
                                    runsrc = window;
                                }
                            }
                            window_posn = window_posn.wrapping_add(match_length as ULONG);

                            /* copy match data - no worries about destination wraps */
                            loop {
                                let fresh2 = match_length;
                                match_length -= 1;
                                if !(fresh2 > 0) {
                                    break;
                                }
                                *rundest = *runsrc;
                                rundest = rundest.offset(1);
                                runsrc = runsrc.offset(1);
                            }
                        }
                    }
                }

                LZX_BLOCKTYPE_ALIGNED => {
                    while this_run > 0 {
                        READ_HUFFSYM!(MAINTREE, main_element);

                        if main_element < LZX_NUM_CHARS {
                            /* literal: 0 to LZX_NUM_CHARS-1 */
                            *window.offset(window_posn as isize) = main_element as UBYTE;
                            window_posn = window_posn.wrapping_add(1);
                            this_run -= 1;
                        } else {
                            /* match: LZX_NUM_CHARS + ((slot<<3) | length_header (3 bits)) */
                            main_element -= LZX_NUM_CHARS;

                            match_length = main_element & LZX_NUM_PRIMARY_LENGTHS;
                            if match_length == LZX_NUM_PRIMARY_LENGTHS {
                                READ_HUFFSYM!(LENGTH, length_footer);
                                match_length += length_footer;
                            }
                            match_length += LZX_MIN_MATCH;

                            match_offset = (main_element >> 3) as ULONG;

                            if match_offset > 2 {
                                /* not repeated offset */
                                extra = extra_bits[match_offset as usize] as ::core::ffi::c_int;
                                match_offset = position_base[match_offset as usize]
                                    .wrapping_sub(2);
                                if extra > 3 {
                                    /* verbatim and aligned bits */
                                    extra -= 3;
                                    READ_BITS!(verbatim_bits, (extra) as u32);
                                    match_offset = match_offset.wrapping_add(
                                        (verbatim_bits << 3) as ULONG,
                                    );
                                    READ_HUFFSYM!(ALIGNED, aligned_bits);
                                    match_offset = match_offset.wrapping_add(aligned_bits as ULONG);
                                } else if extra == 3 {
                                    /* aligned bits only */
                                    READ_HUFFSYM!(ALIGNED, aligned_bits);
                                    match_offset = match_offset.wrapping_add(aligned_bits as ULONG);
                                } else if extra > 0 {
                                    /* extra==1, extra==2 */
                                    /* verbatim bits only */
                                    READ_BITS!(verbatim_bits, (extra) as u32);
                                    match_offset = match_offset.wrapping_add(verbatim_bits as ULONG);
                                } else {
                                    /* extra == 0 */
                                    /* ??? */
                                    match_offset = 1;
                                }

                                /* update repeated offset LRU queue */
                                R2 = R1;
                                R1 = R0;
                                R0 = match_offset;
                            } else if match_offset == 0 {
                                match_offset = R0;
                            } else if match_offset == 1 {
                                match_offset = R1;
                                R1 = R0;
                                R0 = match_offset;
                            } else /* match_offset == 2 */ {
                                match_offset = R2;
                                R2 = R0;
                                R0 = match_offset;
                            }

                            rundest = window.offset(window_posn as isize);
                            this_run -= match_length;

                            /* copy any wrapped around source data */
                            if window_posn >= match_offset {
                                /* no wrap */
                                runsrc = rundest.offset(-(match_offset as isize));
                            } else {
                                runsrc = rundest.offset(window_size.wrapping_sub(match_offset) as isize);
                                copy_length = match_offset.wrapping_sub(window_posn) as ::core::ffi::c_int;
                                if copy_length < match_length {
                                    match_length -= copy_length;
                                    window_posn = window_posn.wrapping_add(copy_length as ULONG);
                                    loop {
                                        let fresh3 = copy_length;
                                        copy_length -= 1;
                                        if !(fresh3 > 0) {
                                            break;
                                        }
                                        *rundest = *runsrc;
                                        rundest = rundest.offset(1);
                                        runsrc = runsrc.offset(1);
                                    }
                                    runsrc = window;
                                }
                            }
                            window_posn = window_posn.wrapping_add(match_length as ULONG);

                            /* copy match data - no worries about destination wraps */
                            loop {
                                let fresh4 = match_length;
                                match_length -= 1;
                                if !(fresh4 > 0) {
                                    break;
                                }
                                *rundest = *runsrc;
                                rundest = rundest.offset(1);
                                runsrc = runsrc.offset(1);
                            }
                        }
                    }
                }

                LZX_BLOCKTYPE_UNCOMPRESSED => {
                    if inpos.offset(this_run as isize) > endinp {
                        return (DECR_ILLEGALDATA as i32);
                    }
                    memcpy(
                        window.offset(window_posn as isize) as *mut ::core::ffi::c_void,
                        inpos as *const ::core::ffi::c_void,
                        this_run as usize,
                    );
                    inpos = inpos.offset(this_run as isize);
                    window_posn = window_posn.wrapping_add(this_run as ULONG);
                }

                _ => return (DECR_ILLEGALDATA as i32), /* might as well */
            }
        }
    }

    if togo != 0 {
        return (DECR_ILLEGALDATA as i32);
    }
    memcpy(
        outpos as *mut ::core::ffi::c_void,
        window
            .offset((if window_posn == 0 { window_size } else { window_posn }) as isize)
            .offset(-(outlen as isize)) as *const ::core::ffi::c_void,
        outlen as usize,
    );

    (*pState).window_posn = window_posn;
    (*pState).R0 = R0;
    (*pState).R1 = R1;
    (*pState).R2 = R2;

    /* intel E8 decoding */
    let fresh5 = (*pState).frames_read;
    (*pState).frames_read = (*pState).frames_read.wrapping_add(1);
    if fresh5 < 32768 && (*pState).intel_filesize != 0 {
        if outlen <= 6 || (*pState).intel_started == 0 {
            (*pState).intel_curpos += outlen as LONG;
        } else {
            let mut data: *mut UBYTE = outpos;
            let mut dataend: *mut UBYTE =
                data.offset((outlen as isize) - (10 as isize));
            let mut curpos: LONG = (*pState).intel_curpos;
            let mut filesize: LONG = (*pState).intel_filesize;
            let mut abs_off: LONG = 0;
            let mut rel_off: LONG = 0;

            (*pState).intel_curpos = curpos + outlen as LONG;

            while data < dataend {
                let fresh6 = data;
                data = data.offset(1);
                if *fresh6 as ::core::ffi::c_int != 0xE8 {
                    curpos += 1;
                    continue;
                }
                abs_off = (*data.offset(0 as isize) as LONG)
                    | ((*data.offset(1 as isize) as LONG) << 8)
                    | ((*data.offset(2 as isize) as LONG) << 16)
                    | ((*data.offset(3 as isize) as LONG) << 24);
                if abs_off >= -curpos && abs_off < filesize {
                    rel_off = if abs_off >= 0 {
                        abs_off - curpos
                    } else {
                        abs_off + filesize
                    };
                    *data.offset(0 as isize) = rel_off as UBYTE;
                    *data.offset(1 as isize) = (rel_off >> 8) as UBYTE;
                    *data.offset(2 as isize) = (rel_off >> 16) as UBYTE;
                    *data.offset(3 as isize) = (rel_off >> 24) as UBYTE;
                }
                data = data.offset(4 as isize);
                curpos += 5;
            }
        }
    }
    return DECR_OK as ::core::ffi::c_int;
}
