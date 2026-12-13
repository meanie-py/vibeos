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

pub const LZX_MIN_MATCH: i32 = 2;
pub const LZX_MAX_MATCH: i32 = 257;
pub const LZX_NUM_CHARS: i32 = 256;
pub const LZX_BLOCKTYPE_INVALID: i32 = 0; // also blocktypes 4-7 invalid
pub const LZX_BLOCKTYPE_VERBATIM: i32 = 1;
pub const LZX_BLOCKTYPE_ALIGNED: i32 = 2;
pub const LZX_BLOCKTYPE_UNCOMPRESSED: i32 = 3;
pub const LZX_PRETREE_NUM_ELEMENTS: i32 = 20;
pub const LZX_ALIGNED_NUM_ELEMENTS: i32 = 8; // aligned offset tree #elements
pub const LZX_NUM_PRIMARY_LENGTHS: i32 = 7; // this one missing from spec!
pub const LZX_NUM_SECONDARY_LENGTHS: i32 = 249; // length tree #elements
pub const LZX_PRETREE_MAXSYMBOLS: i32 = LZX_PRETREE_NUM_ELEMENTS;
pub const LZX_PRETREE_TABLEBITS: i32 = 6;
pub const LZX_MAINTREE_MAXSYMBOLS: i32 = LZX_NUM_CHARS + 50 * 8;
pub const LZX_MAINTREE_TABLEBITS: i32 = 12;
pub const LZX_LENGTH_MAXSYMBOLS: i32 = LZX_NUM_SECONDARY_LENGTHS + 1;
pub const LZX_LENGTH_TABLEBITS: i32 = 12;
pub const LZX_ALIGNED_MAXSYMBOLS: i32 = LZX_ALIGNED_NUM_ELEMENTS;
pub const LZX_ALIGNED_TABLEBITS: i32 = 7;
pub const LZX_LENTABLE_SAFETY: i32 = 64; // we allow length table decoding overruns

pub type UBYTE = u8;
pub type UWORD = u16;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct LZXstate {
    pub window: *mut UBYTE,         // the actual decoding window
    pub window_size: ULONG,         // window size (32Kb through 2Mb)
    pub actual_size: ULONG,         // window size when it was first allocated
    pub window_posn: ULONG,         // current offset within the window
    pub R0: ULONG,
    pub R1: ULONG,
    pub R2: ULONG,                  // for the LRU offset system
    pub main_elements: UWORD,       // number of main tree elements
    pub header_read: i32,           // have we started decoding at all yet?
    pub block_type: UWORD,          // type of this block
    pub block_length: ULONG,        // uncompressed length of this block
    pub block_remaining: ULONG,     // uncompressed bytes still left to decode
    pub frames_read: ULONG,         // the number of CFDATA blocks processed
    pub intel_filesize: LONG,       // magic header value used for transform
    pub intel_curpos: LONG,         // current offset in transform space
    pub intel_started: i32,         // have we seen any translatable data yet?

    // LZX_DECLARE_TABLE(PRETREE)
    pub PRETREE_table: [UWORD; 104], // (1<<6) + (20<<1)
    pub PRETREE_len: [UBYTE; 84],    // 20 + 64

    // LZX_DECLARE_TABLE(MAINTREE)
    pub MAINTREE_table: [UWORD; 5408], // (1<<12) + (656<<1)
    pub MAINTREE_len: [UBYTE; 720],    // 656 + 64

    // LZX_DECLARE_TABLE(LENGTH)
    pub LENGTH_table: [UWORD; 4596], // (1<<12) + (250<<1)
    pub LENGTH_len: [UBYTE; 314],    // 250 + 64

    // LZX_DECLARE_TABLE(ALIGNED)
    pub ALIGNED_table: [UWORD; 144], // (1<<7) + (8<<1)
    pub ALIGNED_len: [UBYTE; 72],    // 8 + 64
}

pub const ULONG_BITS: usize = core::mem::size_of::<ULONG>() << 3;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct lzx_bits {
    pub bb: ULONG,
    pub bl: i32,
    pub ip: *mut UBYTE,
}
#[no_mangle]
pub unsafe extern "C" fn LZXinit(mut window: ::core::ffi::c_int) -> *mut LZXstate {
    let mut pState: *mut LZXstate = ::core::ptr::null_mut::<LZXstate>();
    let mut wndsize: ULONG = ((1 as ULONG) << window) as ULONG;
    let mut i: ::core::ffi::c_int = 0;
    let mut posn_slots: ::core::ffi::c_int = 0;

    if window < 15 || window > 21 {
        return ::core::ptr::null_mut::<LZXstate>();
    }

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
    (*pState).actual_size = wndsize;
    (*pState).window_size = wndsize;

    if window == 20 {
        posn_slots = 42;
    } else if window == 21 {
        posn_slots = 50;
    } else {
        posn_slots = window << 1;
    }

    (*pState).R2 = 1 as ULONG;
    (*pState).R1 = (*pState).R2;
    (*pState).R0 = (*pState).R1;
    (*pState).main_elements = (LZX_NUM_CHARS + (posn_slots << 3)) as UWORD;
    (*pState).header_read = 0 as ::core::ffi::c_int;
    (*pState).frames_read = 0 as ULONG;
    (*pState).block_remaining = 0 as ULONG;
    (*pState).block_type = LZX_BLOCKTYPE_INVALID as UWORD;
    (*pState).intel_curpos = 0 as LONG;
    (*pState).intel_started = 0 as ::core::ffi::c_int;
    (*pState).window_posn = 0 as ULONG;

    i = 0 as ::core::ffi::c_int;
    while i < LZX_MAINTREE_MAXSYMBOLS {
        (*pState).MAINTREE_len[i as usize] = 0 as UBYTE;
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < LZX_LENGTH_MAXSYMBOLS {
        (*pState).LENGTH_len[i as usize] = 0 as UBYTE;
        i += 1;
    }

    return pState;
}
#[no_mangle]
pub unsafe extern "C" fn LZXteardown(pState: *mut LZXstate) {
    if !pState.is_null() {
        HeapFree(GetProcessHeap(), 0, (*pState).window as PVOID);
        HeapFree(GetProcessHeap(), 0, pState as PVOID);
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

    return DECR_OK as ::core::ffi::c_int;
}

unsafe extern "C" fn make_decode_table(
    mut nsyms: ULONG,
    mut nbits: ULONG,
    mut length: *mut UBYTE,
    mut table: *mut UWORD,
) -> ::core::ffi::c_int {
    let mut sym: UWORD = 0;
    let mut leaf: ULONG = 0;
    let mut bit_num: UBYTE = 1;
    let mut fill: ULONG = 0;
    let mut pos: ULONG = 0;
    let mut table_mask: ULONG = 1 << nbits;
    let mut bit_mask: ULONG = table_mask >> 1;
    let mut next_symbol: ULONG = bit_mask;

    while bit_num as ULONG <= nbits {
        sym = 0;
        while (sym as ULONG) < nsyms {
            if *length.offset(sym as isize) as ::core::ffi::c_int == bit_num as ::core::ffi::c_int {
                leaf = pos;
                pos = pos.wrapping_add(bit_mask);
                if pos > table_mask {
                    return 1;
                }
                fill = bit_mask;
                while fill > 0 {
                    fill = fill.wrapping_sub(1);
                    let fresh17 = leaf;
                    leaf = leaf.wrapping_add(1);
                    *table.offset(fresh17 as isize) = sym;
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

        while bit_num as ::core::ffi::c_int <= 16 {
            sym = 0;
            while (sym as ULONG) < nsyms {
                if *length.offset(sym as isize) as ::core::ffi::c_int
                    == bit_num as ::core::ffi::c_int
                {
                    leaf = pos >> 16;
                    fill = 0;
                    while fill < (bit_num as ULONG).wrapping_sub(nbits) {
                        if *table.offset(leaf as isize) as ::core::ffi::c_int
                            == 0
                        {
                            *table.offset((next_symbol << 1) as isize) =
                                0;
                            *table.offset(
                                ((next_symbol << 1)
                                    .wrapping_add(1)) as isize,
                            ) = 0;
                            let fresh18 = next_symbol;
                            next_symbol = next_symbol.wrapping_add(1);
                            *table.offset(leaf as isize) = fresh18 as UWORD;
                        }
                        leaf = ((*table.offset(leaf as isize) as ::core::ffi::c_int)
                            << 1) as ULONG;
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
    let mut hufftbl: *mut UWORD = ::core::ptr::null_mut();

    // lzx.c's bit-stream and Huffman macros. They read and write THIS function's locals
    // (bitbuf, bitsleft, inpos, hufftbl, i, j) and `return` from it, so each function that
    // uses them defines them after its locals: a macro_rules! resolves a local at its
    // definition site. `tbl##_len` token-pasting becomes one arm per table.
    macro_rules! ENSURE_BITS {
        ($n:expr) => {
            while bitsleft < ($n) as i32 {
                bitbuf |= (((*inpos.add(1) as ULONG) << 8) | (*inpos as ULONG))
                    << ((ULONG::BITS as i32 - 16 - bitsleft) as u32);
                bitsleft += 16;
                inpos = inpos.add(2);
            }
        };
    }
    macro_rules! PEEK_BITS {
        ($n:expr) => { (bitbuf >> ((ULONG::BITS as i32 - ($n) as i32) as u32)) };
    }
    macro_rules! REMOVE_BITS {
        ($n:expr) => {{ bitbuf <<= (($n) as u32); bitsleft -= ($n) as i32; }};
    }
    macro_rules! READ_BITS {
        ($v:expr, $n:expr) => {{ ENSURE_BITS!($n); $v = PEEK_BITS!($n) as _; REMOVE_BITS!($n); }};
    }
    macro_rules! TABLEBITS {
        (PRETREE) => { LZX_PRETREE_TABLEBITS };
        (MAINTREE) => { LZX_MAINTREE_TABLEBITS };
        (LENGTH) => { LZX_LENGTH_TABLEBITS };
        (ALIGNED) => { LZX_ALIGNED_TABLEBITS };
    }
    macro_rules! MAXSYMBOLS {
        (PRETREE) => { LZX_PRETREE_MAXSYMBOLS };
        (MAINTREE) => { LZX_MAINTREE_MAXSYMBOLS };
        (LENGTH) => { LZX_LENGTH_MAXSYMBOLS };
        (ALIGNED) => { LZX_ALIGNED_MAXSYMBOLS };
    }
    macro_rules! SYMTABLE {
        (PRETREE) => { (*pState).PRETREE_table.as_mut_ptr() };
        (MAINTREE) => { (*pState).MAINTREE_table.as_mut_ptr() };
        (LENGTH) => { (*pState).LENGTH_table.as_mut_ptr() };
        (ALIGNED) => { (*pState).ALIGNED_table.as_mut_ptr() };
    }
    macro_rules! LENTABLE {
        (PRETREE) => { (*pState).PRETREE_len.as_mut_ptr() };
        (MAINTREE) => { (*pState).MAINTREE_len.as_mut_ptr() };
        (LENGTH) => { (*pState).LENGTH_len.as_mut_ptr() };
        (ALIGNED) => { (*pState).ALIGNED_len.as_mut_ptr() };
    }
    macro_rules! BUILD_TABLE {
        ($t:ident) => {
            if make_decode_table(
                MAXSYMBOLS!($t) as ULONG, TABLEBITS!($t) as ULONG, LENTABLE!($t), SYMTABLE!($t),
            ) != 0
            {
                return DECR_ILLEGALDATA as _;
            }
        };
    }
    macro_rules! READ_HUFFSYM {
        ($t:ident, $var:expr) => {{
            ENSURE_BITS!(16);
            hufftbl = SYMTABLE!($t);
            i = *hufftbl.add(PEEK_BITS!(TABLEBITS!($t)) as usize) as _;
            if i as i32 >= MAXSYMBOLS!($t) {
                j = (1 as ULONG) << (ULONG::BITS as i32 - TABLEBITS!($t)) as u32;
                loop {
                    // the C's do { .. } while ((i = hufftbl[i]) >= MAXSYMBOLS!(tbl))
                    j >>= 1;
                    i <<= 1;
                    i |= if (bitbuf & j as ULONG) != 0 { 1 } else { 0 };
                    if j == 0 {
                        return DECR_ILLEGALDATA as _;
                    }
                    i = *hufftbl.add(i as usize) as _;
                    if (i as i32) < MAXSYMBOLS!($t) {
                        break;
                    }
                }
            }
            $var = i as _;
            j = *LENTABLE!($t).add(i as usize) as _;
            REMOVE_BITS!(j);
        }};
    }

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
            while y != 0 {
                y = y.wrapping_sub(1);
                *lens.offset(x as isize) = 0 as UBYTE;
                x = x.wrapping_add(1);
            }
        } else if z == 18 as ::core::ffi::c_int {
            READ_BITS!(y, 5);
            y = y.wrapping_add(20 as ULONG);
            while y != 0 {
                y = y.wrapping_sub(1);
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
            while y != 0 {
                y = y.wrapping_sub(1);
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
pub unsafe extern "C" fn LZXdecompress(pState: *mut LZXstate, inpos: *mut UBYTE, outpos: *mut UBYTE, inlen: i32, outlen: i32) -> i32 {
    let mut inpos = inpos;
    let mut endinp: *mut UBYTE = inpos.offset(inlen as isize);
    let mut window: *mut UBYTE = (*pState).window;
    let mut runsrc: *mut UBYTE = core::ptr::null_mut();
    let mut rundest: *mut UBYTE = core::ptr::null_mut();
    let mut hufftbl: *mut UWORD = core::ptr::null_mut();

    let mut window_posn: ULONG = (*pState).window_posn;
    let mut window_size: ULONG = (*pState).window_size;
    let mut R0: ULONG = (*pState).R0;
    let mut R1: ULONG = (*pState).R1;
    let mut R2: ULONG = (*pState).R2;

    let mut bitbuf: ULONG = 0;
    let mut bitsleft: i32 = 0;
    let mut match_offset: ULONG = 0;
    let mut i: ULONG = 0;
    let mut j: ULONG = 0;
    let mut k: ULONG = 0;
    let mut lb: lzx_bits = lzx_bits {
        bb: 0,
        bl: 0,
        ip: core::ptr::null_mut(),
    };

    let mut togo: i32 = outlen;
    let mut this_run: i32 = 0;
    let mut main_element: i32 = 0;
    let mut aligned_bits: i32 = 0;
    let mut match_length: i32 = 0;
    let mut length_footer: i32 = 0;
    let mut extra: i32 = 0;
    let mut verbatim_bits: i32 = 0;
    let mut copy_length: i32 = 0;

    // lzx.c's bit-stream and Huffman macros. They read and write THIS function's locals
    // (bitbuf, bitsleft, inpos, hufftbl, i, j) and `return` from it, so each function that
    // uses them defines them after its locals: a macro_rules! resolves a local at its
    // definition site. `tbl##_len` token-pasting becomes one arm per table.
    macro_rules! ENSURE_BITS {
        ($n:expr) => {
            while bitsleft < ($n) as i32 {
                bitbuf |= (((*inpos.add(1) as ULONG) << 8) | (*inpos as ULONG))
                    << ((ULONG::BITS as i32 - 16 - bitsleft) as u32);
                bitsleft += 16;
                inpos = inpos.add(2);
            }
        };
    }
    macro_rules! PEEK_BITS {
        ($n:expr) => { (bitbuf >> ((ULONG::BITS as i32 - ($n) as i32) as u32)) };
    }
    macro_rules! REMOVE_BITS {
        ($n:expr) => {{ bitbuf <<= (($n) as u32); bitsleft -= ($n) as i32; }};
    }
    macro_rules! READ_BITS {
        ($v:expr, $n:expr) => {{ ENSURE_BITS!($n); $v = PEEK_BITS!($n) as _; REMOVE_BITS!($n); }};
    }
    macro_rules! TABLEBITS {
        (PRETREE) => { LZX_PRETREE_TABLEBITS };
        (MAINTREE) => { LZX_MAINTREE_TABLEBITS };
        (LENGTH) => { LZX_LENGTH_TABLEBITS };
        (ALIGNED) => { LZX_ALIGNED_TABLEBITS };
    }
    macro_rules! MAXSYMBOLS {
        (PRETREE) => { LZX_PRETREE_MAXSYMBOLS };
        (MAINTREE) => { LZX_MAINTREE_MAXSYMBOLS };
        (LENGTH) => { LZX_LENGTH_MAXSYMBOLS };
        (ALIGNED) => { LZX_ALIGNED_MAXSYMBOLS };
    }
    macro_rules! SYMTABLE {
        (PRETREE) => { (*pState).PRETREE_table.as_mut_ptr() };
        (MAINTREE) => { (*pState).MAINTREE_table.as_mut_ptr() };
        (LENGTH) => { (*pState).LENGTH_table.as_mut_ptr() };
        (ALIGNED) => { (*pState).ALIGNED_table.as_mut_ptr() };
    }
    macro_rules! LENTABLE {
        (PRETREE) => { (*pState).PRETREE_len.as_mut_ptr() };
        (MAINTREE) => { (*pState).MAINTREE_len.as_mut_ptr() };
        (LENGTH) => { (*pState).LENGTH_len.as_mut_ptr() };
        (ALIGNED) => { (*pState).ALIGNED_len.as_mut_ptr() };
    }
    macro_rules! BUILD_TABLE {
        ($t:ident) => {
            if make_decode_table(
                MAXSYMBOLS!($t) as ULONG, TABLEBITS!($t) as ULONG, LENTABLE!($t), SYMTABLE!($t),
            ) != 0
            {
                return DECR_ILLEGALDATA as _;
            }
        };
    }
    macro_rules! READ_HUFFSYM {
        ($t:ident, $var:expr) => {{
            ENSURE_BITS!(16);
            hufftbl = SYMTABLE!($t);
            i = *hufftbl.add(PEEK_BITS!(TABLEBITS!($t)) as usize) as _;
            if i as i32 >= MAXSYMBOLS!($t) {
                j = (1 as ULONG) << (ULONG::BITS as i32 - TABLEBITS!($t)) as u32;
                loop {
                    // the C's do { .. } while ((i = hufftbl[i]) >= MAXSYMBOLS!(tbl))
                    j >>= 1;
                    i <<= 1;
                    i |= if (bitbuf & j as ULONG) != 0 { 1 } else { 0 };
                    if j == 0 {
                        return DECR_ILLEGALDATA as _;
                    }
                    i = *hufftbl.add(i as usize) as _;
                    if (i as i32) < MAXSYMBOLS!($t) {
                        break;
                    }
                }
            }
            $var = i as _;
            j = *LENTABLE!($t).add(i as usize) as _;
            REMOVE_BITS!(j);
        }};
    }
    macro_rules! INIT_BITSTREAM {
        () => {{ bitsleft = 0; bitbuf = 0; }};
    }
    macro_rules! READ_LENGTHS {
        ($t:ident, $first:expr, $last:expr) => {{
            lb.bb = bitbuf;
            lb.bl = bitsleft as _;
            lb.ip = inpos;
            if lzx_read_lens(pState, LENTABLE!($t), ($first) as ULONG, ($last) as ULONG, &mut lb) != 0 {
                return DECR_ILLEGALDATA as _;
            }
            bitbuf = lb.bb;
            bitsleft = lb.bl as _;
            inpos = lb.ip;
        }};
    }

    INIT_BITSTREAM!();

    /* read header if necessary */
    if (*pState).header_read == 0 {
        j = 0 as ULONG;
        i = j;
        READ_BITS!(k, 1);
        if k != 0 {
            READ_BITS!(i, 16);
            READ_BITS!(j, 16);
        }
        (*pState).intel_filesize = ((i << 16) | j) as LONG; /* or 0 if not encoded */
        (*pState).header_read = 1;
    }

    /* main decoding loop */
    while togo > 0 {
        /* last block finished, new block expected */
        if (*pState).block_remaining == 0 {
            if (*pState).block_type == (LZX_BLOCKTYPE_UNCOMPRESSED as UWORD) {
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

            let sw: u8 = match (*pState).block_type as i32 {
                LZX_BLOCKTYPE_ALIGNED => 0,
                LZX_BLOCKTYPE_VERBATIM => 1,
                LZX_BLOCKTYPE_UNCOMPRESSED => 2,
                _ => return (DECR_ILLEGALDATA as i32),
            };

            /* case COMMENT_TOKEN_ECHO____ (falls through into COMMENT_TOKEN_ECHO____) */
            if sw <= 0 {
                i = 0 as ULONG;
                while i < 8 as ULONG {
                    READ_BITS!(j, 3);
                    (*LENTABLE!(ALIGNED).add(i as usize)) = j as UBYTE;
                    i += 1;
                }
                BUILD_TABLE!(ALIGNED);
                /* rest of aligned header is same as verbatim */
            }

            /* case COMMENT_TOKEN_ECHO____ */
            if sw <= 1 {
                READ_LENGTHS!(MAINTREE, 0, 256);
                READ_LENGTHS!(MAINTREE, 256, (*pState).main_elements);
                BUILD_TABLE!(MAINTREE);
                if (*LENTABLE!(MAINTREE).add(0xE8 as usize)) != 0 {
                    (*pState).intel_started = 1;
                }

                READ_LENGTHS!(LENGTH, 0, LZX_NUM_SECONDARY_LENGTHS);
                BUILD_TABLE!(LENGTH);
            }

            /* case COMMENT_TOKEN_ECHO____ */
            if sw == 2 {
                (*pState).intel_started = 1; /* because we can't assume otherwise */
                ENSURE_BITS!(16); /* get up to 16 pad bits into the buffer */
                if bitsleft > 16 {
                    inpos = inpos.offset(-(2 as isize));
                } /* and align the bitstream! */
                R0 = (*inpos.offset(0 as isize) as ULONG)
                    | ((*inpos.offset(1 as isize) as ULONG) << 8)
                    | ((*inpos.offset(2 as isize) as ULONG) << 16)
                    | ((*inpos.offset(3 as isize) as ULONG) << 24);
                inpos = inpos.offset(4 as isize);
                R1 = (*inpos.offset(0 as isize) as ULONG)
                    | ((*inpos.offset(1 as isize) as ULONG) << 8)
                    | ((*inpos.offset(2 as isize) as ULONG) << 16)
                    | ((*inpos.offset(3 as isize) as ULONG) << 24);
                inpos = inpos.offset(4 as isize);
                R2 = (*inpos.offset(0 as isize) as ULONG)
                    | ((*inpos.offset(1 as isize) as ULONG) << 8)
                    | ((*inpos.offset(2 as isize) as ULONG) << 16)
                    | ((*inpos.offset(3 as isize) as ULONG) << 24);
                inpos = inpos.offset(4 as isize);
            }
        }

        /* buffer exhaustion check */
        if inpos > endinp {
            if inpos > endinp.offset(2 as isize) || bitsleft < 16 {
                return (DECR_ILLEGALDATA as i32);
            }
        }

        loop {
            this_run = (*pState).block_remaining as i32;
            if !(this_run > 0 && togo > 0) {
                break;
            }
            if this_run > togo {
                this_run = togo;
            }
            togo -= this_run;
            (*pState).block_remaining = (*pState).block_remaining.wrapping_sub(this_run as ULONG);

            /* apply 2^x-1 mask */
            window_posn &= window_size.wrapping_sub(1 as ULONG);
            /* runs can't straddle the window wraparound */
            if window_posn.wrapping_add(this_run as ULONG) > window_size {
                return (DECR_DATAFORMAT as i32);
            }

            match (*pState).block_type as i32 {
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

                            if match_offset > 2 as ULONG {
                                /* not repeated offset */
                                if match_offset != 3 as ULONG {
                                    extra = extra_bits[match_offset as usize] as i32;
                                    READ_BITS!(verbatim_bits, (extra) as usize);
                                    match_offset = position_base[match_offset as usize]
                                        .wrapping_sub(2 as ULONG)
                                        .wrapping_add(verbatim_bits as ULONG);
                                } else {
                                    match_offset = 1 as ULONG;
                                }

                                /* update repeated offset LRU queue */
                                R2 = R1;
                                R1 = R0;
                                R0 = match_offset;
                            } else if match_offset == 0 as ULONG {
                                match_offset = R0;
                            } else if match_offset == 1 as ULONG {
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
                                copy_length = match_offset.wrapping_sub(window_posn) as i32;
                                if copy_length < match_length {
                                    match_length -= copy_length;
                                    window_posn = window_posn.wrapping_add(copy_length as ULONG);
                                    loop {
                                        let t = copy_length;
                                        copy_length -= 1;
                                        if !(t > 0) {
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
                                let t = match_length;
                                match_length -= 1;
                                if !(t > 0) {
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

                            if match_offset > 2 as ULONG {
                                /* not repeated offset */
                                extra = extra_bits[match_offset as usize] as i32;
                                match_offset = position_base[match_offset as usize]
                                    .wrapping_sub(2 as ULONG);
                                if extra > 3 {
                                    /* verbatim and aligned bits */
                                    extra -= 3;
                                    READ_BITS!(verbatim_bits, (extra) as usize);
                                    match_offset = match_offset
                                        .wrapping_add((verbatim_bits << 3) as ULONG);
                                    READ_HUFFSYM!(ALIGNED, aligned_bits);
                                    match_offset = match_offset.wrapping_add(aligned_bits as ULONG);
                                } else if extra == 3 {
                                    /* aligned bits only */
                                    READ_HUFFSYM!(ALIGNED, aligned_bits);
                                    match_offset = match_offset.wrapping_add(aligned_bits as ULONG);
                                } else if extra > 0 {
                                    /* extra==1, extra==2: verbatim bits only */
                                    READ_BITS!(verbatim_bits, (extra) as usize);
                                    match_offset = match_offset.wrapping_add(verbatim_bits as ULONG);
                                } else /* extra == 0 */ {
                                    /* ??? */
                                    match_offset = 1 as ULONG;
                                }

                                /* update repeated offset LRU queue */
                                R2 = R1;
                                R1 = R0;
                                R0 = match_offset;
                            } else if match_offset == 0 as ULONG {
                                match_offset = R0;
                            } else if match_offset == 1 as ULONG {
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
                                copy_length = match_offset.wrapping_sub(window_posn) as i32;
                                if copy_length < match_length {
                                    match_length -= copy_length;
                                    window_posn = window_posn.wrapping_add(copy_length as ULONG);
                                    loop {
                                        let t = copy_length;
                                        copy_length -= 1;
                                        if !(t > 0) {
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
                                let t = match_length;
                                match_length -= 1;
                                if !(t > 0) {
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
    let fresh_frames = (*pState).frames_read;
    (*pState).frames_read = fresh_frames.wrapping_add(1);
    if fresh_frames < 32768 as ULONG && (*pState).intel_filesize != 0 as LONG {
        if outlen <= 6 || (*pState).intel_started == 0 {
            (*pState).intel_curpos += outlen as LONG;
        } else {
            let mut data: *mut UBYTE = outpos;
            let dataend: *mut UBYTE = data.offset((outlen - 10 as i32) as isize);
            let mut curpos: LONG = (*pState).intel_curpos;
            let filesize: LONG = (*pState).intel_filesize;
            let mut abs_off: LONG;
            let mut rel_off: LONG;

            (*pState).intel_curpos = curpos + outlen as LONG;

            while data < dataend {
                let cur = *data;
                data = data.offset(1);
                if cur != 0xE8 as UBYTE {
                    curpos += 1;
                    continue;
                }
                abs_off = (*data.offset(0 as isize) as LONG)
                    | ((*data.offset(1 as isize) as LONG) << 8)
                    | ((*data.offset(2 as isize) as LONG) << 16)
                    | ((*data.offset(3 as isize) as LONG) << 24);
                if abs_off >= -curpos && abs_off < filesize {
                    rel_off = if abs_off >= 0 as LONG {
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
                curpos += 5 as LONG;
            }
        }
    }
    return (DECR_OK as i32);
}
