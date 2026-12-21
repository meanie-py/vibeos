# Strings only: the time zone names the MUI_* values of hivetz.inf point at.
# tzres.rc is written by `tools/codegen timezones`; sdk/lib/rust/tzres-cargo links it.
add_cargo_module(tzres tzres-cargo tzres.dll
    KIND win32dll
    DESTINATION reactos/system32
    EXTRA_DEPENDS psdk)
