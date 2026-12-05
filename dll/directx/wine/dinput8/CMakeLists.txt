add_definitions(-DDIRECTINPUT_VERSION=0x0800)
spec2def(dinput8.dll dinput8.spec ADD_IMPORTLIB)
set(DINPUT_SOURCE_FOLDER ../dinput)

# dinput8.dll is all Rust: dinput-rust built with its `dinput8` feature (the C compiled these
# same sources with DIRECTINPUT_VERSION=0x0800), linked by sdk/lib/rust/dinput8-cargo.
# The translated C, kept on disk (it is dinput's):
# ${DINPUT_SOURCE_FOLDER}/config.c  # replaced by Rust (sdk/lib/rust/dinput-rust/src/dinput/config.rs)
# ${DINPUT_SOURCE_FOLDER}/data_formats.c  # replaced by Rust (sdk/lib/rust/dinput-rust/src/dinput/data_formats/mod.rs, generated: port data)
# ${DINPUT_SOURCE_FOLDER}/device.c  # replaced by Rust (sdk/lib/rust/dinput-rust/src/dinput/device.rs)
# ${DINPUT_SOURCE_FOLDER}/dinput_main.c  # replaced by Rust (sdk/lib/rust/dinput-rust/src/dinput/dinput_main.rs)
# ${DINPUT_SOURCE_FOLDER}/effect_linuxinput.c  # replaced by Rust (sdk/lib/rust/dinput-rust/src/dinput/effect_linuxinput/mod.rs, generated: port data)
# ${DINPUT_SOURCE_FOLDER}/joystick.c  # replaced by Rust (sdk/lib/rust/dinput-rust/src/dinput/joystick.rs)
# ${DINPUT_SOURCE_FOLDER}/joystick_linux.c  # replaced by Rust (sdk/lib/rust/dinput-rust/src/dinput/joystick_linux/mod.rs, generated: port data)
# ${DINPUT_SOURCE_FOLDER}/joystick_linuxinput.c  # replaced by Rust (sdk/lib/rust/dinput-rust/src/dinput/joystick_linuxinput/mod.rs, generated: port data)
# ${DINPUT_SOURCE_FOLDER}/joystick_osx.c  # replaced by Rust (sdk/lib/rust/dinput-rust/src/dinput/joystick_osx/mod.rs, generated: port data)
# ${DINPUT_SOURCE_FOLDER}/keyboard.c  # replaced by Rust (sdk/lib/rust/dinput-rust/src/dinput/keyboard.rs)
# ${DINPUT_SOURCE_FOLDER}/mouse.c  # replaced by Rust (sdk/lib/rust/dinput-rust/src/dinput/mouse.rs)
add_library(dinput8_shims OBJECT rust_cohab_stub.c)
target_link_libraries(dinput8_shims PRIVATE dxguid uuid wine libcomctl32 libole32 libuser32 libadvapi32 libmsvcrt libkernel32 libntdll)
set_wine_module_fixme(dinput8_shims)
add_cargo_module(dinput8 dinput8-cargo dinput8.dll
    KIND win32dll
    BODY_CRATE dinput-rust
    DESTINATION reactos/system32
    EXTRA_DEPENDS dinput8_shims psdk uuid_sources)

include(c_oracle.cmake)  # the pre-flip C as <target>_c: python -m rustconv.c_oracle
