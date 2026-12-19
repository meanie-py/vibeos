use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut aKeywordTable: [keyword; 37] = [
        keyword {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_ushort; 4]>(
                *b"A\0D\0D\0\0\0",
            ) } } as *const WCHAR,
            len: (::core::mem::size_of::<[::core::ffi::c_ushort; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            tokenType: TK_ADD as ::core::ffi::c_int,
        },
        keyword {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_ushort; 6]>(
                *b"A\0L\0T\0E\0R\0\0\0",
            ) } } as *const WCHAR,
            len: (::core::mem::size_of::<[::core::ffi::c_ushort; 6]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            tokenType: TK_ALTER as ::core::ffi::c_int,
        },
        keyword {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_ushort; 4]>(
                *b"A\0N\0D\0\0\0",
            ) } } as *const WCHAR,
            len: (::core::mem::size_of::<[::core::ffi::c_ushort; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            tokenType: TK_AND as ::core::ffi::c_int,
        },
        keyword {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 6], [::core::ffi::c_ushort; 3]>(
                *b"B\0Y\0\0\0",
            ) } } as *const WCHAR,
            len: (::core::mem::size_of::<[::core::ffi::c_ushort; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            tokenType: TK_BY as ::core::ffi::c_int,
        },
        keyword {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_ushort; 5]>(
                *b"C\0H\0A\0R\0\0\0",
            ) } } as *const WCHAR,
            len: (::core::mem::size_of::<[::core::ffi::c_ushort; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            tokenType: TK_CHAR as ::core::ffi::c_int,
        },
        keyword {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 20], [::core::ffi::c_ushort; 10]>(
                *b"C\0H\0A\0R\0A\0C\0T\0E\0R\0\0\0",
            ) } } as *const WCHAR,
            len: (::core::mem::size_of::<[::core::ffi::c_ushort; 10]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            tokenType: TK_CHAR as ::core::ffi::c_int,
        },
        keyword {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 14], [::core::ffi::c_ushort; 7]>(
                *b"C\0R\0E\0A\0T\0E\0\0\0",
            ) } } as *const WCHAR,
            len: (::core::mem::size_of::<[::core::ffi::c_ushort; 7]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            tokenType: TK_CREATE as ::core::ffi::c_int,
        },
        keyword {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 14], [::core::ffi::c_ushort; 7]>(
                *b"D\0E\0L\0E\0T\0E\0\0\0",
            ) } } as *const WCHAR,
            len: (::core::mem::size_of::<[::core::ffi::c_ushort; 7]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            tokenType: TK_DELETE as ::core::ffi::c_int,
        },
        keyword {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 18], [::core::ffi::c_ushort; 9]>(
                *b"D\0I\0S\0T\0I\0N\0C\0T\0\0\0",
            ) } } as *const WCHAR,
            len: (::core::mem::size_of::<[::core::ffi::c_ushort; 9]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            tokenType: TK_DISTINCT as ::core::ffi::c_int,
        },
        keyword {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_ushort; 5]>(
                *b"D\0R\0O\0P\0\0\0",
            ) } } as *const WCHAR,
            len: (::core::mem::size_of::<[::core::ffi::c_ushort; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            tokenType: TK_DROP as ::core::ffi::c_int,
        },
        keyword {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_ushort; 5]>(
                *b"F\0R\0E\0E\0\0\0",
            ) } } as *const WCHAR,
            len: (::core::mem::size_of::<[::core::ffi::c_ushort; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            tokenType: TK_FREE as ::core::ffi::c_int,
        },
        keyword {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_ushort; 5]>(
                *b"F\0R\0O\0M\0\0\0",
            ) } } as *const WCHAR,
            len: (::core::mem::size_of::<[::core::ffi::c_ushort; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            tokenType: TK_FROM as ::core::ffi::c_int,
        },
        keyword {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_ushort; 5]>(
                *b"H\0O\0L\0D\0\0\0",
            ) } } as *const WCHAR,
            len: (::core::mem::size_of::<[::core::ffi::c_ushort; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            tokenType: TK_HOLD as ::core::ffi::c_int,
        },
        keyword {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 14], [::core::ffi::c_ushort; 7]>(
                *b"I\0N\0S\0E\0R\0T\0\0\0",
            ) } } as *const WCHAR,
            len: (::core::mem::size_of::<[::core::ffi::c_ushort; 7]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            tokenType: TK_INSERT as ::core::ffi::c_int,
        },
        keyword {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_ushort; 4]>(
                *b"I\0N\0T\0\0\0",
            ) } } as *const WCHAR,
            len: (::core::mem::size_of::<[::core::ffi::c_ushort; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            tokenType: TK_INT as ::core::ffi::c_int,
        },
        keyword {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 16], [::core::ffi::c_ushort; 8]>(
                *b"I\0N\0T\0E\0G\0E\0R\0\0\0",
            ) } } as *const WCHAR,
            len: (::core::mem::size_of::<[::core::ffi::c_ushort; 8]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            tokenType: TK_INT as ::core::ffi::c_int,
        },
        keyword {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_ushort; 5]>(
                *b"I\0N\0T\0O\0\0\0",
            ) } } as *const WCHAR,
            len: (::core::mem::size_of::<[::core::ffi::c_ushort; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            tokenType: TK_INTO as ::core::ffi::c_int,
        },
        keyword {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 6], [::core::ffi::c_ushort; 3]>(
                *b"I\0S\0\0\0",
            ) } } as *const WCHAR,
            len: (::core::mem::size_of::<[::core::ffi::c_ushort; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            tokenType: TK_IS as ::core::ffi::c_int,
        },
        keyword {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_ushort; 4]>(
                *b"K\0E\0Y\0\0\0",
            ) } } as *const WCHAR,
            len: (::core::mem::size_of::<[::core::ffi::c_ushort; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            tokenType: TK_KEY as ::core::ffi::c_int,
        },
        keyword {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_ushort; 5]>(
                *b"L\0I\0K\0E\0\0\0",
            ) } } as *const WCHAR,
            len: (::core::mem::size_of::<[::core::ffi::c_ushort; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            tokenType: TK_LIKE as ::core::ffi::c_int,
        },
        keyword {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 24], [::core::ffi::c_ushort; 12]>(
                *b"L\0O\0C\0A\0L\0I\0Z\0A\0B\0L\0E\0\0\0",
            ) } } as *const WCHAR,
            len: (::core::mem::size_of::<[::core::ffi::c_ushort; 12]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            tokenType: TK_LOCALIZABLE as ::core::ffi::c_int,
        },
        keyword {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_ushort; 5]>(
                *b"L\0O\0N\0G\0\0\0",
            ) } } as *const WCHAR,
            len: (::core::mem::size_of::<[::core::ffi::c_ushort; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            tokenType: TK_LONG as ::core::ffi::c_int,
        },
        keyword {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 18], [::core::ffi::c_ushort; 9]>(
                *b"L\0O\0N\0G\0C\0H\0A\0R\0\0\0",
            ) } } as *const WCHAR,
            len: (::core::mem::size_of::<[::core::ffi::c_ushort; 9]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            tokenType: TK_LONGCHAR as ::core::ffi::c_int,
        },
        keyword {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_ushort; 4]>(
                *b"N\0O\0T\0\0\0",
            ) } } as *const WCHAR,
            len: (::core::mem::size_of::<[::core::ffi::c_ushort; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            tokenType: TK_NOT as ::core::ffi::c_int,
        },
        keyword {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_ushort; 5]>(
                *b"N\0U\0L\0L\0\0\0",
            ) } } as *const WCHAR,
            len: (::core::mem::size_of::<[::core::ffi::c_ushort; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            tokenType: TK_NULL as ::core::ffi::c_int,
        },
        keyword {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 14], [::core::ffi::c_ushort; 7]>(
                *b"O\0B\0J\0E\0C\0T\0\0\0",
            ) } } as *const WCHAR,
            len: (::core::mem::size_of::<[::core::ffi::c_ushort; 7]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            tokenType: TK_OBJECT as ::core::ffi::c_int,
        },
        keyword {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 6], [::core::ffi::c_ushort; 3]>(
                *b"O\0R\0\0\0",
            ) } } as *const WCHAR,
            len: (::core::mem::size_of::<[::core::ffi::c_ushort; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            tokenType: TK_OR as ::core::ffi::c_int,
        },
        keyword {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_ushort; 6]>(
                *b"O\0R\0D\0E\0R\0\0\0",
            ) } } as *const WCHAR,
            len: (::core::mem::size_of::<[::core::ffi::c_ushort; 6]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            tokenType: TK_ORDER as ::core::ffi::c_int,
        },
        keyword {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 16], [::core::ffi::c_ushort; 8]>(
                *b"P\0R\0I\0M\0A\0R\0Y\0\0\0",
            ) } } as *const WCHAR,
            len: (::core::mem::size_of::<[::core::ffi::c_ushort; 8]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            tokenType: TK_PRIMARY as ::core::ffi::c_int,
        },
        keyword {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 14], [::core::ffi::c_ushort; 7]>(
                *b"S\0E\0L\0E\0C\0T\0\0\0",
            ) } } as *const WCHAR,
            len: (::core::mem::size_of::<[::core::ffi::c_ushort; 7]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            tokenType: TK_SELECT as ::core::ffi::c_int,
        },
        keyword {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_ushort; 4]>(
                *b"S\0E\0T\0\0\0",
            ) } } as *const WCHAR,
            len: (::core::mem::size_of::<[::core::ffi::c_ushort; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            tokenType: TK_SET as ::core::ffi::c_int,
        },
        keyword {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_ushort; 6]>(
                *b"S\0H\0O\0R\0T\0\0\0",
            ) } } as *const WCHAR,
            len: (::core::mem::size_of::<[::core::ffi::c_ushort; 6]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            tokenType: TK_SHORT as ::core::ffi::c_int,
        },
        keyword {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_ushort; 6]>(
                *b"T\0A\0B\0L\0E\0\0\0",
            ) } } as *const WCHAR,
            len: (::core::mem::size_of::<[::core::ffi::c_ushort; 6]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            tokenType: TK_TABLE as ::core::ffi::c_int,
        },
        keyword {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 20], [::core::ffi::c_ushort; 10]>(
                *b"T\0E\0M\0P\0O\0R\0A\0R\0Y\0\0\0",
            ) } } as *const WCHAR,
            len: (::core::mem::size_of::<[::core::ffi::c_ushort; 10]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            tokenType: TK_TEMPORARY as ::core::ffi::c_int,
        },
        keyword {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 14], [::core::ffi::c_ushort; 7]>(
                *b"U\0P\0D\0A\0T\0E\0\0\0",
            ) } } as *const WCHAR,
            len: (::core::mem::size_of::<[::core::ffi::c_ushort; 7]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            tokenType: TK_UPDATE as ::core::ffi::c_int,
        },
        keyword {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 14], [::core::ffi::c_ushort; 7]>(
                *b"V\0A\0L\0U\0E\0S\0\0\0",
            ) } } as *const WCHAR,
            len: (::core::mem::size_of::<[::core::ffi::c_ushort; 7]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            tokenType: TK_VALUES as ::core::ffi::c_int,
        },
        keyword {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_ushort; 6]>(
                *b"W\0H\0E\0R\0E\0\0\0",
            ) } } as *const WCHAR,
            len: (::core::mem::size_of::<[::core::ffi::c_ushort; 6]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            tokenType: TK_WHERE as ::core::ffi::c_int,
        },
    ];

static mut isIdChar: [::core::ffi::c_char; 256] = [
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
];

#[repr(C)]
pub struct keyword {
    pub name: *const WCHAR,
    pub len: u32,
    pub tokenType: i32,
}

pub const MAX_TOKEN_LEN: u32 = 11;

unsafe extern "C" fn compKeyword(m1: *const ::core::ffi::c_void, m2: *const ::core::ffi::c_void) -> ::core::ffi::c_int {
    let k1: *const keyword = m1 as *const keyword;
    let k2: *const keyword = m2 as *const keyword;
    let mut ret: ::core::ffi::c_int = 0;
    let len: ::core::ffi::c_int = min!((*k1).len, (*k2).len) as ::core::ffi::c_int;

    ret = wcsnicmp((*k1).name as *const wchar_t, (*k2).name as *const wchar_t, len as size_t);
    if ret != 0 {
        return ret;
    }
    if (*k1).len < (*k2).len {
        return -1;
    } else if (*k1).len > (*k2).len {
        return 1;
    }
    return 0;
}

unsafe extern "C" fn sqliteKeywordCode(mut z: *const WCHAR, mut n: ::core::ffi::c_int) -> ::core::ffi::c_int {
    let mut key: keyword = keyword {
        name: core::ptr::null::<WCHAR>(),
        len: 0,
        tokenType: 0,
    };
    let mut r: *mut keyword = core::ptr::null_mut::<keyword>();
    if n > (MAX_TOKEN_LEN as i32) {
        return TK_ID;
    }
    key.tokenType = 0;
    key.name = z;
    key.len = n as ::core::ffi::c_uint;
    r = bsearch(
        core::ptr::addr_of_mut!(key) as *const ::core::ffi::c_void,
        core::ptr::addr_of!(aKeywordTable) as *const keyword as *const ::core::ffi::c_void,
        (ARRAY_SIZE!(aKeywordTable)) as _,
        core::mem::size_of::<keyword>() as usize,
        Some(
            compKeyword
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    ) as *mut keyword;
    if !r.is_null() {
        return (*r).tokenType;
    }
    return TK_ID;
}

unsafe extern "C" fn isDigit(c: WCHAR) -> i32 {
    return (c as i32 >= '0' as i32 && c as i32 <= '9' as i32) as i32;
}

unsafe extern "C" fn isSpace(c: WCHAR) -> i32 {
    return (c == ' ' as WCHAR || c == '\t' as WCHAR || c == '\n' as WCHAR || c == '\u{c}' as WCHAR) as i32;
}
#[no_mangle]
pub unsafe extern "C" fn sqliteGetToken(
    mut z: *const WCHAR,
    mut tokenType: *mut ::core::ffi::c_int,
    mut skip: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    *skip = 0;
    's_350: {
        match *z as ::core::ffi::c_int {
            32 | 9 | 10 | 12 => {
                i = 1;
                while isSpace(*z.offset(i as isize)) != 0 {
                    i += 1;
                }
                *tokenType = TK_SPACE;
                return i;
            }
            45 => {
                if *z.offset(1 as isize) as ::core::ffi::c_int
                    == 0
                {
                    return -1;
                }
                *tokenType = TK_MINUS;
                return 1;
            }
            40 => {
                *tokenType = TK_LP;
                return 1;
            }
            41 => {
                *tokenType = TK_RP;
                return 1;
            }
            42 => {
                *tokenType = TK_STAR;
                return 1;
            }
            61 => {
                *tokenType = TK_EQ;
                return 1;
            }
            60 => {
                if *z.offset(1 as isize) as ::core::ffi::c_int == '=' as ::core::ffi::c_int {
                    *tokenType = TK_LE;
                    return 2;
                } else if *z.offset(1 as isize) as ::core::ffi::c_int
                    == '>' as ::core::ffi::c_int
                {
                    *tokenType = TK_NE;
                    return 2;
                } else {
                    *tokenType = TK_LT;
                    return 1;
                }
            }
            62 => {
                if *z.offset(1 as isize) as ::core::ffi::c_int == '=' as ::core::ffi::c_int {
                    *tokenType = TK_GE;
                    return 2;
                } else {
                    *tokenType = TK_GT;
                    return 1;
                }
            }
            33 => {
                if *z.offset(1 as isize) as ::core::ffi::c_int != '=' as ::core::ffi::c_int {
                    *tokenType = TK_ILLEGAL;
                    return 2;
                } else {
                    *tokenType = TK_NE;
                    return 2;
                }
            }
            63 => {
                *tokenType = TK_WILDCARD;
                return 1;
            }
            44 => {
                *tokenType = TK_COMMA;
                return 1;
            }
            96 | 39 => {
                let mut delim: ::core::ffi::c_int =
                    *z.offset(0 as isize) as ::core::ffi::c_int;
                i = 1;
                while *z.offset(i as isize) != 0 {
                    if *z.offset(i as isize) as ::core::ffi::c_int == delim {
                        break;
                    }
                    i += 1;
                }
                if *z.offset(i as isize) != 0 {
                    i += 1;
                }
                if delim == '`' as ::core::ffi::c_int {
                    *tokenType = TK_ID;
                } else {
                    *tokenType = TK_STRING;
                }
                return i;
            }
            46 => {
                if isDigit(*z.offset(1 as isize)) == 0 {
                    *tokenType = TK_DOT;
                    return 1;
                }
            }
            48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 => {}
            91 => {
                i = 1;
                while *z.offset(i as isize) as ::core::ffi::c_int != 0
                    && *z.offset((i - 1) as isize) as ::core::ffi::c_int
                        != ']' as ::core::ffi::c_int
                {
                    i += 1;
                }
                *tokenType = TK_ID;
                return i;
            }
            _ => {
                // A WCHAR past the 256-entry table is not an id char: the C read out of bounds,
                // the Rust indexing panicked (Wine 947af4db).
                if (*z as usize) < isIdChar.len() && isIdChar[*z as usize] == 0 {
                    break 's_350;
                } else {
                    i = 1;
                    while (*z.offset(i as isize) as usize) < isIdChar.len()
                        && isIdChar[*z.offset(i as isize) as usize] != 0
                    {
                        i += 1;
                    }
                    *tokenType = sqliteKeywordCode(z, i);
                    if *tokenType == TK_ID
                        && *z.offset(i as isize) as ::core::ffi::c_int == '`' as ::core::ffi::c_int
                    {
                        *skip = 1;
                    }
                    return i;
                }
            }
        }
        *tokenType = TK_INTEGER;
        i = 1;
        while isDigit(*z.offset(i as isize)) != 0 {
            i += 1;
        }
        return i;
    }
    *tokenType = TK_ILLEGAL;
    return 1;
}
