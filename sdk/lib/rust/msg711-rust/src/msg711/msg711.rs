// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_531DF8B27D96: [u16; 4] = [0x0050u16, 0x0043, 0x004D, 0x0000];
pub static RUSTCONV_WSTR_DE8373F2AB49: [u16; 6] = [0x0041u16, 0x002D, 0x004C, 0x0061, 0x0077, 0x0000];
pub static RUSTCONV_WSTR_F65B934E48B1: [u16; 6] = [0x0055u16, 0x002D, 0x004C, 0x0061, 0x0077, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut PCM_Formats: [Format; 8] = [
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 8000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 8000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 11025 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 11025 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 22050 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 22050 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 44100 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 44100 as ::core::ffi::c_int,
    },
];

static mut ALaw_Formats: [Format; 8] = [
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 8000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 8000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 11025 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 11025 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 22050 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 22050 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 44100 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 44100 as ::core::ffi::c_int,
    },
];

static mut ULaw_Formats: [Format; 8] = [
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 8000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 8000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 11025 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 11025 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 22050 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 22050 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 44100 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 44100 as ::core::ffi::c_int,
    },
];

static mut seg_aend: [::core::ffi::c_short; 8] = [
    0x1f as ::core::ffi::c_int as ::core::ffi::c_short,
    0x3f as ::core::ffi::c_int as ::core::ffi::c_short,
    0x7f as ::core::ffi::c_int as ::core::ffi::c_short,
    0xff as ::core::ffi::c_int as ::core::ffi::c_short,
    0x1ff as ::core::ffi::c_int as ::core::ffi::c_short,
    0x3ff as ::core::ffi::c_int as ::core::ffi::c_short,
    0x7ff as ::core::ffi::c_int as ::core::ffi::c_short,
    0xfff as ::core::ffi::c_int as ::core::ffi::c_short,
];

static mut seg_uend: [::core::ffi::c_short; 8] = [
    0x3f as ::core::ffi::c_int as ::core::ffi::c_short,
    0x7f as ::core::ffi::c_int as ::core::ffi::c_short,
    0xff as ::core::ffi::c_int as ::core::ffi::c_short,
    0x1ff as ::core::ffi::c_int as ::core::ffi::c_short,
    0x3ff as ::core::ffi::c_int as ::core::ffi::c_short,
    0x7ff as ::core::ffi::c_int as ::core::ffi::c_short,
    0xfff as ::core::ffi::c_int as ::core::ffi::c_short,
    0x1fff as ::core::ffi::c_int as ::core::ffi::c_short,
];

static mut _u2a: [::core::ffi::c_uchar; 128] = [
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    12 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    13 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    15 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    16 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    17 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    18 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    19 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    21 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    22 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    23 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    24 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    25 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    27 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    29 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    31 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    34 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    35 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    36 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    37 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    39 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    41 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    44 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    48 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    49 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    50 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    51 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    54 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    56 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    57 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    58 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    59 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    60 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    66 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    67 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    68 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    77 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    79 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    83 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    84 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    85 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    86 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    87 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    89 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    90 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    91 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    92 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    93 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    94 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    95 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    96 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    97 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    98 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    99 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    100 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    101 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    102 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    103 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    104 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    105 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    106 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    107 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    108 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    110 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    111 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    112 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    113 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    114 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    115 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    116 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    117 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    118 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    119 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    120 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    121 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    122 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    123 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    124 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    125 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    126 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    127 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
];

static mut _a2u: [::core::ffi::c_uchar; 128] = [
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    13 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    15 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    16 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    17 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    18 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    19 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    21 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    22 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    23 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    24 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    25 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    26 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    27 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    28 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    29 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    30 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    31 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    32 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    32 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    34 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    34 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    35 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    35 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    36 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    37 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    39 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    41 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    44 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    45 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    47 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    48 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    48 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    49 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    49 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    50 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    51 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    54 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    56 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    57 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    58 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    59 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    60 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    66 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    67 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    68 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    77 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    79 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    81 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    83 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    84 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    85 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    86 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    87 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    89 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    90 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    91 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    92 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    93 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    94 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    95 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    96 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    97 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    98 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    99 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    100 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    101 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    102 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    103 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    104 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    105 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    106 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    107 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    108 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    109 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    110 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    111 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    112 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    113 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    114 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    115 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    116 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    117 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    118 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    119 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    120 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    121 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    122 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    123 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    124 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    125 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    126 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    127 as ::core::ffi::c_int as ::core::ffi::c_uchar,
];

static mut _a2l: [::core::ffi::c_ushort; 256] = [
    0xea80 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xeb80 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe880 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe980 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee80 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xef80 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xec80 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xed80 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe280 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe380 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe080 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe180 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe680 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe780 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe480 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe580 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf540 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf5c0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf440 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4c0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf740 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf7c0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf640 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6c0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf140 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf1c0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf040 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf0c0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf340 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3c0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf240 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf2c0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xaa00 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xae00 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa200 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa600 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xba00 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xbe00 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb200 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb600 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x8a00 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x8e00 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x8200 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x8600 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x9a00 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x9e00 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x9200 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x9600 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd500 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd700 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd100 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd300 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xdd00 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xdf00 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd900 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xdb00 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc500 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc700 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc100 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc300 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xcd00 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xcf00 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc900 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xcb00 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfea8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfeb8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfe88 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfe98 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfee8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfef8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfec8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfed8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfe28 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfe38 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfe08 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfe18 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfe68 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfe78 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfe48 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfe58 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xffa8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xffb8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xff88 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xff98 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xffe8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfff8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xffc8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xffd8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xff28 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xff38 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xff08 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xff18 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xff68 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xff78 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xff48 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xff58 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfaa0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfae0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfa20 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfa60 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfba0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfbe0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfb20 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfb60 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf8a0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf8e0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf820 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf860 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf9a0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf9e0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf920 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf960 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfd50 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfd70 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfd10 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfd30 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfdd0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfdf0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfd90 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfdb0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfc50 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfc70 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfc10 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfc30 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfcd0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfcf0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfc90 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfcb0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1580 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1480 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1780 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1680 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1180 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1080 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1380 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1280 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1d80 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1c80 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1f80 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1e80 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1980 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1880 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1b80 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1a80 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xac0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa40 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xbc0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb40 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x8c0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x840 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x9c0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x940 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xec0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe40 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfc0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf40 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xcc0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc40 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xdc0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd40 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x5600 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x5200 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x5e00 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x5a00 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x4600 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x4200 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x4e00 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x4a00 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x7600 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x7200 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x7e00 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x7a00 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x6600 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x6200 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x6e00 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x6a00 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b00 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2900 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2f00 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2d00 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2300 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2100 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2700 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2500 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3b00 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3900 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3f00 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3d00 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3300 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3100 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3700 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3500 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x158 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x148 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x178 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x168 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x118 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x108 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x138 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x128 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1d8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1c8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1f8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1e8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x198 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x188 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1b8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1a8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x58 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x48 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x78 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x68 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x18 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x38 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x98 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x88 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x560 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x520 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x5e0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x5a0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x460 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x420 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x4e0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x4a0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x760 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x720 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x7e0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x7a0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x660 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x620 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x6e0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x6a0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2b0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x290 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2f0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2d0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x230 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x210 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x270 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x250 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3b0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x390 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3f0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3d0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x330 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x310 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x370 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x350 as ::core::ffi::c_int as ::core::ffi::c_ushort,
];

static mut _u2l: [::core::ffi::c_ushort; 256] = [
    0x8284 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x8684 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x8a84 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x8e84 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x9284 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x9684 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x9a84 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x9e84 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa284 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa684 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xaa84 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xae84 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb284 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb684 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xba84 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xbe84 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc184 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc384 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc584 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc784 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc984 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xcb84 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xcd84 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xcf84 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd184 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd384 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd584 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd784 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd984 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xdb84 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xdd84 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xdf84 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe104 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe204 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe304 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe404 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe504 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe604 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe704 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe804 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe904 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xea04 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xeb04 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xec04 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xed04 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xee04 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xef04 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf004 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf0c4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf144 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf1c4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf244 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf2c4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf344 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3c4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf444 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4c4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf544 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf5c4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf644 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf6c4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf744 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf7c4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf844 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf8a4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf8e4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf924 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf964 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf9a4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf9e4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfa24 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfa64 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfaa4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfae4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfb24 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfb64 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfba4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfbe4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfc24 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfc64 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfc94 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfcb4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfcd4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfcf4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfd14 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfd34 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfd54 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfd74 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfd94 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfdb4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfdd4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfdf4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfe14 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfe34 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfe54 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfe74 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfe8c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfe9c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfeac as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfebc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfecc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfedc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfeec as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfefc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xff0c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xff1c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xff2c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xff3c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xff4c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xff5c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xff6c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xff7c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xff88 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xff90 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xff98 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xffa0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xffa8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xffb0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xffb8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xffc0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xffc8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xffd0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xffd8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xffe0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xffe8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfff0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xfff8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x7d7c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x797c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x757c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x717c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x6d7c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x697c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x657c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x617c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x5d7c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x597c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x557c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x517c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x4d7c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x497c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x457c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x417c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3e7c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3c7c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3a7c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x387c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x367c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x347c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x327c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x307c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2e7c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2c7c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2a7c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x287c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x267c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x247c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x227c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x207c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1efc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1dfc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1cfc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1bfc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1afc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x19fc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x18fc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x17fc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x16fc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x15fc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x14fc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x13fc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x12fc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x11fc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x10fc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xffc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf3c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xebc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe3c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xdbc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd3c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xcbc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc3c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xbbc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb3c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xabc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa3c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x9bc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x93c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x8bc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x83c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x7bc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x75c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x71c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x6dc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x69c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x65c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x61c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x5dc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x59c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x55c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x51c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x4dc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x49c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x45c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x41c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x3dc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x39c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x36c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x34c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x32c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x30c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2ec as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2cc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x2ac as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x26c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x24c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x22c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x20c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1ec as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1cc as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x1ac as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x18c as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x174 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x164 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x154 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x144 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x134 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x124 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x114 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x104 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xf4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xe4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xd4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xc4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xb4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0xa4 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x94 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x84 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x78 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x70 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x68 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x60 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x58 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x50 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x48 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x40 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x38 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x30 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x28 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x20 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x18 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x10 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0x8 as ::core::ffi::c_int as ::core::ffi::c_ushort,
    0 as ::core::ffi::c_int as ::core::ffi::c_ushort,
];

// WINE_DEFAULT_DEBUG_CHANNEL(g711): debug channel declaration, emitted by the debug-macro layer

#[repr(C)]
pub struct AcmG711Data {
    // C: `void (*convert)(...)` -- a nullable pointer, set per format in ADPCM_Reset/Prepare.
    pub convert: Option<
        unsafe extern "C" fn(
            adsi: PACMDRVSTREAMINSTANCE,
            arg1: *const u8,
            arg2: LPDWORD,
            arg3: *mut u8,
            arg4: LPDWORD,
        ),
    >,
}

pub type PAcmG711Data = *mut AcmG711Data;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct Format {
    pub nChannels: i32,
    pub nBits: i32,
    pub rate: i32,
}

pub type PFormat = *mut Format;

pub const SIGN_BIT: i32 = 0x80;
pub const QUANT_MASK: i32 = 0xf;
pub const NSEGS: i32 = 8;
pub const SEG_SHIFT: i32 = 4;
pub const SEG_MASK: i32 = 0x70;
pub const BIAS: i32 = 0x84;
pub const CLIP: i32 = 8159;
unsafe extern "C" fn G711_drvOpen(str: LPCSTR) -> LRESULT {
    1
}

unsafe extern "C" fn G711_drvClose(dwDevID: DWORD_PTR) -> LRESULT {
    1
}

unsafe extern "C" fn G711_GetFormatIndex(wfx: *const WAVEFORMATEX) -> DWORD {
    let mut i: i32;
    let mut hi: i32;
    let mut fmts: *const Format;
    match ((*wfx).wFormatTag as i32) as u32 {
        WAVE_FORMAT_PCM => {
            hi = ARRAY_SIZE!(PCM_Formats) as i32;
            fmts = core::ptr::addr_of!(PCM_Formats) as *const Format;
        }
        WAVE_FORMAT_ALAW => {
            hi = ARRAY_SIZE!(ALaw_Formats) as i32;
            fmts = core::ptr::addr_of!(ALaw_Formats) as *const Format;
        }
        WAVE_FORMAT_MULAW => {
            hi = ARRAY_SIZE!(ULaw_Formats) as i32;
            fmts = core::ptr::addr_of!(ULaw_Formats) as *const Format;
        }
        _ => return 0xFFFFFFFF,
    }
    i = 0;
    while i < hi {
        if (*wfx).nChannels as i32 == (*fmts.offset(i as isize)).nChannels
            && (*wfx).nSamplesPerSec == (*fmts.offset(i as isize)).rate as DWORD
            && (*wfx).wBitsPerSample as i32 == (*fmts.offset(i as isize)).nBits
        {
            return i as DWORD;
        }
        i += 1;
    }
    return 0xFFFFFFFF;
}

unsafe extern "C" fn R16(src: *const u8) -> i16 {
    return ((*src.add(0) as u16)
        | ((*src.add(1) as u16) << 8)) as i16;
}

unsafe extern "C" fn W16(dst: *mut u8, s: i16) {
    *dst.offset(0 as isize) = LOBYTE!(s);
    *dst.offset(1 as isize) = HIBYTE!(s);
}

unsafe extern "C" fn search(
    mut val: ::core::ffi::c_int,
    mut table: *const ::core::ffi::c_short,
    mut size: ::core::ffi::c_int,
) -> ::core::ffi::c_short {
    let mut i: ::core::ffi::c_int;
    i = 0;
    while i < size {
        let fresh15 = table;
        table = table.offset(1);
        if val <= *fresh15 as ::core::ffi::c_int {
            return i as ::core::ffi::c_short;
        }
        i += 1;
    }
    return size as ::core::ffi::c_short;
}

unsafe extern "C" fn linear2alaw(mut pcm_val: ::core::ffi::c_int) -> ::core::ffi::c_uchar {
    let mut mask: ::core::ffi::c_int = 0;
    let mut seg: ::core::ffi::c_int = 0;
    let mut aval: ::core::ffi::c_uchar = 0;
    pcm_val = pcm_val >> 3;
    if pcm_val >= 0 {
        mask = 0xD5;
    } else {
        mask = 0x55;
        pcm_val = -pcm_val - 1;
    }
    seg = search(
        pcm_val,
        ::core::ptr::addr_of!(seg_aend) as *const ::core::ffi::c_short,
        8,
    ) as ::core::ffi::c_int;
    if seg >= 8 {
        return (0x7F ^ mask) as ::core::ffi::c_uchar;
    } else {
        aval = ((seg as ::core::ffi::c_uchar as ::core::ffi::c_int) << SEG_SHIFT)
            as ::core::ffi::c_uchar;
        if seg < 2 {
            aval = (aval as ::core::ffi::c_int
                | ((pcm_val >> 1) & QUANT_MASK))
                as ::core::ffi::c_uchar;
        } else {
            aval = (aval as ::core::ffi::c_int
                | ((pcm_val >> seg) & QUANT_MASK))
                as ::core::ffi::c_uchar;
        }
        return (aval as ::core::ffi::c_int ^ mask) as ::core::ffi::c_uchar;
    }
}

unsafe extern "C" fn alaw2linear(mut a_val: ::core::ffi::c_uchar) -> ::core::ffi::c_int {
    let mut t: ::core::ffi::c_int;
    let mut seg: ::core::ffi::c_int;

    a_val ^= 0x55 as ::core::ffi::c_uchar;

    t = ((a_val as ::core::ffi::c_int) & QUANT_MASK) << 4;
    seg = (((a_val as ::core::ffi::c_uint) & (SEG_MASK as u32)) >> SEG_SHIFT) as ::core::ffi::c_int;
    if seg == 0 {
        t += 8;
    } else if seg == 1 {
        t += 0x108;
    } else {
        t += 0x108;
        t <<= seg - 1;
    }
    return if ((a_val as ::core::ffi::c_int) & SIGN_BIT) != 0 { t } else { -t };
}

unsafe extern "C" fn linear2ulaw(mut pcm_val: i16) -> u8 {
    let mask: i16;
    let seg: i16;
    let mut uval: u8;

    /* Get the sign and the magnitude of the value. */
    pcm_val = (pcm_val as i32 >> 2) as i16;
    if (pcm_val as i32) < 0 {
        pcm_val = (-(pcm_val as i32)) as i16;
        mask = 0x7F as i16;
    } else {
        mask = 0xFF as i16;
    }
    if (pcm_val as i32) > CLIP {
        pcm_val = CLIP as i16;
    }
    pcm_val = (pcm_val as i32 + (BIAS >> 2)) as i16;

    /* Convert the scaled magnitude to segment number. */
    seg = search(
        pcm_val as i32,
        core::ptr::addr_of!(seg_uend) as *const i16,
        8,
    );

    /*
     * Combine the sign, segment, quantization bits;
     * and complement the code word.
     */
    if (seg as i32) >= 8 {
        /* out of range, return maximum value. */
        return (0x7F ^ mask as i32) as u8;
    } else {
        uval = ((((seg as i32) << 4) as u8 as i32)
            | (((pcm_val as i32) >> (seg as i32 + 1)) & 0xF))
            as u8;
        return (uval as i32 ^ mask as i32) as u8;
    }
}

unsafe extern "C" fn ulaw2linear(mut u_val: u8) -> i16 {
    let mut t: i16;

    /* Complement to obtain normal u-law value. */
    u_val = !u_val;

    /*
     * Extract and bias the quantization bits. Then
     * shift up by the segment number and subtract out the bias.
     */
    t = (((u_val & (QUANT_MASK as u8)) as i16) << 3) + (BIAS as i16);
    t <<= ((u_val as u32) & (SEG_MASK as u32)) >> SEG_SHIFT;

    return if (u_val & (SIGN_BIT as u8)) != 0 {
        (BIAS - (t) as i32) as i16
    } else {
        t - (BIAS as i16)
    };
}

unsafe extern "C" fn alaw2ulaw(mut aval: u8) -> u8 {
    aval &= 0xff as u8;
    return ((if (aval & 0x80 as u8) != 0 {
        0xFF ^ _a2u[(aval ^ 0xD5 as u8) as usize] as i32
    } else {
        0x7F ^ _a2u[(aval ^ 0x55 as u8) as usize] as i32
    }) as u8);
}

unsafe extern "C" fn ulaw2alaw(mut uval: u8) -> u8 {
    uval &= 0xff as u8;
    return (if (uval as i32 & 0x80 as i32) != 0 {
        (0xD5 as i32 ^ (_u2a[(0xFF ^ uval) as usize] as i32 - 1 as i32))
    } else {
        (0x55 as i32 ^ (_u2a[(0x7F ^ uval) as usize] as i32 - 1 as i32))
    }) as u8;
}

unsafe extern "C" fn cvtXXalaw16K(
    adsi: PACMDRVSTREAMINSTANCE,
    mut src: *const u8,
    srcsize: LPDWORD,
    mut dst: *mut u8,
    dstsize: LPDWORD,
) {
    let mut len: DWORD = min!(*srcsize, *dstsize / 2);
    let mut i: DWORD;
    let mut w: i16;

    *srcsize = len;
    *dstsize = len * 2;
    i = 0;
    while i < len {
        let fresh = src;
        src = src.add(1);
        w = alaw2linear(*fresh) as i16;
        W16(dst, w);
        dst = dst.add(2);
        i = i + 1;
    }
}

unsafe extern "C" fn cvtXX16alawK(
    mut adsi: PACMDRVSTREAMINSTANCE,
    mut src: *const u8,
    mut srcsize: LPDWORD,
    mut dst: *mut u8,
    mut dstsize: LPDWORD,
) {
    let mut len: DWORD = min!(*srcsize / 2, *dstsize);
    let mut i: DWORD;
    *srcsize = len * 2;
    *dstsize = len;
    i = 0;
    while i < len {
        let fresh17 = dst;
        dst = dst.add(1);
        *fresh17 = linear2alaw(R16(src) as i32);
        src = src.add(2);
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn cvtXXulaw16K(mut adsi: PACMDRVSTREAMINSTANCE, mut src: *const ::core::ffi::c_uchar, mut srcsize: LPDWORD, mut dst: *mut ::core::ffi::c_uchar, mut dstsize: LPDWORD) {
    let mut len: DWORD = min!(*srcsize, *dstsize / 2);
    let mut i: DWORD;
    let mut w: ::core::ffi::c_short;
    *srcsize = len;
    *dstsize = len * 2;
    i = 0;
    while i < len {
        let fresh18 = src;
        src = src.offset(1);
        w = ulaw2linear(*fresh18);
        W16(dst, w);
        dst = dst.offset(2 as isize);
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn cvtXX16ulawK(mut adsi: PACMDRVSTREAMINSTANCE, mut src: *const u8, mut srcsize: LPDWORD, mut dst: *mut u8, mut dstsize: LPDWORD) {
    let mut len: DWORD = min!(*srcsize / 2, *dstsize);
    let mut i: DWORD;

    *srcsize = len * 2;
    *dstsize = len;
    i = 0;
    while i < len {
        *dst = linear2ulaw(R16(src));
        dst = dst.add(1);
        src = src.offset(2 as isize);
        i += 1;
    }
}

unsafe extern "C" fn cvtXXalawulawK(
    mut adsi: PACMDRVSTREAMINSTANCE,
    mut src: *const ::core::ffi::c_uchar,
    mut srcsize: LPDWORD,
    mut dst: *mut ::core::ffi::c_uchar,
    mut dstsize: LPDWORD,
) {
    let mut len: DWORD = if *srcsize < *dstsize {
        *srcsize
    } else {
        *dstsize
    };
    let mut i: DWORD = 0;
    *srcsize = len;
    *dstsize = len;
    i = 0 as DWORD;
    while i < len {
        let fresh20 = src;
        src = src.offset(1);
        let fresh21 = dst;
        dst = dst.offset(1);
        *fresh21 = alaw2ulaw(*fresh20);
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn cvtXXulawalawK(adsi: PACMDRVSTREAMINSTANCE, src: *const u8, srcsize: LPDWORD, dst: *mut u8, dstsize: LPDWORD) {
    let mut src = src;
    let mut dst = dst;
    let mut len: DWORD = min!(*srcsize, *dstsize);
    let mut i: DWORD;

    *srcsize = len;
    *dstsize = len;

    i = 0;
    while i < len {
        *dst = ulaw2alaw(*src);
        src = src.add(1);
        dst = dst.add(1);
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn G711_DriverDetails(add: PACMDRIVERDETAILSW) -> LRESULT {
    (*add).fccType = ACMDRIVERDETAILS_FCCTYPE_AUDIOCODEC;
    (*add).fccComp = ACMDRIVERDETAILS_FCCCOMP_UNDEFINED;
    (*add).wMid = (MM_MICROSOFT as u16);
    (*add).wPid = (MM_MSFT_ACM_G711 as u16);
    (*add).vdwACM = 0x01000000;
    (*add).vdwDriver = 0x01000000;
    (*add).fdwSupport = ACMDRIVERDETAILS_SUPPORTF_CODEC;
    (*add).cFormatTags = 3; /* PCM, G711 A-LAW & MU-LAW */
    (*add).cFilterTags = 0;
    (*add).hicon = core::ptr::null_mut();
    MultiByteToWideChar(
        CP_ACP,
        0,
        b"Microsoft CCITT G.711\0".as_ptr() as LPCSTR,
        -1,
        &raw mut (*add).szShortName as LPWSTR,
        (ARRAY_SIZE_PACKED!((*add).szShortName)) as i32
    );
    MultiByteToWideChar(
        CP_ACP,
        0,
        b"Wine G711 converter\0".as_ptr() as LPCSTR,
        -1,
        &raw mut (*add).szLongName as LPWSTR,
        (ARRAY_SIZE_PACKED!((*add).szLongName)) as i32
    );
    MultiByteToWideChar(
        CP_ACP,
        0,
        b"Brought to you by the Wine team...\0".as_ptr() as LPCSTR,
        -1,
        &raw mut (*add).szCopyright as LPWSTR,
        (ARRAY_SIZE_PACKED!((*add).szCopyright)) as i32
    );
    MultiByteToWideChar(
        CP_ACP,
        0,
        b"Refer to LICENSE file\0".as_ptr() as LPCSTR,
        -1,
        &raw mut (*add).szLicensing as LPWSTR,
        (ARRAY_SIZE_PACKED!((*add).szLicensing)) as i32
    );
    (*add).szFeatures[0] = 0;

    return (MMSYSERR_NOERROR) as LRESULT;
}

unsafe extern "C" fn G711_FormatTagDetails(aftd: PACMFORMATTAGDETAILSW, dwQuery: DWORD) -> LRESULT {
    let mut inner: bool = false;
    match dwQuery {
        ACM_FORMATTAGDETAILSF_INDEX => {
            if (*aftd).dwFormatTagIndex >= 3 {
                return (ACMERR_NOTPOSSIBLE) as LRESULT;
            }
        }
        ACM_FORMATTAGDETAILSF_LARGESTSIZE => {
            if (*aftd).dwFormatTag == WAVE_FORMAT_UNKNOWN {
                (*aftd).dwFormatTagIndex = 1;
            } else {
                /* fall through */
                inner = true;
            }
        }
        ACM_FORMATTAGDETAILSF_FORMATTAG => {
            inner = true;
        }
        _ => {
            WARN!("Unsupported query %08lx\n", dwQuery);
            return (MMSYSERR_NOTSUPPORTED) as LRESULT;
        }
    }

    if inner {
        match (*aftd).dwFormatTag {
            WAVE_FORMAT_PCM => {
                (*aftd).dwFormatTagIndex = 0;
            }
            WAVE_FORMAT_ALAW => {
                (*aftd).dwFormatTagIndex = 1;
            }
            WAVE_FORMAT_MULAW => {
                (*aftd).dwFormatTagIndex = 2;
            }
            _ => {
                return (ACMERR_NOTPOSSIBLE) as LRESULT;
            }
        }
    }

    (*aftd).fdwSupport = ACMDRIVERDETAILS_SUPPORTF_CODEC;
    match (*aftd).dwFormatTagIndex {
        0 => {
            (*aftd).dwFormatTag = WAVE_FORMAT_PCM;
            (*aftd).cbFormatSize = core::mem::size_of::<PCMWAVEFORMAT>() as DWORD;
            (*aftd).cStandardFormats = ARRAY_SIZE!(PCM_Formats) as DWORD;
            lstrcpyW(
                core::ptr::addr_of_mut!((*aftd).szFormatTag) as LPWSTR,
                RUSTCONV_WSTR_531DF8B27D96.as_ptr(),
            );
        }
        1 => {
            (*aftd).dwFormatTag = WAVE_FORMAT_ALAW;
            (*aftd).cbFormatSize = core::mem::size_of::<WAVEFORMATEX>() as DWORD;
            (*aftd).cStandardFormats = ARRAY_SIZE!(ALaw_Formats) as DWORD;
            lstrcpyW(
                core::ptr::addr_of_mut!((*aftd).szFormatTag) as LPWSTR,
                RUSTCONV_WSTR_DE8373F2AB49.as_ptr(),
            );
        }
        2 => {
            (*aftd).dwFormatTag = WAVE_FORMAT_MULAW;
            (*aftd).cbFormatSize = core::mem::size_of::<WAVEFORMATEX>() as DWORD;
            (*aftd).cStandardFormats = ARRAY_SIZE!(ULaw_Formats) as DWORD;
            lstrcpyW(
                core::ptr::addr_of_mut!((*aftd).szFormatTag) as LPWSTR,
                RUSTCONV_WSTR_F65B934E48B1.as_ptr(),
            );
        }
        _ => {}
    }
    return (MMSYSERR_NOERROR) as LRESULT;
}

unsafe extern "C" fn G711_FormatDetails(afd: PACMFORMATDETAILSW, dwQuery: DWORD) -> LRESULT {
    match dwQuery {
        ACM_FORMATDETAILSF_FORMAT => {
            if G711_GetFormatIndex((*afd).pwfx as *const WAVEFORMATEX) == 0xFFFFFFFF as DWORD {
                return ACMERR_NOTPOSSIBLE as LRESULT;
            }
        }
        ACM_FORMATDETAILSF_INDEX => {
            (*(*afd).pwfx).wFormatTag = (*afd).dwFormatTag as WORD;
            match (*afd).dwFormatTag {
                WAVE_FORMAT_PCM => {
                    if (*afd).dwFormatIndex >= ARRAY_SIZE!(PCM_Formats) as DWORD {
                        return ACMERR_NOTPOSSIBLE as LRESULT;
                    }
                    (*(*afd).pwfx).nChannels = PCM_Formats[(*afd).dwFormatIndex as usize].nChannels as WORD;
                    (*(*afd).pwfx).nSamplesPerSec = PCM_Formats[(*afd).dwFormatIndex as usize].rate as DWORD;
                    (*(*afd).pwfx).wBitsPerSample = PCM_Formats[(*afd).dwFormatIndex as usize].nBits as WORD;
                    (*(*afd).pwfx).nBlockAlign = (*(*afd).pwfx).nChannels * 2 as WORD;
                    (*(*afd).pwfx).nAvgBytesPerSec = (*(*afd).pwfx).nSamplesPerSec.wrapping_mul((*(*afd).pwfx).nBlockAlign as DWORD);
                }
                WAVE_FORMAT_ALAW => {
                    if (*afd).dwFormatIndex >= ARRAY_SIZE!(ALaw_Formats) as DWORD {
                        return ACMERR_NOTPOSSIBLE as LRESULT;
                    }
                    (*(*afd).pwfx).nChannels = ALaw_Formats[(*afd).dwFormatIndex as usize].nChannels as WORD;
                    (*(*afd).pwfx).nSamplesPerSec = ALaw_Formats[(*afd).dwFormatIndex as usize].rate as DWORD;
                    (*(*afd).pwfx).wBitsPerSample = ALaw_Formats[(*afd).dwFormatIndex as usize].nBits as WORD;
                    (*(*afd).pwfx).nBlockAlign = ALaw_Formats[(*afd).dwFormatIndex as usize].nChannels as WORD;
                    (*(*afd).pwfx).nAvgBytesPerSec = (*(*afd).pwfx).nSamplesPerSec.wrapping_mul((*(*afd).pwfx).nChannels as DWORD);
                    (*(*afd).pwfx).cbSize = 0 as WORD;
                }
                WAVE_FORMAT_MULAW => {
                    if (*afd).dwFormatIndex >= ARRAY_SIZE!(ULaw_Formats) as DWORD {
                        return ACMERR_NOTPOSSIBLE as LRESULT;
                    }
                    (*(*afd).pwfx).nChannels = ULaw_Formats[(*afd).dwFormatIndex as usize].nChannels as WORD;
                    (*(*afd).pwfx).nSamplesPerSec = ULaw_Formats[(*afd).dwFormatIndex as usize].rate as DWORD;
                    (*(*afd).pwfx).wBitsPerSample = ULaw_Formats[(*afd).dwFormatIndex as usize].nBits as WORD;
                    (*(*afd).pwfx).nBlockAlign = ULaw_Formats[(*afd).dwFormatIndex as usize].nChannels as WORD;
                    (*(*afd).pwfx).nAvgBytesPerSec = (*(*afd).pwfx).nSamplesPerSec.wrapping_mul((*(*afd).pwfx).nChannels as DWORD);
                    (*(*afd).pwfx).cbSize = 0 as WORD;
                }
                _ => {
                    WARN!("Unsupported tag %08lx\n", (*afd).dwFormatTag);
                    return MMSYSERR_INVALPARAM as LRESULT;
                }
            }
        }
        _ => {
            WARN!("Unsupported query %08lx\n", dwQuery);
            return MMSYSERR_NOTSUPPORTED as LRESULT;
        }
    }
    (*afd).fdwSupport = ACMDRIVERDETAILS_SUPPORTF_CODEC as DWORD;
    (*afd).szFormat[0 as usize] = 0 as WCHAR;

    return MMSYSERR_NOERROR as LRESULT;
}

unsafe extern "C" fn G711_FormatSuggest(mut adfs: PACMDRVFORMATSUGGEST) -> LRESULT {
    if ((*adfs).cbwfxSrc as usize) < ::core::mem::size_of::<PCMWAVEFORMAT>() as usize
        || ((*adfs).cbwfxDst as usize) < ::core::mem::size_of::<PCMWAVEFORMAT>() as usize
        || G711_GetFormatIndex((*adfs).pwfxSrc as *const WAVEFORMATEX) == 0xFFFFFFFF as DWORD
    {
        return ACMERR_NOTPOSSIBLE as LRESULT;
    }
    if (*adfs).fdwSuggest & ACM_FORMATSUGGESTF_NCHANNELS as DWORD == 0 {
        (*(*adfs).pwfxDst).nChannels = (*(*adfs).pwfxSrc).nChannels;
    }
    if (*adfs).fdwSuggest & ACM_FORMATSUGGESTF_NSAMPLESPERSEC as DWORD == 0 {
        (*(*adfs).pwfxDst).nSamplesPerSec = (*(*adfs).pwfxSrc).nSamplesPerSec;
    }
    if (*adfs).fdwSuggest & ACM_FORMATSUGGESTF_WBITSPERSAMPLE as DWORD == 0 {
        if (*(*adfs).pwfxSrc).wFormatTag as ::core::ffi::c_int == (WAVE_FORMAT_PCM as i32) {
            (*(*adfs).pwfxDst).wBitsPerSample = 8 as WORD;
        } else {
            (*(*adfs).pwfxDst).wBitsPerSample = 16 as WORD;
        }
    }
    if (*adfs).fdwSuggest & ACM_FORMATSUGGESTF_WFORMATTAG as DWORD == 0 {
        match ((*(*adfs).pwfxSrc).wFormatTag as ::core::ffi::c_int) as u32 {
            WAVE_FORMAT_PCM => {
                (*(*adfs).pwfxDst).wFormatTag = WAVE_FORMAT_ALAW as WORD;
            }
            WAVE_FORMAT_ALAW => {
                (*(*adfs).pwfxDst).wFormatTag = WAVE_FORMAT_PCM as WORD;
            }
            WAVE_FORMAT_MULAW => {
                (*(*adfs).pwfxDst).wFormatTag = WAVE_FORMAT_PCM as WORD;
            }
            _ => {}
        }
    }
    if G711_GetFormatIndex((*adfs).pwfxDst as *const WAVEFORMATEX) == 0xFFFFFFFF as DWORD {
        return ACMERR_NOTPOSSIBLE as LRESULT;
    }
    match ((*(*adfs).pwfxDst).wFormatTag as ::core::ffi::c_int) as u32 {
        WAVE_FORMAT_PCM => {
            (*(*adfs).pwfxDst).nBlockAlign = ((*(*adfs).pwfxDst).nChannels as ::core::ffi::c_int
                * 2 as ::core::ffi::c_int) as WORD;
            (*(*adfs).pwfxDst).nAvgBytesPerSec = (*(*adfs).pwfxDst)
                .nSamplesPerSec
                .wrapping_mul((*(*adfs).pwfxDst).nBlockAlign as DWORD);
        }
        WAVE_FORMAT_ALAW => {
            (*(*adfs).pwfxDst).nBlockAlign = (*(*adfs).pwfxDst).nChannels;
            (*(*adfs).pwfxDst).nAvgBytesPerSec = (*(*adfs).pwfxDst)
                .nSamplesPerSec
                .wrapping_mul((*(*adfs).pwfxSrc).nChannels as DWORD);
        }
        WAVE_FORMAT_MULAW => {
            (*(*adfs).pwfxDst).nBlockAlign = (*(*adfs).pwfxDst).nChannels;
            (*(*adfs).pwfxDst).nAvgBytesPerSec = (*(*adfs).pwfxDst)
                .nSamplesPerSec
                .wrapping_mul((*(*adfs).pwfxSrc).nChannels as DWORD);
        }
        _ => {}
    }
    return MMSYSERR_NOERROR as LRESULT;
}

unsafe extern "C" fn G711_Reset(adsi: PACMDRVSTREAMINSTANCE, aad: *mut AcmG711Data) {}

unsafe extern "C" fn G711_StreamOpen(adsi: PACMDRVSTREAMINSTANCE) -> LRESULT {
    let mut aad: *mut AcmG711Data;

    assert!(((*adsi).fdwOpen & ACM_STREAMOPENF_ASYNC) == 0);

    if G711_GetFormatIndex((*adsi).pwfxSrc as *const WAVEFORMATEX) == 0xFFFFFFFF
        || G711_GetFormatIndex((*adsi).pwfxDst as *const WAVEFORMATEX) == 0xFFFFFFFF
    {
        return ACMERR_NOTPOSSIBLE as LRESULT;
    }

    aad = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        core::mem::size_of::<AcmG711Data>() as SIZE_T,
    ) as *mut AcmG711Data;
    if aad as usize == 0 {
        return MMSYSERR_NOMEM as LRESULT;
    }

    (*adsi).dwDriver = aad as DWORD_PTR;

    'theEnd: {
        if (*(*adsi).pwfxSrc).wFormatTag == (WAVE_FORMAT_PCM as u16)
            && (*(*adsi).pwfxDst).wFormatTag == (WAVE_FORMAT_PCM as u16)
        {
            break 'theEnd;
        } else if (*(*adsi).pwfxSrc).wFormatTag == (WAVE_FORMAT_ALAW as u16)
            && (*(*adsi).pwfxDst).wFormatTag == (WAVE_FORMAT_PCM as u16)
        {
            /* resampling or mono <=> stereo not available
             * G711 algo only define 16 bit per sample output
             */
            if (*(*adsi).pwfxSrc).nSamplesPerSec != (*(*adsi).pwfxDst).nSamplesPerSec
                || (*(*adsi).pwfxSrc).nChannels != (*(*adsi).pwfxDst).nChannels
                || (*(*adsi).pwfxDst).wBitsPerSample != 16
            {
                break 'theEnd;
            }

            /* g711 A-Law decoding... */
            if (*(*adsi).pwfxDst).wBitsPerSample == 16 {
                (*aad).convert = Some(cvtXXalaw16K);
            }
        } else if (*(*adsi).pwfxSrc).wFormatTag == (WAVE_FORMAT_PCM as u16)
            && (*(*adsi).pwfxDst).wFormatTag == (WAVE_FORMAT_ALAW as u16)
        {
            if (*(*adsi).pwfxSrc).nSamplesPerSec != (*(*adsi).pwfxDst).nSamplesPerSec
                || (*(*adsi).pwfxSrc).nChannels != (*(*adsi).pwfxDst).nChannels
                || (*(*adsi).pwfxSrc).wBitsPerSample != 16
            {
                break 'theEnd;
            }

            /* g711 coding... */
            if (*(*adsi).pwfxSrc).wBitsPerSample == 16 {
                (*aad).convert = Some(cvtXX16alawK);
            }
        } else if (*(*adsi).pwfxSrc).wFormatTag == (WAVE_FORMAT_MULAW as u16)
            && (*(*adsi).pwfxDst).wFormatTag == (WAVE_FORMAT_PCM as u16)
        {
            /* resampling or mono <=> stereo not available
             * G711 algo only define 16 bit per sample output
             */
            if (*(*adsi).pwfxSrc).nSamplesPerSec != (*(*adsi).pwfxDst).nSamplesPerSec
                || (*(*adsi).pwfxSrc).nChannels != (*(*adsi).pwfxDst).nChannels
                || (*(*adsi).pwfxDst).wBitsPerSample != 16
            {
                break 'theEnd;
            }

            /* g711 MU-Law decoding... */
            if (*(*adsi).pwfxDst).wBitsPerSample == 16 {
                (*aad).convert = Some(cvtXXulaw16K);
            }
        } else if (*(*adsi).pwfxSrc).wFormatTag == (WAVE_FORMAT_PCM as u16)
            && (*(*adsi).pwfxDst).wFormatTag == (WAVE_FORMAT_MULAW as u16)
        {
            if (*(*adsi).pwfxSrc).nSamplesPerSec != (*(*adsi).pwfxDst).nSamplesPerSec
                || (*(*adsi).pwfxSrc).nChannels != (*(*adsi).pwfxDst).nChannels
                || (*(*adsi).pwfxSrc).wBitsPerSample != 16
            {
                break 'theEnd;
            }

            /* g711 coding... */
            if (*(*adsi).pwfxSrc).wBitsPerSample == 16 {
                (*aad).convert = Some(cvtXX16ulawK);
            }
        } else if (*(*adsi).pwfxSrc).wFormatTag == (WAVE_FORMAT_MULAW as u16)
            && (*(*adsi).pwfxDst).wFormatTag == (WAVE_FORMAT_ALAW as u16)
        {
            if (*(*adsi).pwfxSrc).nSamplesPerSec != (*(*adsi).pwfxDst).nSamplesPerSec
                || (*(*adsi).pwfxSrc).nChannels != (*(*adsi).pwfxDst).nChannels
            {
                break 'theEnd;
            }

            /* MU-Law => A-Law... */
            (*aad).convert = Some(cvtXXulawalawK);
        } else if (*(*adsi).pwfxSrc).wFormatTag == (WAVE_FORMAT_ALAW as u16)
            && (*(*adsi).pwfxDst).wFormatTag == (WAVE_FORMAT_MULAW as u16)
        {
            if (*(*adsi).pwfxSrc).nSamplesPerSec != (*(*adsi).pwfxDst).nSamplesPerSec
                || (*(*adsi).pwfxSrc).nChannels != (*(*adsi).pwfxDst).nChannels
            {
                break 'theEnd;
            }

            /* A-Law => MU-Law... */
            (*aad).convert = Some(cvtXXalawulawK);
        } else {
            break 'theEnd;
        }

        G711_Reset(adsi, aad);

        return MMSYSERR_NOERROR as LRESULT;
    }

    // theEnd:
    HeapFree(
        GetProcessHeap(),
        0 as DWORD,
        aad as PVOID,
    );
    (*adsi).dwDriver = 0 as DWORD_PTR;
    return MMSYSERR_NOTSUPPORTED as LRESULT;
}

unsafe extern "C" fn G711_StreamClose(adsi: PACMDRVSTREAMINSTANCE) -> LRESULT {
    HeapFree(GetProcessHeap(), 0, (*adsi).dwDriver as *mut core::ffi::c_void);
    return (MMSYSERR_NOERROR) as LRESULT;
}

unsafe extern "C" fn G711_StreamSize(
    adsi: *const ACMDRVSTREAMINSTANCE,
    adss: PACMDRVSTREAMSIZE,
) -> LRESULT {
    match (*adss).fdwSize {
        ACM_STREAMSIZEF_DESTINATION => {
            /* cbDstLength => cbSrcLength */
            if (*(*adsi).pwfxSrc).wFormatTag as ::core::ffi::c_int == (WAVE_FORMAT_PCM as i32)
                && ((*(*adsi).pwfxDst).wFormatTag as ::core::ffi::c_int == (WAVE_FORMAT_ALAW as i32)
                    || (*(*adsi).pwfxDst).wFormatTag as ::core::ffi::c_int == (WAVE_FORMAT_MULAW as i32))
            {
                (*adss).cbSrcLength = (*adss).cbDstLength.wrapping_mul(2 as DWORD);
            } else if ((*(*adsi).pwfxSrc).wFormatTag as ::core::ffi::c_int == (WAVE_FORMAT_ALAW as i32)
                || (*(*adsi).pwfxSrc).wFormatTag as ::core::ffi::c_int == (WAVE_FORMAT_MULAW as i32))
                && (*(*adsi).pwfxDst).wFormatTag as ::core::ffi::c_int == (WAVE_FORMAT_PCM as i32)
            {
                (*adss).cbSrcLength = (*adss).cbDstLength.wrapping_div(2 as DWORD);
            } else if ((*(*adsi).pwfxSrc).wFormatTag as ::core::ffi::c_int == (WAVE_FORMAT_ALAW as i32)
                || (*(*adsi).pwfxSrc).wFormatTag as ::core::ffi::c_int == (WAVE_FORMAT_MULAW as i32))
                && ((*(*adsi).pwfxDst).wFormatTag as ::core::ffi::c_int == (WAVE_FORMAT_ALAW as i32)
                    || (*(*adsi).pwfxDst).wFormatTag as ::core::ffi::c_int == (WAVE_FORMAT_MULAW as i32))
            {
                (*adss).cbSrcLength = (*adss).cbDstLength;
            } else {
                return MMSYSERR_NOTSUPPORTED as LRESULT;
            }
        }
        ACM_STREAMSIZEF_SOURCE => {
            /* cbSrcLength => cbDstLength */
            if (*(*adsi).pwfxSrc).wFormatTag as ::core::ffi::c_int == (WAVE_FORMAT_PCM as i32)
                && ((*(*adsi).pwfxDst).wFormatTag as ::core::ffi::c_int == (WAVE_FORMAT_ALAW as i32)
                    || (*(*adsi).pwfxDst).wFormatTag as ::core::ffi::c_int == (WAVE_FORMAT_MULAW as i32))
            {
                (*adss).cbDstLength = (*adss).cbSrcLength.wrapping_div(2 as DWORD);
            } else if ((*(*adsi).pwfxSrc).wFormatTag as ::core::ffi::c_int == (WAVE_FORMAT_ALAW as i32)
                || (*(*adsi).pwfxSrc).wFormatTag as ::core::ffi::c_int == (WAVE_FORMAT_MULAW as i32))
                && (*(*adsi).pwfxDst).wFormatTag as ::core::ffi::c_int == (WAVE_FORMAT_PCM as i32)
            {
                (*adss).cbDstLength = (*adss).cbSrcLength.wrapping_mul(2 as DWORD);
            } else if ((*(*adsi).pwfxSrc).wFormatTag as ::core::ffi::c_int == (WAVE_FORMAT_ALAW as i32)
                || (*(*adsi).pwfxSrc).wFormatTag as ::core::ffi::c_int == (WAVE_FORMAT_MULAW as i32))
                && ((*(*adsi).pwfxDst).wFormatTag as ::core::ffi::c_int == (WAVE_FORMAT_ALAW as i32)
                    || (*(*adsi).pwfxDst).wFormatTag as ::core::ffi::c_int == (WAVE_FORMAT_MULAW as i32))
            {
                (*adss).cbDstLength = (*adss).cbSrcLength;
            } else {
                return MMSYSERR_NOTSUPPORTED as LRESULT;
            }
        }
        _ => {
            WARN!("Unsupported query %08lx\n", (*adss).fdwSize);
            return MMSYSERR_NOTSUPPORTED as LRESULT;
        }
    }
    return MMSYSERR_NOERROR as LRESULT;
}

unsafe extern "C" fn G711_StreamConvert(
    mut adsi: PACMDRVSTREAMINSTANCE,
    mut adsh: PACMDRVSTREAMHEADER,
) -> LRESULT {
    let mut aad: *mut AcmG711Data = (*adsi).dwDriver as *mut AcmG711Data;
    let mut nsrc: DWORD = (*adsh).cbSrcLength;
    let mut ndst: DWORD = (*adsh).cbDstLength;
    if (*adsh).fdwConvert
        & !((ACM_STREAMCONVERTF_BLOCKALIGN | ACM_STREAMCONVERTF_END | ACM_STREAMCONVERTF_START) as DWORD)
        != 0
    {
        WINE_FIXME!("Unsupported fdwConvert (%08lx), ignoring it\n", (*adsh).fdwConvert);
    }
    if (*adsh).fdwConvert & (ACM_STREAMCONVERTF_START as DWORD) != 0 {
        G711_Reset(adsi, aad);
    }

    (*aad).convert.unwrap_unchecked()(
        adsi,
        (*adsh).pbSrc as *const ::core::ffi::c_uchar,
        core::ptr::addr_of_mut!(nsrc),
        (*adsh).pbDst as *mut ::core::ffi::c_uchar,
        core::ptr::addr_of_mut!(ndst),
    );
    (*adsh).cbSrcLengthUsed = nsrc;
    (*adsh).cbDstLengthUsed = ndst;

    return MMSYSERR_NOERROR as LRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn G711_DriverProc(
    dwDevID: DWORD_PTR,
    hDriv: HDRVR,
    wMsg: UINT,
    dwParam1: LPARAM,
    dwParam2: LPARAM,
) -> LRESULT {
    WINE_TRACE!("(%08Ix %p %04x %08Ix %08Ix);\n", dwDevID, hDriv, wMsg, dwParam1, dwParam2);
    match wMsg {
        DRV_LOAD => return 1,
        DRV_FREE => return 1,
        DRV_OPEN => return G711_drvOpen(dwParam1 as LPSTR as LPCSTR),
        DRV_CLOSE => return G711_drvClose(dwDevID),
        DRV_ENABLE => return 1,
        DRV_DISABLE => return 1,
        DRV_QUERYCONFIGURE => return 1,
        DRV_CONFIGURE => {
            MessageBoxA(
                core::ptr::null_mut(),
                b"MS G711 (a-Law & mu-Law) filter !\0" as *const u8 as LPCSTR,
                b"Wine Driver\0" as *const u8 as LPCSTR,
                MB_OK as UINT,
            );
            return 1;
        }
        DRV_INSTALL => return DRVCNF_RESTART as LRESULT,
        DRV_REMOVE => return DRVCNF_RESTART as LRESULT,
        ACMDM_DRIVER_NOTIFY => {
            /* no caching from other ACM drivers is done so far */
            return MMSYSERR_NOERROR as LRESULT;
        }
        ACMDM_DRIVER_DETAILS => {
            return G711_DriverDetails(dwParam1 as PACMDRIVERDETAILSW);
        }
        ACMDM_FORMATTAG_DETAILS => {
            return G711_FormatTagDetails(dwParam1 as PACMFORMATTAGDETAILSW, dwParam2 as DWORD);
        }
        ACMDM_FORMAT_DETAILS => {
            return G711_FormatDetails(dwParam1 as PACMFORMATDETAILSW, dwParam2 as DWORD);
        }
        ACMDM_FORMAT_SUGGEST => {
            return G711_FormatSuggest(dwParam1 as PACMDRVFORMATSUGGEST);
        }
        ACMDM_STREAM_OPEN => {
            return G711_StreamOpen(dwParam1 as PACMDRVSTREAMINSTANCE);
        }
        ACMDM_STREAM_CLOSE => {
            return G711_StreamClose(dwParam1 as PACMDRVSTREAMINSTANCE);
        }
        ACMDM_STREAM_SIZE => {
            return G711_StreamSize(
                dwParam1 as PACMDRVSTREAMINSTANCE as *const ACMDRVSTREAMINSTANCE,
                dwParam2 as PACMDRVSTREAMSIZE,
            );
        }
        ACMDM_STREAM_CONVERT => {
            return G711_StreamConvert(
                dwParam1 as PACMDRVSTREAMINSTANCE,
                dwParam2 as PACMDRVSTREAMHEADER,
            );
        }
        ACMDM_HARDWARE_WAVE_CAPS_INPUT | ACMDM_HARDWARE_WAVE_CAPS_OUTPUT => {
            /* this converter is not a hardware driver */
            return MMSYSERR_NOTSUPPORTED as LRESULT;
        }
        ACMDM_FILTERTAG_DETAILS | ACMDM_FILTER_DETAILS => {
            /* this converter is not a filter */
            return MMSYSERR_NOTSUPPORTED as LRESULT;
        }
        ACMDM_STREAM_RESET => {
            /* only needed for asynchronous driver... we aren't, so just say it */
            return MMSYSERR_NOTSUPPORTED as LRESULT;
        }
        ACMDM_STREAM_PREPARE | ACMDM_STREAM_UNPREPARE => {
            /* nothing special to do here... so don't do anything */
            return MMSYSERR_NOERROR as LRESULT;
        }
        _ => return DefDriverProc(dwDevID, hDriv, wMsg, dwParam1, dwParam2),
    }
}
