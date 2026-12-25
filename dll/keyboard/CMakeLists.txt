list(APPEND _keyboard_layouts
    kbd101
    kbd101a
    kbd101b
    kbd101c
    kbd103
    kbd106
    kbd106n
    kbda1
    kbda2
    kbda3
    kbdal
    kbdarme
    kbdarmw
    kbdax2
    kbdaze
    kbdazel
    kbdbe
    kbdbene
    kbdbga
    kbdbgt
    kbdbhc
    kbdblr
    kbdbr
    kbdbu
    kbdbur
    kbdca
    kbdcan
    kbdcmk
    kbdcr
    kbdcz
    kbdcz1
    kbdcz2
    kbdda
    kbddv
    kbdeo
    kbdes
    kbdest
    kbdfa
    kbdfar
    kbdfc
    kbdfi
    kbdfi1
    kbdfo
    kbdfr
    kbdgae
    kbdgeo
    kbdgerg
    kbdgkl
    kbdgneo
    kbdgr
    kbdgr1
    kbdgre1
    kbdgrist
    kbdhe
    kbdhe220
    kbdhe319
    kbdheb
    kbdhela2
    kbdhela3
    kbdhept
    kbdhu
    kbdhu1
    kbdibm02
    kbdic
    kbdinasa
    kbdinbe2
    kbdinben
    kbdindev
    kbdinguj
    kbdinmal
    kbdir
    kbdit
    kbdit142
    kbdiulat
    kbdjpn
    kbdkaz
    kbdkor
    kbdkyr
    kbdla
    kbdlk41a
    kbdlk41j
    kbdlt
    kbdlt1
    kbdlv
    kbdlv1
    kbdmac
    kbdmaori
    kbdmlt47
    kbdmlt48
    kbdmon
    kbdne
    kbdnec
    kbdnec95
    kbdnecat
    kbdnecnt
    kbdnepr
    kbdno
    kbdno1
    kbdpash
    kbdpl
    kbdpl1
    kbdpo
    kbdro
    kbdrost
    kbdru
    kbdru1
    kbdsf
    kbdsg
    kbdsl
    kbdsl1
    kbdsmsfi
    kbdsmsno
    kbdsp
    kbdsw
    kbdtat
    kbdth0
    kbdth1
    kbdth2
    kbdth3
    kbdtuf
    kbdtuq
    kbduk
    kbdukx
    kbdur
    kbdurs
    kbdus
    kbdusa
    kbdusl
    kbdusr
    kbdusx
    kbduzb
    kbdvntc
    kbdycc
    kbdycl)

# Every layout's tables are Rust (sdk/lib/rust/kbdlayouts-rust, generated for $0 by
# `python -m rustconv.kbd_layouts` from the C, which stays on disk, uncompiled), and
# cargo links all the DLLs from one FAMILY cell: sdk/lib/rust/kbdlayouts-cargo, one bin
# per layout. Each layout's .spec exports `<layout>_KbdLayerDescriptor` from the shared
# body under the real name, and the linker takes only that layout's objects from it.
# Each layout's .rc is compiled by the engine with cmake's windres rule (Linker::rc).

# The layouts' C compile environment, kept for `python -m rustconv.kbd_layouts`: it ports a
# layout from clang's AST of its .c, which no target compiles any more, so it borrows this
# TU's command (the directory's flags, as the old per-layout targets had). Never linked.
add_library(kbdlayouts_flags OBJECT EXCLUDE_FROM_ALL rust_cohab_stub.c)
add_dependencies(kbdlayouts_flags xdk)

add_cargo_module(kbdlayouts kbdlayouts-cargo .dll
    KIND win32dll
    BINS ${_keyboard_layouts}
    BODY_CRATE kbdlayouts-rust
    DESTINATION reactos/system32
    EXTRA_DEPENDS xdk psdk)
