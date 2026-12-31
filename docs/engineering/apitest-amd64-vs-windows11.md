# apitest on amd64: subtests Windows 11 passes and we fail

The list behind the roadmap entry "137 apitest subtests that Windows 11 passes fail here". It is a measuring
list: a row that fails more checks than here has got worse. It is not a list of bugs to fix in this order.

**How it was made (2026-12-26).** Eight full apitest sweeps on amd64, all 531's code, built with
`fdc7ae227ad` (five files in tools/ differ, none of them in the system), one image, no uncommitted changes:
`20261225-234401-j0vr6D`, `20261226-000629-bSh8Kx`, `20261226-000730-sEijii`, `20261226-002857-2db62B`,
`20261226-002957-4RtpC3`, `20261226-005129-9yesE9`, `20261226-005229-kOOkUQ`, `20261226-011637-sA2FsN`.
Windows 11 (build 26300) ran the same suites with the same runner; its rows are in
`tools/conformance-baseline/win11-amd64/apitest.txt`. A row is here when Windows passes every check and we
fail at least one check in every one of the eight sweeps (counted by failed checks, not by exit code).
No row failed in only some of the sweeps, so there is no list of flaky rows. Each suite starts in a
writable folder of its own, with `%TEMP%` in it; the notes compare with a sweep of the same code without
it (`20261225-224656-7D4kLY`).

**Account and session.** Windows: a local administrator, elevated (High Mandatory Level, Administrators
enabled), session 1, on the console (`20261226-041016-5lHnCL`). Ours: Administrator, logged on
automatically on the live CD; session 0 from reading the code, not printed, and the token's groups not
printed either. A search of the failure messages for access denied, privileges, tokens and sessions finds
only the two setup rows below; that is a text search, not a test.

**Fixed since, taken out of the list:** 21 GDI rows (2026-12-28; sweeps `20261227-020558-6C7LuF` and
`20261228-021209-XwGslh`, the same in both; Windows 11 passes them with the same number of checks).
And 11 more by 2026-12-31. All but `EnumSystemCodePages` pass in `20261228-021209-XwGslh`, a sweep of batch 540 with the GDI branch:

| Rows | Fixed in batch | Remark |
|---|---|---|
| `ole32_apitest` (whole suite); `user32_apitest` `keybd_event` | 535 | ole32's 2 failures were in `initializespy`; its second test, `PropertySetString`, is newer than the count |
| `advapi32_apitest` `StringSecurityDescriptor` | 539 | the test has 209 checks now, 14 when Windows 11 ran it |
| `ntdll_apitest` `DllLoadNotification`, `NtAcceptConnectPort`, `NtQuerySection`, `NtUnloadDriver`, `RtlDosSearchPath_Ustr`, `RtlInitializeNtUserPfn`, `RtlpEnsureBufferSize` | 540 | same number of checks as Windows 11, but `RtlpEnsureBufferSize` skips one part (196 checks, Windows 199) |
| `kernel32_apitest` `EnumSystemCodePages` | 543 | 789 checks, Windows 866 (`20261228-030300-sjZOjY`) |

**Failed checks** is the count in each sweep (one number when all eight agree). "Breaks off" means the
test stopped with that exception, so its later checks are not seen.

## Owners (2026-12-31, after batch 546)

Rows that share a cause are handed out together. Each owner has the reading behind their rows.

| Rows | Area | Owner |
|---|---|---|
| `gdi32_apitest` `GetTextFace`, `EnumFontFamilies`, `CreateFontIndirect` | fonts: System bitmap font and the face chosen for an unknown name | upstream-sync, with the System and Fixed fonts |
| `ntdll_apitest` `NtNotifyChangeMultipleKeys` | registry change notification | research |
| `shlwapi_apitest` `CharUpperNoDBCS`, `IStreamPidl`, `MapWin32ErrorToSTG`, `NextPath`, `SHGetFileDescription`, `SHInvokeCommandsOnContextMenu` | exports that are still placeholders; the test breaks off | conformance |
| `ntdll_apitest` `_snprintf`, `_snwprintf`, `_vsnprintf`, `_vsnwprintf`, `sprintf` | the printf family inside ntdll behaves like Windows XP | CRT, after measuring on Windows 11 |
| `kernel32_apitest` `SystemFirmware` | firmware table query; the test breaks off | conformance |
| `ntdll_apitest` `NtQueryVolumeInformationFile` | the CD file system reports 0 bytes when a short buffer only earns a warning | conformance |
| `shlwapi_apitest` `SHPropertyBag` | the property bag in memory follows Windows XP, not Vista and later | conformance |
| `imm32_apitest` `ImmEnumInputContext`, `ImmGetImeInfoEx`, `himc`; `user32_apitest` `MessageStateAnalyzer` | no default input context for a thread. `ImmEnumInputContext` also fails by itself: imm32's list of contexts comes back empty whenever its memory was allocated | fex (roadmap: no default input context); both fixes are on branch win32k-imm-nls |
| `iphlpapi_apitest` `GetExtendedTcpTable`, `GetExtendedUdpTable`, `GetOwnerModuleFromTcpEntry`, `GetOwnerModuleFromUdpEntry` | connection tables empty: the network driver doesn't answer | conformance |
| `gdi32_apitest` `SetLayout` | mirrored windows for Arabic and Hebrew | conformance, a request of its own |
| `kernel32_apitest` `ReadFile`, `WriteFile` | last error after a successful `GetOverlappedResult` | conformance |
| `advapi32_apitest` `RegOpenKeyExW`; `ntdll_apitest` `NtOpenKey`, `NtCreateProfile` | unaligned pointers refused | conformance |
| `msvcrt_apitest` `acos`; `ucrtbase_apitest` `acos` | `acosf` one bit off for very small inputs and at −1 | CRT |
| `shlwapi_apitest` `PathIsUNC`, `PathIsUNCServer`, `PathUnExpandEnvStrings`, `PathUnExpandEnvStringsForUser` | `\\?\` paths taken as network paths; folding paths back into variables | conformance |
| `ntdll_apitest` `RtlIsNameLegalDOS8Dot3`, `RtlUpcaseUnicodeStringToCountedOemString` | upper-casing into the OEM code page | conformance |
| `ws2_32_apitest` `getservbyname`, `getservbyport` | service aliases lost when the services file is read | conformance |
| `winhttp_apitest`, `wininet_apitest` (whole suites) | Winsock loaded at start instead of on first use | rustconv-speedrun |
| `cmd_apitest` `cd` (line 54, `cd ""`) | an empty name gives an error | conformance |
| `ntdll_apitest` `NtCreateThread`, `RtlCaptureContext` | a new thread's floating-point state; parts are QEMU's | smp-bringup, after its scheduler change |
| `user32_apitest` `VirtualKey` | `MapVirtualKey` for right Ctrl | rpi-bringup |
| `gdi32_apitest` `AddFontMemResourceEx`, `GetFontResourceInfoW`, `GetGlyphOutline`, `GetTextMetrics`, `TextTransform` | font details: rotation, outline metrics; our Tahoma and Marlett are clones with their own metrics | upstream-sync |
| `user32_apitest` `CopyImage`, `CreateDialog`, `CreateWindowEx`, `DrawText`, `GW_ENABLEDPOPUP`, `GetDCEx`, `RedrawWindow`, `SetCursorPos`, `SetProp`; `win32u_apitest` `NtUserProcessConnect`, `NtUserScrollDC`, `NtUserUpdatePerUserSystemParameters` | windows and messages, one by one | rpi-bringup |
| `kernel32_apitest` `PrivMoveFileIdentityW`, `GetComputerNameEx`, `dosdev`, `FindFiles`, `SetUnhandledExceptionFilter` | kernel32 one by one | CRT (computer-name values on the live CD: none yet) |
| `kernel32_apitest` `TunnelCache`, `UEFIFirmware` | firmware variables not implemented; one row may be QEMU or FAT | none yet |
| `msvcrt_apitest` `crtdata`, `fabs`, `ieee`, `splitpath`; `dbghelp_apitest` `rsym` | C runtime one by one; symbol flags | CRT (`static_construct`: with the TLS unload work) |
| `npfs_apitest` | named pipe limits | fex, after its repair work |
| `acpi_apitest` `Bus_PDO_EvalMethod` | ACPI method evaluation | research, last |
| `cmd_apitest` `fc`; `advpack_apitest`; `fontext_apitest` `GetDisplayNameOf`, `shellext`; `setupapi_apitest` `SetupDiInstallClassExA`; `sfc_apitest` `SfcIsFileProtected`; `shdocvw_apitest` `WinList`; `shlwapi_apitest` `IShellFolderHelpers`, `PathFindOnPath`; `ws2_32_apitest` `open_osfhandle`; `uxtheme_apitest` `GetThemeParseErrorInfo` | one per module (with the Fonts folder names) | rustconv-speedrun |
| `apphelp_apitest` `layerapi` | a new compatibility layer goes to the end of the list, since Windows 8 it goes first (28 checks); an empty default value in the `Layers` key (5) | CRT |
| `apphelp_apitest` `db` | `apphelp.dll` says it is version 6.0; with 10.0, `env` runs checks it skips today and `apphelp` expects other results | CRT |
| `appshim_apitest` `ignoreloadlib` | the shim is in `acgenral.dll` since Windows 8, ours is in `aclayers.dll`; the test stops there | CRT |
| `appshim_apitest` `ignorefreelib` | probably DLLs with thread-local data staying loaded | rustconv-speedrun (with the TLS unload work) |
| `com_apitest` `windows_storage` | `MruPidlList` and `MruLongList` can't be created through `IUnknown` (2 checks) | CRT |
| `com_apitest`, the rest of the six rows | mostly which DLL holds a class, which programs don't notice; missing interfaces, of which `IPropertyStore` on shortcuts matters most (roadmap) | none |

## Main list (102 left of 134)

| Suite | Subtest | Failed checks | Windows passes | Note |
|---|---|---|---|---|
| `acpi_apitest` | `Bus_PDO_EvalMethod` | 9 | 335 |  |
| `advapi32_apitest` | `RegOpenKeyExW` | 1 | 5 |  |
| `advpack_apitest` | (whole suite) | 28 | 610 |  |
| `apphelp_apitest` | `db` | 1 | 908 | runs more checks since the writable folder (1 of 910 fail; before, 0 of 0) |
| `apphelp_apitest` | `layerapi` | 33 | 637 | runs more checks since the writable folder (33 of 676 fail; before, 23 of 66) |
| `appshim_apitest` | `ignorefreelib` | 3 | 32 |  |
| `appshim_apitest` | `ignoreloadlib` | 2 | 78 |  |
| `cmd_apitest` | `cd` | 7 | 27 | test setup for 4 of 7: lines 51 and 53 use `C:\Program Files`, which the live CD's scratch disk C: doesn't have; line 54 (`cd ""`) is ours |
| `cmd_apitest` | `fc` | 25 | 310 | runs more checks since the writable folder (25 of 310 fail; before, 0 of 0) |
| `cmd_apitest` | `pushd` | 6 | 195 | test setup: all 6 come from lines 118, 124 and 125, which use `C:\Program Files` |
| `com_apitest` | `certmgr` | 5 | 1849 |  |
| `com_apitest` | `combase` | 2 | 926 |  |
| `com_apitest` | `netcfgx` | 2 | 925 |  |
| `com_apitest` | `netshell` | 19 | 10145 |  |
| `com_apitest` | `prnfldr` | 9 | 918 |  |
| `com_apitest` | `windows_storage` | 56 | 9153 |  |
| `dbghelp_apitest` | `rsym` | 9 | 8 | runs more checks since the writable folder (9 of 133 fail; before, 3 of 5) |
| `fontext_apitest` | `GetDisplayNameOf` | 2 | 30 |  |
| `fontext_apitest` | `shellext` | 2 | 16 |  |
| `gdi32_apitest` | `AddFontMemResourceEx` | 23 | 152 |  |
| `gdi32_apitest` | `CreateFontIndirect` | 3 | 152 |  |
| `gdi32_apitest` | `EnumFontFamilies` | 32 | 364 |  |
| `gdi32_apitest` | `GetFontResourceInfoW` | 1 | 295 | runs more checks since the writable folder (1 of 232 fail; before, 0 of 174) |
| `gdi32_apitest` | `GetGlyphOutline` | 355 | 1684 | 287 of them expected: our font files (below) |
| `gdi32_apitest` | `GetTextFace` | 2 | 48 |  |
| `gdi32_apitest` | `GetTextMetrics` | 46 | 864 | 37 of them expected: our font files (below) |
| `gdi32_apitest` | `SetLayout` | 520 | 1107 |  |
| `gdi32_apitest` | `TextTransform` | 125 | 3080 |  |
| `imm32_apitest` | `ImmEnumInputContext` | 21 | 44 |  |
| `imm32_apitest` | `ImmGetImeInfoEx` | 8 | 24 |  |
| `imm32_apitest` | `himc` | 21 | 60 |  |
| `iphlpapi_apitest` | `GetExtendedTcpTable` | 8 | 19 |  |
| `iphlpapi_apitest` | `GetExtendedUdpTable` | 4 | 8 |  |
| `iphlpapi_apitest` | `GetOwnerModuleFromTcpEntry` | 1 | 7 |  |
| `iphlpapi_apitest` | `GetOwnerModuleFromUdpEntry` | 1 | 7 |  |
| `kernel32_apitest` | `FindFiles` | 10 | 367 |  |
| `kernel32_apitest` | `GetComputerNameEx` | 10 | 365 |  |
| `kernel32_apitest` | `PrivMoveFileIdentityW` | 1 | 21 | runs more checks since the writable folder (1 of 21 fail; before, 0 of 0) |
| `kernel32_apitest` | `ReadFile` | 3 | 68 |  |
| `kernel32_apitest` | `SetUnhandledExceptionFilter` | 1 | 11 |  |
| `kernel32_apitest` | `SystemFirmware` | breaks off, 0xc0000005 | 250 |  |
| `kernel32_apitest` | `TunnelCache` | 1 | 16 | runs more checks since the writable folder (1 of 16 fail; before, 0 of 0) |
| `kernel32_apitest` | `UEFIFirmware` | 1 | 17 |  |
| `kernel32_apitest` | `WriteFile` | 3 | 44 | runs more checks since the writable folder (3 of 44 fail; before, 0 of 0) |
| `kernel32_apitest` | `dosdev` | 6 | 146 |  |
| `msvcrt_apitest` | `acos` | 14 | 230 |  |
| `msvcrt_apitest` | `crtdata` | 3 | 117 |  |
| `msvcrt_apitest` | `fabs` | 4 | 40 |  |
| `msvcrt_apitest` | `ieee` | 10 | 286 |  |
| `msvcrt_apitest` | `splitpath` | 4 | 43 |  |
| `msvcrt_apitest` | `static_construct` | 2 | 28 |  |
| `npfs_apitest` | (whole suite) | 19 | 40 |  |
| `ntdll_apitest` | `NtCreateProfile` | 2 | 57 |  |
| `ntdll_apitest` | `NtCreateThread` | 47 | 150 |  |
| `ntdll_apitest` | `NtNotifyChangeMultipleKeys` | 18 | 31 |  |
| `ntdll_apitest` | `NtOpenKey` | 1 | 5 |  |
| `ntdll_apitest` | `NtQueryVolumeInformationFile` | breaks off, 0xc0000005 | 90 |  |
| `ntdll_apitest` | `RtlCaptureContext` | 10 | 275 |  |
| `ntdll_apitest` | `RtlIsNameLegalDOS8Dot3` | 1 | 6 |  |
| `ntdll_apitest` | `RtlUpcaseUnicodeStringToCountedOemString` | 1 | 5 |  |
| `ntdll_apitest` | `_snprintf` | 1 | 29 |  |
| `ntdll_apitest` | `_snwprintf` | 1 | 29 |  |
| `ntdll_apitest` | `_vsnprintf` | breaks off, 0xc0000005 | 13 |  |
| `ntdll_apitest` | `_vsnwprintf` | breaks off, 0xc0000005 | 12 |  |
| `ntdll_apitest` | `sprintf` | breaks off, 0xc0000005 | 79 |  |
| `setupapi_apitest` | `SetupDiInstallClassExA` | 13 | 35 | runs more checks since the writable folder (13 of 35 fail; before, 0 of 0) |
| `sfc_apitest` | `SfcIsFileProtected` | 17 | 23 |  |
| `shdocvw_apitest` | `WinList` | 11 | 5 |  |
| `shlwapi_apitest` | `CharUpperNoDBCS` | breaks off, 0x80000100 | 37 |  |
| `shlwapi_apitest` | `IShellFolderHelpers` | 1 | 19 |  |
| `shlwapi_apitest` | `IStreamPidl` | breaks off, 0x80000100 | 40 |  |
| `shlwapi_apitest` | `MapWin32ErrorToSTG` | breaks off, 0x80000100 | 6 |  |
| `shlwapi_apitest` | `NextPath` | breaks off, 0x80000100 | 38 |  |
| `shlwapi_apitest` | `PathFindOnPath` | 12 | 255 |  |
| `shlwapi_apitest` | `PathIsUNC` | 2 | 21 |  |
| `shlwapi_apitest` | `PathIsUNCServer` | 1 | 10 |  |
| `shlwapi_apitest` | `PathUnExpandEnvStrings` | 1 | 19 |  |
| `shlwapi_apitest` | `PathUnExpandEnvStringsForUser` | 9 | 52 |  |
| `shlwapi_apitest` | `SHGetFileDescription` | breaks off, 0x80000100 | 20 |  |
| `shlwapi_apitest` | `SHInvokeCommandsOnContextMenu` | breaks off, 0x80000100 | 24 |  |
| `shlwapi_apitest` | `SHPropertyBag` | breaks off, 0xc0000005 | 241 |  |
| `ucrtbase_apitest` | `acos` | 14 | 230 |  |
| `user32_apitest` | `CopyImage` | 3 | 162 |  |
| `user32_apitest` | `CreateDialog` | 1 | 4 |  |
| `user32_apitest` | `CreateWindowEx` | 82 | 482 |  |
| `user32_apitest` | `DrawText` | 2 | 1081 |  |
| `user32_apitest` | `GW_ENABLEDPOPUP` | 2 | 10 |  |
| `user32_apitest` | `GetDCEx` | 3, 3, 3, 2, 3, 3, 3, 3 | 130 |  |
| `user32_apitest` | `MessageStateAnalyzer` | 10 | 37 |  |
| `user32_apitest` | `RedrawWindow` | 13 | 43 |  |
| `user32_apitest` | `SetCursorPos` | 1 | 19 | a real bug: the low-level mouse hook is called twice for one movement (it didn't fail in the sweep without the folder) |
| `user32_apitest` | `SetProp` | 5 | 65561 |  |
| `user32_apitest` | `VirtualKey` | 1 | 18 |  |
| `uxtheme_apitest` | `GetThemeParseErrorInfo` | 7 | 3 | runs more checks since the writable folder (7 of 12 fail; before, 0 of 0) |
| `win32u_apitest` | `NtUserProcessConnect` | 1 | 1 |  |
| `win32u_apitest` | `NtUserScrollDC` | 1 | 17 |  |
| `win32u_apitest` | `NtUserUpdatePerUserSystemParameters` | 6 | 6 |  |
| `winhttp_apitest` | (whole suite) | 1 | 19 |  |
| `wininet_apitest` | (whole suite) | 1 | 16 |  |
| `ws2_32_apitest` | `getservbyname` | 8 | 122 |  |
| `ws2_32_apitest` | `getservbyport` | 10 | 130 |  |
| `ws2_32_apitest` | `open_osfhandle` | 1 | 7 |  |

## Rows that fail on Windows 11 too, but in other checks

The main list holds only rows that Windows 11 passes completely. 65 more rows fail on both systems and have checks that
fail only here. The analyst read the ones below on 2026-12-31 (master `0e42d8ad47f`, sweep `20261226-000629-bSh8Kx`);
no fix has been tried yet. Unless noted, the C does the same as our Rust.

| Rows | Checks that fail only here | Cause | Owner |
|---|---|---|---|
| `ntdll_apitest` `load_notifications`, `RtlGetUnloadEventTrace` | nearly all | a DLL with thread-local data that a program loads itself is never unloaded (our Rust only) | rustconv-speedrun (TLS unload work) |
| `ntdll_apitest` `load_notifications` | :136 :138 | a DLL whose start code raised an exception is still told to detach; Windows 11 doesn't do that | none |
| `opengl32_apitest` `sw_pixelformat` | :169 to :181 | changing to a display mode we don't have reports success and changes nothing | upstream-sync |
| `user32_apitest` `TrackPopupMenuEx` | :46 | `TPM_WORKAREA` is refused, so such a menu never opens | upstream-sync |
| `user32_apitest` `DeferWindowPos` | 14 checks | `SWP_NOOWNERZORDER` is ignored: owned popups are raised too | upstream-sync |
| `user32_apitest` `DeferWindowPos` | 15 checks | an owner and its popups don't move as one group, a batch is applied one window at a time, one last error | upstream-sync; measure Windows 11's messages first |
| `gdi32_apitest` `GetRandomRgn` | :164 to :167 | the clip region of a window's DC is shifted when the window moves | upstream-sync |
| `gdi32_apitest` `SetDIBitsToDevice` | :549 :550 | a band of a top-down image is skipped | upstream-sync |
| `gdi32_apitest` `CreateDIBitmap` | 140 checks | six argument checks differ; hardly visible | upstream-sync |
| `user32_apitest` `CreateIconFromResourceEx` | :89 | the PNG library is asked before the data is known to be a PNG, which changes the last error | none |
| `kernel32_apitest` `DefaultActCtx`, `FindActCtxSectionStringW` | all | queries on the default activation context, its assembly section, and two class lists of the common controls | none |
| `com_apitest` `explorerframe` | 24 checks | we have no `explorerframe.dll`; `browseui` holds its classes | none |
| `utildll_apitest` `CachedGetUserFromSid` | :74 | we have no `utildll.dll` | none |
| `dbghelp_apitest` `pdb` | :408; :446 to :448 | one flag of a public symbol; the test depends on the order of the symbols | none |
| `wlanapi_apitest` | :71 | an invalid handle gives another error; see the RPC entry in the roadmap | upstream-sync |
| `advapi32_apitest` `LockServiceDatabase` | 13 checks | last error after success, and the lock's owner; the test breaks off on Windows 11 | none |

Not ours: `advapi32_apitest` `eventlog_supp` (the event log can't write its files on the read-only live CD, which
therefore has no event log), and `uxtheme_apitest` `DrawThemeParentBackground` (the test wants a fault inside the call;
we check the address without one and return the right error).

The other 45 rows were read later the same day. Same master, same sweep, no fix tried. "Ours" means the C does it right.

| Rows | Checks that fail only here | Cause | Owner |
|---|---|---|---|
| `win32u_apitest` `NtUserGetThreadState`; `comctl32_apitest` `buttonv6` | :87 :212; :796 | ours: no default input context (roadmap) | fex |
| `user32_apitest` `GetSystemMetrics` | :360 | ours: the DBCS flag is read from the wrong place (roadmap) | fex |
| `user32_apitest` `GetSystemMetrics` | 83 checks | last error 126, probably left behind when `uxtheme.dll` loads: `DisableThreadLibraryCalls` fails for a DLL with thread-local data | none |
| `iphlpapi_apitest` `SendARP` | 69 checks | ours: the network driver doesn't know the request (roadmap) | rpi-bringup |
| `afd_apitest` `windowsize` | :117 to :162 | buffer sizes are refused before `connect` (roadmap) | rustconv-speedrun |
| `afd_apitest` `send`, `windowsize` | 6 checks | a socket opened directly at the driver uses the packet from Vista on; we expect the older one | none |
| `user32_apitest` `MenuUI` | 12 checks | a right click outside an open menu is ignored (roadmap) | upstream-sync |
| `com_apitest` `ieframe`, `shdocvw`, `shell32`, `zipfldr` | many | missing classes and interfaces. `ShellUIHelper` has code but can't be created: upstream-sync. Attachment services, shell links and icons for `.url` files, folder shortcuts: none | see left |
| `ntdll_apitest` `NtQueryInformationThread` | 45 checks | 15 information classes are missing; ideal processor, page priority, cycle time and suspend count matter most | none |
| `kernel32_apitest` `SetComputerNameExW` | 82 checks | the live CD has no `NV Hostname`; its `Hostname` is still `ROSHost` | none |
| `apphelp_apitest` `apphelp` | 57 checks | `apphelp.dll` says it is version 6.0; 10.0 also needs the newer names | CRT |
| `shlwapi_apitest` `AssocQueryKey` | 4 checks | an unknown file type doesn't fall back to `HKCR\Unknown` | none |
| `kernel32_apitest` `DeviceIoControl` | 6 checks | partmgr's answers to short buffers and to the suggested link name | none |
| `ntdll_apitest` `NtSetInformationProcess` | 5 checks | the size of an LDT entry; working set watch and handle tracing are missing | none |
| `ntdll_apitest` `NtSetDefaultLocale` | 7 checks | nonsense locales are refused (roadmap) | upstream-sync |
| `ntdll_apitest` `NtSystemInformation`; `iphlpapi_apitest` `icmp` | 1; 2 | another error for a time adjustment of 0; closing the handle −1 succeeds | none |
| `user32_apitest` `GetClassInfo`; `win32u_apitest` `NtUserCreateWindowEx` | 2; 2 | the desktop class has Windows 2003's values; the menu name is returned twice. The `win32u_apitest` row has no comparison: Windows 11 no longer has a function it calls | none |
| `user32_apitest` `desktop` | :342 :345 | `CloseHandle` closes a desktop handle | none |
| `user32_apitest` `TrackMouseEvent` | :431 | the cursor's position is kept although a low-level hook dropped the move | none |
| `comctl32_apitest` `buttonv6` | :788 :792 :799 :807 | no `NM_THEMECHANGED`, one colour request too few, state bit 0x20 | none |
| `gdi32_apitest` `AddFontResource` | :91 :93 | the metrics file of a Type 1 font is loaded as a font | none |
| `win32u_apitest` `NtGdiCreateBitmap`, `NtGdiDoPalette`, `NtGdiPolyPolyDraw`, `NtUserCreateAcceleratorTable` | 2; 4; 5; 1 | last errors, an internal palette flag, the order of two checks | none |
| `win32u_apitest` `NtGdiDdCreateDirectDrawObject`, `NtGdiDdDeleteDirectDrawObject` | 1; 1 | the delete function is a placeholder. No comparison: Windows 11 no longer has these functions | none |
| `ntdll_apitest` `_stricmp`, `_strnicmp`, `_wcsicmp`, `_wcsnicmp`, `_strlwr`, `_wcsupr` | 18 checks | ours: a null string counts as empty instead of faulting | none |
| `ntdll_apitest`, `msvcrt_apitest` `strlen`; `msvcrt_apitest` `_mbsstr`, `_mbsncmp` | 9 checks | the same, as in the C | none |

Fixed on master since that sweep: `user32_apitest` `GetUserObjectInformation` (27 checks) and `ntdll_apitest`
`NtQueryInformationToken` (:779). Probably not ours: `msvcrt_apitest` `fpcontrol` (16 checks; QEMU's software emulation doesn't
raise these exceptions, one run on WHPX or KVM would show it) and `umkm_apitest` `SystemCall` (:255, the test).

## Expected differences: our Tahoma and Marlett are not Microsoft's (324 checks in 2 rows)

`GetGlyphOutline` and `GetTextMetrics` compare with numbers that Windows gets from Microsoft's Tahoma and
Marlett. We ship other fonts under those names: `media/fonts/tahoma.ttf`, a look-alike based on Bitstream Vera
(`media/fonts/doc/Tahoma/LICENSE.txt`), and `media/fonts/Marlett.ttf`, made for ReactOS. Their heights match
Microsoft's, their widths and glyph outlines don't, and Tahoma has its own bitmaps for 8 to 16 pixels.
Microsoft's files can't be shipped, so these checks are expected to differ. The face chosen is right, and each
of our values follows from our font files: the analyst read the files' tables with a small program of its own
and got every one of our failing numbers (sweep `20261226-000629-bSh8Kx`, 531's code; batch 536 changed
neither the fonts nor the font code).

| Subtest | Checks | What differs |
|---|---|---|
| `GetGlyphOutline` | 265 | glyph box, origin and cell width for Tahoma and Marlett at −12 and −14 |
| `GetGlyphOutline` | 22 | `GGO_BITMAP` buffer size, which follows from the box height |
| `GetTextMetrics` | 37 | width of "This is a test." in Tahoma, at every height but +1: from Tahoma's bitmaps at 8 to 16 pixels, otherwise from its outline widths |

Not expected, and still counted as failures: in `GetGlyphOutline`, 66 checks where `GGO_METRICS` returns 1
while Windows returns a size whose rule is not known yet, and 2 where `GetGlyphOutlineWow` is a placeholder;
in `GetTextMetrics`, 5 for `lfHeight` +1 (only −1 is raised to 2), 3 for +3 and 1 for the internal leading
at +32.

## Setup, not judged (3)

These fail because a sweep runs with `%SystemRoot%` on the read-only live CD. `LoadImageGCC` writes a file
there without checking that it opened, and crashes; on Windows the test returns early. `NtReadFile` and
`NtWriteFile` create their test file there with `FILE_SUPERSEDE`, which the CD refuses.

| Suite | Subtest | Failed checks | Windows passes | Note |
|---|---|---|---|---|
| `user32_apitest` | `LoadImageGCC` | breaks off, 0xc0000005 | 0 | setup: writes below `%SystemRoot%`, the read-only CD |
| `ntdll_apitest` | `NtReadFile` | 17 | 18 | setup: writes below `%SystemRoot%`, the read-only CD |
| `ntdll_apitest` | `NtWriteFile` | 21 | 24 | setup: writes below `%SystemRoot%`, the read-only CD |
