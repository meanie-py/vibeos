
include_directories(${REACTOS_SOURCE_DIR}/win32ss ../gditools)

list(APPEND SOURCE
    AddFontMemResourceEx.c
    AddFontResource.c
    BeginPath.c
    CombineRgn.c
    CombineTransform.c
    CreateBitmap.c
    CreateBitmapIndirect.c
    CreateCompatibleDC.c
    CreateDIBPatternBrush.c
    CreateFont.c
    CreateFontIndirect.c
    CreateHalftonePalette.c
    CreateIconIndirect.c
    CreatePen.c
    CreateRectRgn.c
    DPtoLP.c
    EngAcquireSemaphore.c
    EngCreateSemaphore.c
    EngReleaseSemaphore.c
    EnumFontFamilies.c
    ExcludeClipRect.c
    ExtCreateRegion.c
    FrameRgn.c
    GdiConvertBitmap.c
    GdiConvertBrush.c
    GdiConvertDC.c
    GdiConvertFont.c
    GdiConvertPalette.c
    GdiConvertRegion.c
    GdiDeleteLocalDC.c
    GdiGetCharDimensions.c
    GdiGetLocalBrush.c
    GdiGetLocalDC.c
    GdiReleaseLocalDC.c
    GdiSetAttrs.c
    GetCharWidth.c
    GetClipBox.c
    GetClipRgn.c
    GetCurrentObject.c
    GetDIBColorTable.c
    GetDIBits.c
    GetFontResourceInfoW.c
    GetGlyphIndices.c
    GetGlyphOutline.c
    GetRandomRgn.c
    GetPixel.c
    GetStockObject.c
    GetTextExtentExPoint.c
    GetTextFace.c
    GetTextMetrics.c
    LPtoDP.c
    MaskBlt.c
    NtGdiAddFontResource.c
    OffsetClipRgn.c
    OffsetRgn.c
    PaintRgn.c
    PatBlt.c
    PolyTo.c
    Rectangle.c
    RealizePalette.c
    SelectObject.c
    SetBoundsRect.c
    SetDCPenColor.c
    SetDIBits.c
    SetDIBitsToDevice.c
    SetLayout.c
    SetMapMode.c
    SetPixel.c
    SetSysColors.c
    SetWindowExtEx.c
    SetWorldTransform.c
    StretchBlt.c
    TextTransform.c)

# These five catch an exception they provoke on purpose (a NULL or -1 argument) in
# _SEH2_EXCEPT. Under the default _USE_DUMMY_PSEH that handler is dead code, so the
# expected exception killed the process (0xC0000005, every arch, 2026-12-04 fontgrade).
# They get real SEH the delayimp apitests' way: _USE_NATIVE_SEH plus the -windows-msvc
# retarget. They skip the PCH, which is built for the gnu target.
list(APPEND GDI32_APITEST_NATIVE_SEH
    AddFontResourceEx.c
    CreateDIBitmap.c
    CreateDIBSection.c
    ExtCreatePen.c
    GetObject.c
    SetBrushOrgEx.c
)
set_source_files_properties(${GDI32_APITEST_NATIVE_SEH} PROPERTIES COMPILE_DEFINITIONS _USE_NATIVE_SEH)
if(ARCH STREQUAL "i386")
    set_source_files_properties(${GDI32_APITEST_NATIVE_SEH} PROPERTIES COMPILE_OPTIONS "--target=i686-pc-windows-msvc;-fasync-exceptions")
elseif(ARCH STREQUAL "amd64")
    set_source_files_properties(${GDI32_APITEST_NATIVE_SEH} PROPERTIES COMPILE_OPTIONS "--target=x86_64-pc-windows-msvc;-fasync-exceptions")
elseif(ARCH STREQUAL "arm64")
    set_source_files_properties(${GDI32_APITEST_NATIVE_SEH} PROPERTIES COMPILE_OPTIONS "--target=aarch64-pc-windows-msvc;-fasync-exceptions")
endif()

list(APPEND PCH_SKIP_SOURCE
    testlist.c
    ${GDI32_APITEST_NATIVE_SEH})

add_executable(gdi32_apitest
    ${SOURCE}
    ${PCH_SKIP_SOURCE}
    resource.rc)

target_link_libraries(gdi32_apitest ${PSEH_LIB} gditools win32ksys)
set_module_type(gdi32_apitest win32cui)
add_importlibs(gdi32_apitest gdi32 user32 msvcrt kernel32 ntdll)
add_pch(gdi32_apitest precomp.h "${PCH_SKIP_SOURCE}")
add_rostests_file(TARGET gdi32_apitest)
