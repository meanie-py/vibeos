# vibeos wow64cpu.dll — native amd64 WOW64 CPU layer (Phase E). The heaven's-
# gate mode switch is x86-64-specific, so this module only exists on amd64.
if(ARCH STREQUAL "amd64")

spec2def(wow64cpu.dll wow64cpu.spec ADD_IMPORTLIB)

list(APPEND ASM_SOURCE wow64cpu.S)
add_asm_files(wow64cpu_asm ${ASM_SOURCE})

# E3/E4: stage the i386 SysWOW64 set onto the amd64 livecd — the amd64 mirror
# of qemu/mkramdisk.sh's VIBEOS_FEX staging on arm64. Files come from SIBLING
# build trees (build-i386 / build-fex-hello / tools/doom) via the canonical
# path, so this is inherently cross-build: an amd64 configure only stages when
# the i386 artifacts already exist (build i386 + build-hello-compute.sh +
# doom/build.sh i386 first; re-run the amd64 configure after an i386 rebuild
# to re-snapshot). Opportunistic like the arm64 probes — the winlogon hooks
# are silent no-ops when a guest is absent — but the skip itself is loud.
#
# The DLL set is the FULL transitive import closure of the stock guests (roots:
# testgui/doom/gui32), computed by wow64-closure.py exactly as mkramdisk does it
# (all-or-nothing: a partial set half-binds a module and crashes at first call,
# far from the missing DLL — the tool hard-fails instead). --no-strip: the amd64
# livecd flow has its own strip step, and the hashed boot/stripped names would go
# stale. The full closure is staged so E4b (testgui/doom) needs no re-staging.
#
# GUEST EXES: all four rungs — hello32 (0x600D), gui32 (win32k GDI, 0x600e),
# testgui + doom (E4b: window creation + kernel->user callbacks).
# The NINE machine-verdicted ladder guests. Their staging must not depend on
# anything else: every entry below reports a real exit code (0x600D, gui32
# 0x600E), `smoke --ladder` grades them, and the gate now opts in on their
# presence (tests/qemu/cli/ladder.py).
set(_wow64_ladder
    ${REACTOS_SOURCE_DIR}/build-fex-hello/hello32.exe
    ${REACTOS_SOURCE_DIR}/build-fex-hello/gui32.exe
    ${REACTOS_SOURCE_DIR}/build-fex-hello/win32.exe
    ${REACTOS_SOURCE_DIR}/build-fex-hello/file32.exe
    ${REACTOS_SOURCE_DIR}/build-fex-hello/async32.exe
    ${REACTOS_SOURCE_DIR}/build-fex-hello/marshal32.exe
    ${REACTOS_SOURCE_DIR}/build-fex-hello/fault32.exe
    ${REACTOS_SOURCE_DIR}/build-fex-hello/thread32.exe
    ${REACTOS_SOURCE_DIR}/build-fex-hello/selfmod32.exe
    ${REACTOS_SOURCE_DIR}/build-fex-hello/reg32.exe
    # spawn32: PROMOTED out of the diagnostic extras 2026-09-19, the day it
    # first reported 0x600D. It measured guest CreateProcess while that gap was
    # open; now that the gap is closed it is a parity guest like the rest, and
    # belongs in the unconditional set so a REGRESSION can red it. Its old
    # reason for being opt-in -- it could BUGCHECK the machine -- died with the
    # dropped _SEH2_EXCEPT that caused it.
    ${REACTOS_SOURCE_DIR}/build-fex-hello/spawn32.exe
    # apc32: user APCs into 32-bit code, and per-thread cleanup.
    ${REACTOS_SOURCE_DIR}/build-fex-hello/apc32.exe)

# Best-effort robustness extras. Their pass criterion is "still running after
# 8-10s", which ladder.py explicitly does NOT check, so a missing one must not
# cost the nine guests their staging -- it did: ONE absent doom-i386.exe kept all
# nine off the livecd, and doom cannot even be built here (its shareware WAD URL
# 404s), so the ladder was unreachable rather than merely unstaged.
set(_wow64_extras
    ${REACTOS_SOURCE_DIR}/build-i386/base/applications/testgui/testgui.exe
    ${REACTOS_SOURCE_DIR}/build-i386/base/applications/games/winmine/winmine.exe
    ${REACTOS_SOURCE_DIR}/build-i386/base/applications/calc/calc.exe
    ${REACTOS_SOURCE_DIR}/build-i386/base/applications/notepad/notepad.exe
    ${REACTOS_SOURCE_DIR}/build-i386/base/applications/games/solitaire/sol.exe
    ${REACTOS_SOURCE_DIR}/build-i386/base/applications/charmap/charmap.exe
    ${REACTOS_SOURCE_DIR}/build-i386/base/applications/mspaint/mspaint.exe
    ${REACTOS_SOURCE_DIR}/build-i386/base/applications/regedit/regedit.exe
    ${REACTOS_SOURCE_DIR}/build-i386/base/applications/winver/winver.exe
    ${REACTOS_SOURCE_DIR}/build-i386/base/applications/taskmgr/taskmgr.exe
    ${REACTOS_SOURCE_DIR}/build-i386/base/applications/wordpad/wordpad.exe
    ${REACTOS_SOURCE_DIR}/build-i386/base/applications/clipbrd/clipbrd.exe
    ${REACTOS_SOURCE_DIR}/build-i386/base/applications/osk/osk.exe
    ${REACTOS_SOURCE_DIR}/build-i386/base/applications/magnify/magnify.exe
    ${REACTOS_SOURCE_DIR}/build-i386/base/applications/games/spider/spider.exe
    ${REACTOS_SOURCE_DIR}/build-i386/base/applications/mscutils/eventvwr/eventvwr.exe
    ${REACTOS_SOURCE_DIR}/build-i386/base/applications/mscutils/devmgmt/devmgmt.exe
    ${REACTOS_SOURCE_DIR}/build-i386/base/applications/msconfig/msconfig.exe
    ${REACTOS_SOURCE_DIR}/build-i386/base/applications/sndrec32/sndrec32.exe
    ${REACTOS_SOURCE_DIR}/build-i386/base/applications/kbswitch/kbswitch.exe
    # 32-bit dxdiag, for shellprobe's WoW64 run (tools/payloads/shellprobe): its System page
    # reads SMBIOS and GlobalMemoryStatusEx, both of which were broken for 32-bit callers.
    # (timedate.cpl is not staged: its WoW64 check is done, 20261212-205717-mRFcH3, and as an
    # entry here it went in twice, once as a closure root, which put a timedate000.cpl on the CD.)
    ${REACTOS_SOURCE_DIR}/build-i386/base/applications/dxdiag/dxdiag.exe
    ${REACTOS_SOURCE_DIR}/tools/doom/doom-i386.exe
    # sqlite32: a third-party STRESS guest (real SQLite, tools/stress/sqlite/build.sh).
    # Built on demand, so absent from a normal tree -- which is exactly what this
    # list is for. It IS machine-verdicted (0x600D), but it belongs here rather
    # than in _wow64_ladder because the ladder set must stage unconditionally and
    # this one legitimately does not exist most of the time; ladder.py grades it
    # from its OPTIONAL table instead.
    ${REACTOS_SOURCE_DIR}/tools/stress/sqlite/sqlite32.exe
    # lua32: the second third-party STRESS guest (real Lua 5.4,
    # tools/stress/lua/build.sh). Same deal as sqlite32 -- built on demand,
    # machine-verdicted (0x600D), graded from ladder.py's OPTIONAL table.
    ${REACTOS_SOURCE_DIR}/tools/stress/lua/lua32.exe
    # Wine's own conformance suites, i386, run under WoW64 by winlogon's
    # TryStartWow64Winetest. Present only after an i386 test-tree build
    # (`vibeos-cli build --arch i386 --test-tree --winetests user32`, which the
    # gate runs), so the EXISTS filter above is the opt-in: a normal tree stages
    # nothing. From build-i386-tests, never build-i386, so the canonical tree
    # carries no sticky winetest option. Also a closure root, like every other
    # guest -- a winetest links more of the CRT than any applet here does.
    ${REACTOS_SOURCE_DIR}/build-i386-tests/modules/rostests/winetests/user32/user32_winetest.exe
    )

set(_wow64_guest_ok TRUE)
foreach(_f ${_wow64_ladder})
    if(NOT EXISTS ${_f})
        set(_wow64_guest_ok FALSE)
        message(STATUS "WOW64 E4: ${_f} missing — syswow64 NOT staged on livecd (WoW64 probes will no-op)")
    endif()
endforeach()
# `vibeos-cli build --no-wow64-stage`: the caller is rebuilding build-i386
# concurrently (a gate), so the closure below would snapshot a half-cleaned tree
# -- measured: `UNRESOLVED import kernel32.dll` and a FATAL configure, because
# --clean deletes the cargo-built kernel32.dll. The gate restages afterwards.
option(VIBEOS_WOW64_NO_STAGE "Defer SysWOW64 staging (a concurrent i386 build is running)" OFF)
if(VIBEOS_WOW64_NO_STAGE)
    set(_wow64_guest_ok FALSE)
    message(STATUS "WOW64 E4: staging DEFERRED (VIBEOS_WOW64_NO_STAGE) — syswow64 NOT staged on this build")
endif()
# Every guest is admitted by an `if(EXISTS)` evaluated at CONFIGURE time, so
# BUILDING one does not make the next build stage it -- the cached configure
# still says it was absent, and the guest then reads as "did not run" rather
# than "was never staged". Depending on the paths was the first fix, and it
# does not work for the case it was for: CMake silently DROPS a configure
# dependency on a file that does not exist (measured, cmake 3.28: the path is
# absent from build.ninja), so creation re-ran nothing. The merge queue's
# integration tree sat in exactly that state -- configured before its guests
# existed, staging none of them forever after.
#
# So depend on the file when it exists, and otherwise on its nearest EXISTING
# ancestor directory: creating an entry bumps that directory's mtime, which
# ninja sees. Outside `if(_wow64_guest_ok)` on purpose -- the refused case is
# the one that needs it.
#
# But NOT when staging is deferred. VIBEOS_WOW64_NO_STAGE means a gate is
# rebuilding build-i386 at the same moment, so these files are relinked
# mid-build by design, and every one of them then post-dates build.ninja: the
# gate's ninja-reaffirm re-ran cmake, and the rewritten build.ninja relinked 36
# amd64 targets (gate 20261208-101725, 21 i386 exes relinked 10:22-10:29). A
# deferred build stages none of them, and the restage build that follows turns
# the option off, which re-configures anyway, so the dependency buys nothing here.
if(NOT VIBEOS_WOW64_NO_STAGE)
    foreach(_f ${_wow64_ladder} ${_wow64_extras})
        set(_dep ${_f})
        while(NOT EXISTS ${_dep})
            get_filename_component(_dep ${_dep} DIRECTORY)
        endwhile()
        set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS ${_dep})
    endforeach()
endif()
set(_wow64_extras_present "")
foreach(_f ${_wow64_extras})
    if(EXISTS ${_f})
        list(APPEND _wow64_extras_present ${_f})
    else()
        message(STATUS "WOW64 E4: optional ${_f} missing — not staged; the nine ladder guests are unaffected")
    endif()
endforeach()
# No staging, no snapshot: `build`'s closure check skips a build that stages nothing.
file(REMOVE ${CMAKE_BINARY_DIR}/wow64-closure.snapshot ${CMAKE_BINARY_DIR}/wow64-closure-shipped.snapshot)
if(_wow64_guest_ok)
    # The closure runs at CONFIGURE time, so ninja has no idea it exists: editing
    # wow64-closure.py or the INF it derives dynamic edges from would leave the
    # previously-staged module list on the livecd and the next boot would test the
    # OLD closure while looking like it tested the new one. Re-configure on either.
    set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS
                 ${REACTOS_SOURCE_DIR}/tools/fex/wow64-closure.py
                 ${REACTOS_SOURCE_DIR}/media/inf/nettcpip.inf)
    set(_wow64_closure_args
                ${REACTOS_SOURCE_DIR}/tools/fex/wow64-closure.py
                --build-dir ${REACTOS_SOURCE_DIR}/build-i386
                --include-prestaged --no-strip
                # Follow LoadLibrary targets named inside staged libraries too
                # (comctl32 -> msvfw32 for the Animate control). The livecd has
                # room; see string_referenced in the tool for the measurement.
                --library-literals
                # An i386 twin of every Win32 program in system32, as Windows x64 ships.
                # WoW64 redirects a 32-bit process's system32 to syswow64, so a program
                # with no twin is "file not found" to it: vdmprobe measured a `.bat` from a
                # 32-bit process failing with error 2 for want of cmd.exe, and reg, regsvr32,
                # rundll32, msiexec, xcopy... had the same gap. Derived from the committed
                # boot/media/{i386,amd64}.json, not named here, and the tool fails if an amd64
                # system32 program has no i386 build at all. Cost, measured 2026-12-12:
                # 127 programs + 18 DLLs, the staged set 194 -> 303 MB unstripped.
                --system32-twins
                # hid.dll: in user32_winetest's closure and in no other root's. A root of its
                # own (a closure root only, so the closure stages it once, not an extra that
                # add_cd_file would stage a second time) puts it in syswow64 whether or not this
                # tree built the winetest, so boot/media/amd64.json is the same either way;
                # without it the committed manifest was stale for one kind of tree or the other
                # (gate 20261220-205045-AE6rhG). Always built: system32 ships it.
                ${REACTOS_SOURCE_DIR}/build-i386/dll/win32/hid/hid.dll
                # The legacy CRTs: nothing here imports them, but Windows ships all three in
                # SysWOW64 and old 32-bit programs link them (tools/payloads/crtmath loads them).
                ${REACTOS_SOURCE_DIR}/build-i386/dll/win32/crtdll/crtdll.dll
                ${REACTOS_SOURCE_DIR}/build-i386/dll/win32/msvcrt20/msvcrt20.dll
                ${REACTOS_SOURCE_DIR}/build-i386/dll/win32/msvcrt40/msvcrt40.dll)
    # Every guest we STAGE is also a closure root. It was not always so:
    # the roots were the stock applets, and a ladder guest's imports were
    # covered only because some applet happened to import the same DLLs.
    # marshal32 linking ws2_32 was covered by that coincidence; the next
    # guest to link something new would have half-bound instead, which is
    # the crash-at-first-call this closure exists to prevent. Adding them
    # is currently a no-op (measured: same 64 modules), which is the point
    # — it costs nothing and stops depending on luck.
    set(_wow64_guest_roots ${_wow64_ladder} ${_wow64_extras_present})

    # Runs the closure over the arguments after _result, and records it in <_snapshot_name>.snapshot.
    function(wow64_closure _snapshot_name _result)
        execute_process(
            COMMAND python3 ${ARGN}
            OUTPUT_VARIABLE _out
            ERROR_VARIABLE _err
            RESULT_VARIABLE _rc)
        if(NOT _rc EQUAL 0)
            message(FATAL_ERROR "WOW64 E4: SysWOW64 import closure INCOMPLETE — refusing to stage a partial set (a half-bound module crashes at first call). Build the missing i386 module first.\n${_err}")
        endif()
        string(STRIP "${_out}" _out)
        # The closure is a CONFIGURE-time snapshot of build-i386, and an i386 rebuild does
        # not re-run configure: a DLL that gains an import or a LoadLibrary literal (257:
        # kbdjpn.dll naming five kbd DLLs) left this livecd staging the old set. Depending on
        # all ~180 staged modules would re-configure (~100 s) after nearly every i386 build;
        # instead record the argv and result here, `vibeos-cli build --arch amd64` re-runs it
        # (~2 s) before ninja and rewrites this file only when the result differs, and the
        # rewrite is what re-configures. Paths are @SRC@-relative so the check is
        # independent of the canonical mount. A raw `ninja` skips that check: re-run cmake.
        set(_snapshot ${CMAKE_BINARY_DIR}/${_snapshot_name}.snapshot)
        string(REPLACE ";" "\t" _argv "${ARGN}")
        string(REPLACE "${REACTOS_SOURCE_DIR}/" "@SRC@/" _argv "${_argv}")
        string(REPLACE "${REACTOS_SOURCE_DIR}/" "@SRC@/" _body "${_out}")
        file(WRITE ${_snapshot} "argv\t${_argv}\n${_body}\n")
        set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS ${_snapshot})
        set(${_result} "${_out}" PARENT_SCOPE)
    endfunction()
    # Two sets: what ships, on every CD, and what the live CD's test programs need as well.
    wow64_closure(wow64-closure-shipped _wow64_shipped ${_wow64_closure_args})
    wow64_closure(wow64-closure _wow64_closure ${_wow64_closure_args} ${_wow64_guest_roots})
    string(REPLACE "\n" ";" _wow64_shipped "${_wow64_shipped}")
    string(REPLACE "\n" ";" _wow64_lines "${_wow64_closure}")
    list(LENGTH _wow64_lines _wow64_n)
    message(STATUS "WOW64 E4: staging ${_wow64_n} i386 SysWOW64 modules + hello32/gui32 onto livecd, the shipped ones into reactos.cab")
    set(_wow64_has_comctl32 FALSE)
    set(_wow64_has_gdiplus FALSE)
    set(_wow64_staged_names "")
    foreach(_line ${_wow64_lines})
        string(REPLACE "\t" ";" _kv "${_line}")
        list(GET _kv 0 _name)
        list(GET _kv 1 _path)
        list(APPEND _wow64_staged_names ${_name})
        # wbem/ has its own directory; the cabinet's file list knows directories by number.
        get_filename_component(_dir "reactos/syswow64/${_name}" DIRECTORY)
        get_filename_component(_leaf "${_name}" NAME)
        get_filename_component(_built "${_path}" NAME)
        if(_line IN_LIST _wow64_shipped)
            # The cabinet stores a file under the name it has in the build.
            if(NOT _built STREQUAL _leaf)
                message(FATAL_ERROR "WOW64 E4: ${_path} would be ${_built} in reactos.cab, not ${_leaf}")
            endif()
            add_cd_file(FILE ${_path} DESTINATION ${_dir} NAME_ON_CD ${_leaf} FOR all)
        else()
            add_cd_file(FILE ${_path} DESTINATION ${_dir} NAME_ON_CD ${_leaf} FOR livecd)
        endif()
        if(_name STREQUAL "comctl32.dll")
            set(_wow64_has_comctl32 ${_path})
        elseif(_name STREQUAL "gdiplus.dll")
            set(_wow64_has_gdiplus ${_path})
        endif()
    endforeach()
    # The x86 side-by-side assemblies. A 64-bit Windows carries both
    # architectures in winsxs; with only the amd64 ones, the guest's comctl32
    # failed CreateActCtxW for both its v5 and v6 contexts, because it looks for
    # x86_microsoft.windows.common-controls_* manifests.
    if(_wow64_has_comctl32)
        foreach(_v 5.82.2600.2982 6.0.2600.2982)
            set(_asm x86_microsoft.windows.common-controls_6595b64144ccf1df_${_v}_none_deadbeef)
            add_cd_file(FILE ${_wow64_has_comctl32} DESTINATION reactos/winsxs/${_asm}
                        NAME_ON_CD comctl32.dll FOR all)
            add_cd_file(FILE ${REACTOS_SOURCE_DIR}/dll/win32/comctl32/${_asm}.manifest
                        DESTINATION reactos/winsxs/manifests FOR all)
        endforeach()
    endif()
    # And GDI+, which many 32-bit programs name in their manifest: without these the lookup
    # fails and they run on whatever gdiplus.dll the search path finds.
    if(_wow64_has_gdiplus)
        foreach(_v 1.0.14393.0 1.1.7601.23038)
            set(_asm x86_microsoft.windows.gdiplus_6595b64144ccf1df_${_v}_none_deadbeef)
            add_cd_file(FILE ${_wow64_has_gdiplus} DESTINATION reactos/winsxs/${_asm}
                        NAME_ON_CD gdiplus.dll FOR all)
            add_cd_file(FILE ${REACTOS_SOURCE_DIR}/dll/win32/gdiplus/${_asm}.manifest
                        DESTINATION reactos/winsxs/manifests FOR all)
        endforeach()
    endif()
    # The nine graded guests: the existence gate above already proved every one
    # of them, so these are unconditional.
    foreach(_f ${_wow64_ladder})
        add_cd_file(FILE ${_f} DESTINATION reactos/syswow64 FOR livecd)
    endforeach()
    # The robustness extras, whichever survived the presence filter. Same set and
    # same rationale as before (E8 charmap/mspaint/regedit/winver, E9
    # taskmgr/wordpad/clipbrd, E11 spider/eventvwr/devmgmt/msconfig/sndrec32/
    # kbswitch, plus testgui and the stock four) -- only no longer all-or-nothing
    # with the guests.
    foreach(_f ${_wow64_extras_present})
        # Most stock applets are system32 programs, so --system32-twins staged them already.
        get_filename_component(_leaf ${_f} NAME)
        string(TOLOWER ${_leaf} _leaf)
        if(_leaf IN_LIST _wow64_staged_names)
            continue()
        endif()
        if("${_f}" MATCHES "doom-i386\\.exe$")
            # winlogon launches it by the name it expects, not the build's.
            add_cd_file(FILE ${_f} DESTINATION reactos/syswow64 NAME_ON_CD doom.exe FOR livecd)
        else()
            add_cd_file(FILE ${_f} DESTINATION reactos/syswow64 FOR livecd)
        endif()
    endforeach()
    # The IWAD is data, not a PE, so it is not a closure root -- it rides here
    # beside doom.exe instead, and only when doom itself made it on.
    if(EXISTS ${REACTOS_SOURCE_DIR}/tools/doom/doom1.wad)
        add_cd_file(FILE ${REACTOS_SOURCE_DIR}/tools/doom/doom1.wad DESTINATION reactos/syswow64 FOR livecd)
    endif()
endif()

# spawn32/spawn64 rung 16's DOS/16-bit images (build-hello-compute.sh), beside each guest:
# the livecd is read-only, so the rung cannot write them. Not PEs, so not closure roots.
foreach(_vdm vdmdos.com vdmmz.exe vdmne16.exe)
    set(_vdm_file ${REACTOS_SOURCE_DIR}/build-fex-hello/${_vdm})
    if(EXISTS ${_vdm_file} AND NOT VIBEOS_WOW64_NO_STAGE)
        add_cd_file(FILE ${_vdm_file} DESTINATION reactos/syswow64 FOR livecd)
        add_cd_file(FILE ${_vdm_file} DESTINATION reactos/system32 FOR livecd)
    endif()
endforeach()

# hello64.exe — the BTCpu64 M1 guest (docs/engineering/wow64-x64-guest-design.md,
# Fork B). On arm64 it runs under FEX; HERE it runs natively, and that is the
# point: the same binary passing on real x86-64 hardware semantics is the oracle
# that the guest is right, independently of the emulator. An x64 exe is not a
# WoW64 guest, so system32, and it needs no i386 closure — hence outside both
# the ladder set and _wow64_guest_ok. Same configure-time EXISTS caveat as above,
# with the same nearest-existing-ancestor dependency fix.
# The rest of the x86-64 ladder (M2) rides the same rule: the 32-bit ladder's
# sources rebuilt for x86-64 by build-hello-compute.sh, each staged if built.
foreach(_x64_guest hello64 gui64 win64 file64 async64 marshal64 fault64 thread64
                   selfmod64 reg64 spawn64 apc64)
    set(_x64_exe ${REACTOS_SOURCE_DIR}/build-fex-hello/${_x64_guest}.exe)
    # Deferred: not staged below, so not a dependency either (see the i386 loop above).
    if(NOT VIBEOS_WOW64_NO_STAGE)
        set(_dep ${_x64_exe})
        while(NOT EXISTS ${_dep})
            get_filename_component(_dep ${_dep} DIRECTORY)
        endwhile()
        set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS ${_dep})
    endif()
    if(EXISTS ${_x64_exe} AND NOT VIBEOS_WOW64_NO_STAGE)
        add_cd_file(FILE ${_x64_exe} DESTINATION reactos/system32 FOR livecd)
    else()
        message(STATUS "BTCpu64: ${_x64_exe} not staged — ${_x64_guest} will no-op")
    endif()
endforeach()
# spawn64's native helper for rung 13 (xinject): on amd64 a native amd64
# program like spawn64 itself, staged under the name spawn64 starts.
set(_xinject ${REACTOS_SOURCE_DIR}/build-fex-hello/xinject-amd64.exe)
if(EXISTS ${_xinject} AND NOT VIBEOS_WOW64_NO_STAGE)
    add_cd_file(FILE ${_xinject} DESTINATION reactos/system32 NAME_ON_CD xinject.exe FOR livecd)
else()
    message(STATUS "BTCpu64: ${_xinject} not staged — spawn64 rung 13 will fail")
endif()

endif()

if(ARCH STREQUAL "amd64")
    # wow64cpu.dll is all Rust (wow64cpu-rust) and cargo links it:
    # sdk/lib/rust/wow64cpu-cargo (reactos-link, generated by tools/cargo_cell_gen.py).
    # The C still compiled, in an OBJECT library whose compile the cargo link replays.
    # Generated inputs those compiles read, ordered before them.
    add_library(wow64cpu_shims OBJECT
        # wow64cpu.c  # replaced by Rust (sdk/lib/rust/wow64cpu-rust/src/wow64cpu/wow64cpu.rs)
        rust_cohab_stub.c
        wow64cpu.S)
    target_link_libraries(wow64cpu_shims PRIVATE libntdll libwow64)
    add_dependencies(wow64cpu_shims psdk)
    add_cargo_module(wow64cpu wow64cpu-cargo wow64cpu.dll
        KIND win32dll
        BODY_CRATE wow64cpu-rust
        DESTINATION reactos/system32
        EXTRA_DEPENDS wow64cpu_shims psdk)
endif()
