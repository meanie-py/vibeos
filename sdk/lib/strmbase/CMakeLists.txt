# Source list mirrors libs/strmbase/Makefile.in upstream; keep them in sync on
# resync.
#
# Resynced to wine-10.1-dev (b00c7619f1b) together with <wine/strmbase.h> and
# the DirectShow DLLs that consume it. What used to be here was a much older
# fork with eight extra files -- audio.c, dllfunc.c, enumpins.c, outputqueue.c,
# qualitycontrol.c, transform.c, video.c, window.c -- whose contents upstream
# has since folded into quartz itself (quartz has its own window.c now). Those
# files are dead and should be deleted from the tree; they are left on disk for
# the moment but are deliberately not built, and they will not compile against
# the new header.

remove_definitions(-D_WIN32_WINNT=0x502 -DWINVER=0x502)
add_definitions(-D_WIN32_WINNT=0x600 -DWINVER=0x600 -D__WINESRC__)

list(APPEND SOURCE
    # dispatch.c  # replaced by Rust (sdk/lib/rust/strmbase-rust/src/strmbase/dispatch.rs)
    # filter.c  # replaced by Rust (sdk/lib/rust/strmbase-rust/src/strmbase/filter.rs)
    # mediatype.c  # replaced by Rust (sdk/lib/rust/strmbase-rust/src/strmbase/mediatype.rs)
    # pin.c  # replaced by Rust (sdk/lib/rust/strmbase-rust/src/strmbase/pin.rs)
    # pospass.c  # replaced by Rust (sdk/lib/rust/strmbase-rust/src/strmbase/pospass.rs)
    # renderer.c  # replaced by Rust (sdk/lib/rust/strmbase-rust/src/strmbase/renderer.rs)
    # seeking.c  # replaced by Rust (sdk/lib/rust/strmbase-rust/src/strmbase/seeking.rs)
    rust_cohab_stub.c
    )

# strmbase-rust passes floats by value: i386 user code needs SSE (see oleaut32).
set(STRMBASE_RUST_ENV)
if(ARCH STREQUAL "i386")
    set(STRMBASE_RUST_ENV ENV "RUSTFLAGS=-C target-feature=+sse,+sse2")
endif()
# Every translation unit is Rust now (strmbase-rust, `rustconv port`); the C stays on
# disk. The target keeps a stub TU and links the Rust archive.
rust_staticlib_variant(strmbase_rust strmbase-rust "" TRUE ${STRMBASE_RUST_ENV})
add_library(strmbase ${SOURCE})
add_dependencies(strmbase rust_strmbase_rust)
target_link_libraries(strmbase ${strmbase_rust_LIB})
add_dependencies(strmbase psdk dxsdk)
