# Strings only: the time zone names the MUI_* values of hivetz.inf point at.
# tzres.rc is written by `tools/codegen timezones`.
add_library(tzres MODULE tzres.rc)
set_module_type(tzres win32dll ENTRYPOINT 0)
add_cd_file(TARGET tzres DESTINATION reactos/system32 FOR all)
