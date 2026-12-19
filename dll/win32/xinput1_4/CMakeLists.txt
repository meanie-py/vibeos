remove_definitions(-D_WIN32_WINNT=0x502)
add_definitions(-D_WIN32_WINNT=0x600 -D__WINESRC__)

spec2def(xinput1_4.dll xinput1_4.spec)

# xinput1_4.dll is all Rust: xinput1_3-rust built with its `xinput1_4` feature, linked by
# sdk/lib/rust/xinput1_4-cargo. It is the same source as xinput1_3 (Wine's PARENTSRC), with
# xinput1_4's ordinal exports: XInputGetCapabilitiesEx (#108) and XInputGetAudioDeviceIds
# (#10, audio.c) are 1_4 only.
# The translated C, kept on disk:
# ${REACTOS_SOURCE_DIR}/dll/win32/xinput1_3/main.c  # replaced by Rust (sdk/lib/rust/xinput1_3-rust/src/xinput1_3/main.rs)
# audio.c  # replaced by Rust (sdk/lib/rust/xinput1_3-rust/src/xinput1_4/audio.rs)
add_library(xinput1_4_shims OBJECT rust_cohab_stub.c)
target_link_libraries(xinput1_4_shims PRIVATE wine libhid libsetupapi libadvapi32 libuser32 libmsvcrt libkernel32 libkernel32_vista libntdll)
set_wine_module(xinput1_4_shims)
add_cargo_module(xinput1_4 xinput1_4-cargo xinput1_4.dll
    KIND win32dll
    BODY_CRATE xinput1_3-rust
    DESTINATION reactos/system32
    EXTRA_DEPENDS xinput1_4_shims psdk)
