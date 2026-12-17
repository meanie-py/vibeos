// AUTO-GENERATED from win32ss/w32ksvc32.h, w32ksvc64.h and w32ksvcfail.h by
// `tools/codegen w32k-napi`. Do not edit: regenerate.
//
// win32ss/napi.h's tables, which main_rust_shims.c used to compile from C. The entries
// erase each service to `*const ()`: the dispatcher calls through the table with the
// argument bytes from Win32kSSPT, so only the address matters. Each extern takes its
// argument count in `usize`s, so i386's stdcall decoration (_Name@N) is the real one.
#![allow(non_upper_case_globals)]
#![allow(non_snake_case)]
#![allow(improper_ctypes)]
#![allow(clashing_extern_declarations)]

pub type SSDTEntry = *const ();

/// napi.h `struct W32K_SERVICE_TABLE`: NT reads the failure bytes at Base + Limit.
#[repr(C)]
pub struct W32K_SERVICE_TABLE<const N: usize> {
    pub Base: [SSDTEntry; N],
    pub FailureValue: [i8; N],
}

#[cfg(target_pointer_width = "32")]
mod tables {
    use super::*;

    pub const W32K_SYSCALL_COUNT_32: usize = 740;

    extern "system" {
        fn NtGdiAbortDoc(_: usize);
        fn NtGdiAbortPath(_: usize);
        fn NtGdiAddFontResourceW(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiAddRemoteFontToDC(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiAddFontMemResourceEx(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiRemoveMergeFont(_: usize, _: usize);
        fn NtGdiAddRemoteMMInstanceToDC(_: usize, _: usize, _: usize);
        fn NtGdiAlphaBlend(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiAngleArc(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiAnyLinkedFonts();
        fn NtGdiFontIsLinked(_: usize);
        fn NtGdiArcInternal(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiBeginPath(_: usize);
        fn NtGdiBitBlt(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiCancelDC(_: usize);
        fn NtGdiCheckBitmapBits(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiCloseFigure(_: usize);
        fn NtGdiClearBitmapAttributes(_: usize, _: usize);
        fn NtGdiClearBrushAttributes(_: usize, _: usize);
        fn NtGdiColorCorrectPalette(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiCombineRgn(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiCombineTransform(_: usize, _: usize, _: usize);
        fn NtGdiComputeXformCoefficients(_: usize);
        fn NtGdiConsoleTextOut(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiConvertMetafileRect(_: usize, _: usize);
        fn NtGdiCreateBitmap(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiCreateClientObj(_: usize);
        fn NtGdiCreateColorSpace(_: usize);
        fn NtGdiCreateColorTransform(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiCreateCompatibleBitmap(_: usize, _: usize, _: usize);
        fn NtGdiCreateCompatibleDC(_: usize);
        fn NtGdiCreateDIBBrush(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiCreateDIBitmapInternal(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiCreateDIBSection(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiCreateEllipticRgn(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiCreateHalftonePalette(_: usize);
        fn NtGdiCreateHatchBrushInternal(_: usize, _: usize, _: usize);
        fn NtGdiCreateMetafileDC(_: usize);
        fn NtGdiCreatePaletteInternal(_: usize, _: usize);
        fn NtGdiCreatePatternBrushInternal(_: usize, _: usize, _: usize);
        fn NtGdiCreatePen(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiCreateRectRgn(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiCreateRoundRectRgn(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiCreateServerMetaFile(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiCreateSolidBrush(_: usize, _: usize);
        fn NtGdiD3dContextCreate(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiD3dContextDestroy(_: usize);
        fn NtGdiD3dContextDestroyAll(_: usize);
        fn NtGdiD3dValidateTextureStageState(_: usize);
        fn NtGdiD3dDrawPrimitives2(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiDdGetDriverState(_: usize);
        fn NtGdiDdAddAttachedSurface(_: usize, _: usize, _: usize);
        fn NtGdiDdAlphaBlt(_: usize, _: usize, _: usize);
        fn NtGdiDdAttachSurface(_: usize, _: usize);
        fn NtGdiDdBeginMoCompFrame(_: usize, _: usize);
        fn NtGdiDdBlt(_: usize, _: usize, _: usize);
        fn NtGdiDdCanCreateSurface(_: usize, _: usize);
        fn NtGdiDdCanCreateD3DBuffer(_: usize, _: usize);
        fn NtGdiDdColorControl(_: usize, _: usize);
        fn NtGdiDdCreateDirectDrawObject(_: usize);
        fn NtGdiDdCreateSurface(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiDdCreateD3DBuffer(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiDdCreateMoComp(_: usize, _: usize);
        fn NtGdiDdCreateSurfaceObject(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiDdDeleteDirectDrawObject(_: usize);
        fn NtGdiDdDeleteSurfaceObject(_: usize);
        fn NtGdiDdDestroyMoComp(_: usize, _: usize);
        fn NtGdiDdDestroySurface(_: usize, _: usize);
        fn NtGdiDdDestroyD3DBuffer(_: usize);
        fn NtGdiDdEndMoCompFrame(_: usize, _: usize);
        fn NtGdiDdFlip(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiDdFlipToGDISurface(_: usize, _: usize);
        fn NtGdiDdGetAvailDriverMemory(_: usize, _: usize);
        fn NtGdiDdGetBltStatus(_: usize, _: usize);
        fn NtGdiDdGetDC(_: usize, _: usize);
        fn NtGdiDdGetDriverInfo(_: usize, _: usize);
        fn NtGdiDdGetDxHandle(_: usize, _: usize, _: usize);
        fn NtGdiDdGetFlipStatus(_: usize, _: usize);
        fn NtGdiDdGetInternalMoCompInfo(_: usize, _: usize);
        fn NtGdiDdGetMoCompBuffInfo(_: usize, _: usize);
        fn NtGdiDdGetMoCompGuids(_: usize, _: usize);
        fn NtGdiDdGetMoCompFormats(_: usize, _: usize);
        fn NtGdiDdGetScanLine(_: usize, _: usize);
        fn NtGdiDdLock(_: usize, _: usize, _: usize);
        fn NtGdiDdLockD3D(_: usize, _: usize);
        fn NtGdiDdQueryDirectDrawObject(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiDdQueryMoCompStatus(_: usize, _: usize);
        fn NtGdiDdReenableDirectDrawObject(_: usize, _: usize);
        fn NtGdiDdReleaseDC(_: usize);
        fn NtGdiDdRenderMoComp(_: usize, _: usize);
        fn NtGdiDdResetVisrgn(_: usize, _: usize);
        fn NtGdiDdSetColorKey(_: usize, _: usize);
        fn NtGdiDdSetExclusiveMode(_: usize, _: usize);
        fn NtGdiDdSetGammaRamp(_: usize, _: usize, _: usize);
        fn NtGdiDdCreateSurfaceEx(_: usize, _: usize, _: usize);
        fn NtGdiDdSetOverlayPosition(_: usize, _: usize, _: usize);
        fn NtGdiDdUnattachSurface(_: usize, _: usize);
        fn NtGdiDdUnlock(_: usize, _: usize);
        fn NtGdiDdUnlockD3D(_: usize, _: usize);
        fn NtGdiDdUpdateOverlay(_: usize, _: usize, _: usize);
        fn NtGdiDdWaitForVerticalBlank(_: usize, _: usize);
        fn NtGdiDvpCanCreateVideoPort(_: usize, _: usize);
        fn NtGdiDvpColorControl(_: usize, _: usize);
        fn NtGdiDvpCreateVideoPort(_: usize, _: usize);
        fn NtGdiDvpDestroyVideoPort(_: usize, _: usize);
        fn NtGdiDvpFlipVideoPort(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiDvpGetVideoPortBandwidth(_: usize, _: usize);
        fn NtGdiDvpGetVideoPortField(_: usize, _: usize);
        fn NtGdiDvpGetVideoPortFlipStatus(_: usize, _: usize);
        fn NtGdiDvpGetVideoPortInputFormats(_: usize, _: usize);
        fn NtGdiDvpGetVideoPortLine(_: usize, _: usize);
        fn NtGdiDvpGetVideoPortOutputFormats(_: usize, _: usize);
        fn NtGdiDvpGetVideoPortConnectInfo(_: usize, _: usize);
        fn NtGdiDvpGetVideoSignalStatus(_: usize, _: usize);
        fn NtGdiDvpUpdateVideoPort(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiDvpWaitForVideoPortSync(_: usize, _: usize);
        fn NtGdiDvpAcquireNotification(_: usize, _: usize, _: usize);
        fn NtGdiDvpReleaseNotification(_: usize, _: usize);
        fn NtGdiDxgGenericThunk(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiDeleteClientObj(_: usize);
        fn NtGdiDeleteColorSpace(_: usize);
        fn NtGdiDeleteColorTransform(_: usize, _: usize);
        fn NtGdiDeleteObjectApp(_: usize);
        fn NtGdiDescribePixelFormat(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetPerBandInfo(_: usize, _: usize);
        fn NtGdiDoBanding(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiDoPalette(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiDrawEscape(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiEllipse(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiEnableEudc(_: usize);
        fn NtGdiEndDoc(_: usize);
        fn NtGdiEndPage(_: usize);
        fn NtGdiEndPath(_: usize);
        fn NtGdiEnumFontChunk(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiEnumFontClose(_: usize);
        fn NtGdiEnumFontOpen(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiEnumObjects(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiEqualRgn(_: usize, _: usize);
        fn NtGdiEudcLoadUnloadLink(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiExcludeClipRect(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiExtCreatePen(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiExtCreateRegion(_: usize, _: usize, _: usize);
        fn NtGdiExtEscape(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiExtFloodFill(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiExtGetObjectW(_: usize, _: usize, _: usize);
        fn NtGdiExtSelectClipRgn(_: usize, _: usize, _: usize);
        fn NtGdiExtTextOutW(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiFillPath(_: usize);
        fn NtGdiFillRgn(_: usize, _: usize, _: usize);
        fn NtGdiFlattenPath(_: usize);
        fn NtGdiFlush();
        fn NtGdiForceUFIMapping(_: usize, _: usize);
        fn NtGdiFrameRgn(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiFullscreenControl(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetAndSetDCDword(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetAppClipBox(_: usize, _: usize);
        fn NtGdiGetBitmapBits(_: usize, _: usize, _: usize);
        fn NtGdiGetBitmapDimension(_: usize, _: usize);
        fn NtGdiGetBoundsRect(_: usize, _: usize, _: usize);
        fn NtGdiGetCharABCWidthsW(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetCharacterPlacementW(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetCharSet(_: usize);
        fn NtGdiGetCharWidthW(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetCharWidthInfo(_: usize, _: usize);
        fn NtGdiGetColorAdjustment(_: usize, _: usize);
        fn NtGdiGetColorSpaceforBitmap(_: usize);
        fn NtGdiGetDCDword(_: usize, _: usize, _: usize);
        fn NtGdiGetDCforBitmap(_: usize);
        fn NtGdiGetDCObject(_: usize, _: usize);
        fn NtGdiGetDCPoint(_: usize, _: usize, _: usize);
        fn NtGdiGetDeviceCaps(_: usize, _: usize);
        fn NtGdiGetDeviceGammaRamp(_: usize, _: usize);
        fn NtGdiGetDeviceCapsAll(_: usize, _: usize);
        fn NtGdiGetDIBitsInternal(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetETM(_: usize, _: usize);
        fn NtGdiGetEudcTimeStampEx(_: usize, _: usize, _: usize);
        fn NtGdiGetFontData(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetFontResourceInfoInternalW(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetGlyphIndicesW(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetGlyphIndicesWInternal(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetGlyphOutline(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetKerningPairs(_: usize, _: usize, _: usize);
        fn NtGdiGetLinkedUFIs(_: usize, _: usize, _: usize);
        fn NtGdiGetMiterLimit(_: usize, _: usize);
        fn NtGdiGetMonitorID(_: usize, _: usize, _: usize);
        fn NtGdiGetNearestColor(_: usize, _: usize);
        fn NtGdiGetNearestPaletteIndex(_: usize, _: usize);
        fn NtGdiGetObjectBitmapHandle(_: usize, _: usize);
        fn NtGdiGetOutlineTextMetricsInternalW(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetPath(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetPixel(_: usize, _: usize, _: usize);
        fn NtGdiGetRandomRgn(_: usize, _: usize, _: usize);
        fn NtGdiGetRasterizerCaps(_: usize, _: usize);
        fn NtGdiGetRealizationInfo(_: usize, _: usize, _: usize);
        fn NtGdiGetRegionData(_: usize, _: usize, _: usize);
        fn NtGdiGetRgnBox(_: usize, _: usize);
        fn NtGdiGetServerMetaFileBits(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetSpoolMessage(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetStats(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetStockObject(_: usize);
        fn NtGdiGetStringBitmapW(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetSystemPaletteUse(_: usize);
        fn NtGdiGetTextCharsetInfo(_: usize, _: usize, _: usize);
        fn NtGdiGetTextExtent(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetTextExtentExW(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetTextFaceW(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetTextMetricsW(_: usize, _: usize, _: usize);
        fn NtGdiGetTransform(_: usize, _: usize, _: usize);
        fn NtGdiGetUFI(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetEmbUFI(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetUFIPathname(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetEmbedFonts();
        fn NtGdiChangeGhostFont(_: usize, _: usize);
        fn NtGdiAddEmbFontToDC(_: usize, _: usize);
        fn NtGdiGetFontUnicodeRanges(_: usize, _: usize);
        fn NtGdiGetWidthTable(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGradientFill(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiHfontCreate(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiIcmBrushInfo(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiInit();
        fn NtGdiInitSpool();
        fn NtGdiIntersectClipRect(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiInvertRgn(_: usize, _: usize);
        fn NtGdiLineTo(_: usize, _: usize, _: usize);
        fn NtGdiMakeFontDir(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiMakeInfoDC(_: usize, _: usize);
        fn NtGdiMaskBlt(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiModifyWorldTransform(_: usize, _: usize, _: usize);
        fn NtGdiMonoBitmap(_: usize);
        fn NtGdiMoveTo(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiOffsetClipRgn(_: usize, _: usize, _: usize);
        fn NtGdiOffsetRgn(_: usize, _: usize, _: usize);
        fn NtGdiOpenDCW(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiPatBlt(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiPolyPatBlt(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiPathToRegion(_: usize);
        fn NtGdiPlgBlt(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiPolyDraw(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiPolyPolyDraw(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiPolyTextOutW(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiPtInRegion(_: usize, _: usize, _: usize);
        fn NtGdiPtVisible(_: usize, _: usize, _: usize);
        fn NtGdiQueryFonts(_: usize, _: usize, _: usize);
        fn NtGdiQueryFontAssocInfo(_: usize);
        fn NtGdiRectangle(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiRectInRegion(_: usize, _: usize);
        fn NtGdiRectVisible(_: usize, _: usize);
        fn NtGdiRemoveFontResourceW(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiRemoveFontMemResourceEx(_: usize);
        fn NtGdiResetDC(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiResizePalette(_: usize, _: usize);
        fn NtGdiRestoreDC(_: usize, _: usize);
        fn NtGdiRoundRect(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiSaveDC(_: usize);
        fn NtGdiScaleViewportExtEx(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiScaleWindowExtEx(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiSelectBitmap(_: usize, _: usize);
        fn NtGdiSelectBrush(_: usize, _: usize);
        fn NtGdiSelectClipPath(_: usize, _: usize);
        fn NtGdiSelectFont(_: usize, _: usize);
        fn NtGdiSelectPen(_: usize, _: usize);
        fn NtGdiSetBitmapAttributes(_: usize, _: usize);
        fn NtGdiSetBitmapBits(_: usize, _: usize, _: usize);
        fn NtGdiSetBitmapDimension(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiSetBoundsRect(_: usize, _: usize, _: usize);
        fn NtGdiSetBrushAttributes(_: usize, _: usize);
        fn NtGdiSetBrushOrg(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiSetColorAdjustment(_: usize, _: usize);
        fn NtGdiSetColorSpace(_: usize, _: usize);
        fn NtGdiSetDeviceGammaRamp(_: usize, _: usize);
        fn NtGdiSetDIBitsToDeviceInternal(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiSetFontEnumeration(_: usize);
        fn NtGdiSetFontXform(_: usize, _: usize, _: usize);
        fn NtGdiSetIcmMode(_: usize, _: usize, _: usize);
        fn NtGdiSetLinkedUFIs(_: usize, _: usize, _: usize);
        fn NtGdiSetMagicColors(_: usize, _: usize, _: usize);
        fn NtGdiSetMetaRgn(_: usize);
        fn NtGdiSetMiterLimit(_: usize, _: usize, _: usize);
        fn NtGdiGetDeviceWidth(_: usize);
        fn NtGdiMirrorWindowOrg(_: usize);
        fn NtGdiSetLayout(_: usize, _: usize, _: usize);
        fn NtGdiSetPixel(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiSetPixelFormat(_: usize, _: usize);
        fn NtGdiSetRectRgn(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiSetSystemPaletteUse(_: usize, _: usize);
        fn NtGdiSetTextJustification(_: usize, _: usize, _: usize);
        fn NtGdiSetupPublicCFONT(_: usize, _: usize, _: usize);
        fn NtGdiSetVirtualResolution(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiSetSizeDevice(_: usize, _: usize, _: usize);
        fn NtGdiStartDoc(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiStartPage(_: usize);
        fn NtGdiStretchBlt(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiStretchDIBitsInternal(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiStrokeAndFillPath(_: usize);
        fn NtGdiStrokePath(_: usize);
        fn NtGdiSwapBuffers(_: usize);
        fn NtGdiTransformPoints(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiTransparentBlt(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiUnloadPrinterDriver(_: usize, _: usize);
        fn NtGdiUnmapMemFont(_: usize);
        fn NtGdiUnrealizeObject(_: usize);
        fn NtGdiUpdateColors(_: usize);
        fn NtGdiWidenPath(_: usize);
        fn NtUserActivateKeyboardLayout(_: usize, _: usize);
        fn NtUserAlterWindowStyle(_: usize, _: usize, _: usize);
        fn NtUserAssociateInputContext(_: usize, _: usize, _: usize);
        fn NtUserAttachThreadInput(_: usize, _: usize, _: usize);
        fn NtUserBeginPaint(_: usize, _: usize);
        fn NtUserBitBltSysBmp(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserBlockInput(_: usize);
        fn NtUserBuildHimcList(_: usize, _: usize, _: usize, _: usize);
        fn NtUserBuildHwndList(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserBuildNameList(_: usize, _: usize, _: usize, _: usize);
        fn NtUserBuildPropList(_: usize, _: usize, _: usize, _: usize);
        fn NtUserCallHwnd(_: usize, _: usize);
        fn NtUserCallHwndLock(_: usize, _: usize);
        fn NtUserCallHwndOpt(_: usize, _: usize);
        fn NtUserCallHwndParam(_: usize, _: usize, _: usize);
        fn NtUserCallHwndParamLock(_: usize, _: usize, _: usize);
        fn NtUserCallMsgFilter(_: usize, _: usize);
        fn NtUserCallNextHookEx(_: usize, _: usize, _: usize, _: usize);
        fn NtUserCallNoParam(_: usize);
        fn NtUserCallOneParam(_: usize, _: usize);
        fn NtUserCallTwoParam(_: usize, _: usize, _: usize);
        fn NtUserChangeClipboardChain(_: usize, _: usize);
        fn NtUserChangeDisplaySettings(_: usize, _: usize, _: usize, _: usize);
        fn NtUserCheckImeHotKey(_: usize, _: usize);
        fn NtUserCheckMenuItem(_: usize, _: usize, _: usize);
        fn NtUserChildWindowFromPointEx(_: usize, _: usize, _: usize, _: usize);
        fn NtUserClipCursor(_: usize);
        fn NtUserCloseClipboard();
        fn NtUserCloseDesktop(_: usize);
        fn NtUserCloseWindowStation(_: usize);
        fn NtUserConsoleControl(_: usize, _: usize, _: usize);
        fn NtUserConvertMemHandle(_: usize, _: usize);
        fn NtUserCopyAcceleratorTable(_: usize, _: usize, _: usize);
        fn NtUserCountClipboardFormats();
        fn NtUserCreateAcceleratorTable(_: usize, _: usize);
        fn NtUserCreateCaret(_: usize, _: usize, _: usize, _: usize);
        fn NtUserCreateDesktop(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserCreateInputContext(_: usize);
        fn NtUserCreateLocalMemHandle(_: usize, _: usize, _: usize, _: usize);
        fn NtUserCreateWindowEx(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserCreateWindowStation(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserDdeGetQualityOfService(_: usize, _: usize, _: usize);
        fn NtUserDdeInitialize(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserDdeSetQualityOfService(_: usize, _: usize, _: usize);
        fn NtUserDeferWindowPos(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserDefSetText(_: usize, _: usize);
        fn NtUserDeleteMenu(_: usize, _: usize, _: usize);
        fn NtUserDestroyAcceleratorTable(_: usize);
        fn NtUserDestroyCursor(_: usize, _: usize);
        fn NtUserDestroyInputContext(_: usize);
        fn NtUserDestroyMenu(_: usize);
        fn NtUserDestroyWindow(_: usize);
        fn NtUserDisableThreadIme(_: usize);
        fn NtUserDispatchMessage(_: usize);
        fn NtUserDragDetect(_: usize, _: usize, _: usize);
        fn NtUserDragObject(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserDrawAnimatedRects(_: usize, _: usize, _: usize, _: usize);
        fn NtUserDrawCaption(_: usize, _: usize, _: usize, _: usize);
        fn NtUserDrawCaptionTemp(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserDrawIconEx(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserDrawMenuBarTemp(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserEmptyClipboard();
        fn NtUserEnableMenuItem(_: usize, _: usize, _: usize);
        fn NtUserEnableScrollBar(_: usize, _: usize, _: usize);
        fn NtUserEndDeferWindowPosEx(_: usize, _: usize);
        fn NtUserEndMenu();
        fn NtUserEndPaint(_: usize, _: usize);
        fn NtUserEnumDisplayDevices(_: usize, _: usize, _: usize, _: usize);
        fn NtUserEnumDisplayMonitors(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserEnumDisplaySettings(_: usize, _: usize, _: usize, _: usize);
        fn NtUserEvent(_: usize);
        fn NtUserExcludeUpdateRgn(_: usize, _: usize);
        fn NtUserFillWindow(_: usize, _: usize, _: usize, _: usize);
        fn NtUserFindExistingCursorIcon(_: usize, _: usize, _: usize);
        fn NtUserFindWindowEx(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserFlashWindowEx(_: usize);
        fn NtUserGetAltTabInfo(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserGetAncestor(_: usize, _: usize);
        fn NtUserGetAppImeLevel(_: usize);
        fn NtUserGetAsyncKeyState(_: usize);
        fn NtUserGetAtomName(_: usize, _: usize);
        fn NtUserGetCaretBlinkTime();
        fn NtUserGetCaretPos(_: usize);
        fn NtUserGetClassInfo(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserGetClassName(_: usize, _: usize, _: usize);
        fn NtUserGetClipboardData(_: usize, _: usize);
        fn NtUserGetClipboardFormatName(_: usize, _: usize, _: usize);
        fn NtUserGetClipboardOwner();
        fn NtUserGetClipboardSequenceNumber();
        fn NtUserGetClipboardViewer();
        fn NtUserGetClipCursor(_: usize);
        fn NtUserGetComboBoxInfo(_: usize, _: usize);
        fn NtUserGetControlBrush(_: usize, _: usize, _: usize);
        fn NtUserGetControlColor(_: usize, _: usize, _: usize, _: usize);
        fn NtUserGetCPD(_: usize, _: usize, _: usize);
        fn NtUserGetCursorFrameInfo(_: usize, _: usize, _: usize, _: usize);
        fn NtUserGetCursorInfo(_: usize);
        fn NtUserGetDC(_: usize);
        fn NtUserGetDCEx(_: usize, _: usize, _: usize);
        fn NtUserGetDoubleClickTime();
        fn NtUserGetForegroundWindow();
        fn NtUserGetGuiResources(_: usize, _: usize);
        fn NtUserGetGUIThreadInfo(_: usize, _: usize);
        fn NtUserGetIconInfo(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserGetIconSize(_: usize, _: usize, _: usize, _: usize);
        fn NtUserGetImeHotKey(_: usize, _: usize, _: usize, _: usize);
        fn NtUserGetImeInfoEx(_: usize, _: usize);
        fn NtUserGetInternalWindowPos(_: usize, _: usize, _: usize);
        fn NtUserGetKeyboardLayoutList(_: usize, _: usize);
        fn NtUserGetKeyboardLayoutName(_: usize);
        fn NtUserGetKeyboardState(_: usize);
        fn NtUserGetKeyNameText(_: usize, _: usize, _: usize);
        fn NtUserGetKeyState(_: usize);
        fn NtUserGetListBoxInfo(_: usize);
        fn NtUserGetMenuBarInfo(_: usize, _: usize, _: usize, _: usize);
        fn NtUserGetMenuIndex(_: usize, _: usize);
        fn NtUserGetMenuItemRect(_: usize, _: usize, _: usize, _: usize);
        fn NtUserGetMessage(_: usize, _: usize, _: usize, _: usize);
        fn NtUserGetMouseMovePointsEx(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserGetObjectInformation(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserGetOpenClipboardWindow();
        fn NtUserGetPriorityClipboardFormat(_: usize, _: usize);
        fn NtUserGetProcessWindowStation();
        fn NtUserGetRawInputBuffer(_: usize, _: usize, _: usize);
        fn NtUserGetRawInputData(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserGetRawInputDeviceInfo(_: usize, _: usize, _: usize, _: usize);
        fn NtUserGetRawInputDeviceList(_: usize, _: usize, _: usize);
        fn NtUserGetRegisteredRawInputDevices(_: usize, _: usize, _: usize);
        fn NtUserGetScrollBarInfo(_: usize, _: usize, _: usize);
        fn NtUserGetSystemMenu(_: usize, _: usize);
        fn NtUserGetThreadDesktop(_: usize, _: usize);
        fn NtUserGetThreadState(_: usize);
        fn NtUserGetTitleBarInfo(_: usize, _: usize);
        fn NtUserGetUpdateRect(_: usize, _: usize, _: usize);
        fn NtUserGetUpdateRgn(_: usize, _: usize, _: usize);
        fn NtUserGetWindowDC(_: usize);
        fn NtUserGetWindowPlacement(_: usize, _: usize);
        fn NtUserGetWOWClass(_: usize, _: usize);
        fn NtUserHardErrorControl(_: usize, _: usize, _: usize);
        fn NtUserHideCaret(_: usize);
        fn NtUserHiliteMenuItem(_: usize, _: usize, _: usize, _: usize);
        fn NtUserImpersonateDdeClientWindow(_: usize, _: usize);
        fn NtUserInitialize(_: usize, _: usize, _: usize);
        fn NtUserInitializeClientPfnArrays(_: usize, _: usize, _: usize, _: usize);
        fn NtUserInitTask(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserInternalGetWindowText(_: usize, _: usize, _: usize);
        fn NtUserInvalidateRect(_: usize, _: usize, _: usize);
        fn NtUserInvalidateRgn(_: usize, _: usize, _: usize);
        fn NtUserIsClipboardFormatAvailable(_: usize);
        fn NtUserKillTimer(_: usize, _: usize);
        fn NtUserLoadKeyboardLayoutEx(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserLockWindowStation(_: usize);
        fn NtUserLockWindowUpdate(_: usize);
        fn NtUserLockWorkStation();
        fn NtUserMapVirtualKeyEx(_: usize, _: usize, _: usize, _: usize);
        fn NtUserMenuItemFromPoint(_: usize, _: usize, _: usize, _: usize);
        fn NtUserMessageCall(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserMinMaximize(_: usize, _: usize, _: usize);
        fn NtUserMNDragLeave();
        fn NtUserMNDragOver(_: usize, _: usize);
        fn NtUserModifyUserStartupInfoFlags(_: usize, _: usize);
        fn NtUserMoveWindow(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserNotifyIMEStatus(_: usize, _: usize, _: usize);
        fn NtUserNotifyProcessCreate(_: usize, _: usize, _: usize, _: usize);
        fn NtUserNotifyWinEvent(_: usize, _: usize, _: usize, _: usize);
        fn NtUserOpenClipboard(_: usize, _: usize);
        fn NtUserOpenDesktop(_: usize, _: usize, _: usize);
        fn NtUserOpenInputDesktop(_: usize, _: usize, _: usize);
        fn NtUserOpenWindowStation(_: usize, _: usize);
        fn NtUserPaintDesktop(_: usize);
        fn NtUserPeekMessage(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserPostMessage(_: usize, _: usize, _: usize, _: usize);
        fn NtUserPostThreadMessage(_: usize, _: usize, _: usize, _: usize);
        fn NtUserPrintWindow(_: usize, _: usize, _: usize);
        fn NtUserProcessConnect(_: usize, _: usize, _: usize);
        fn NtUserQueryInformationThread(_: usize, _: usize, _: usize, _: usize);
        fn NtUserQueryInputContext(_: usize, _: usize);
        fn NtUserQuerySendMessage(_: usize);
        fn NtUserQueryWindow(_: usize, _: usize);
        fn NtUserRealChildWindowFromPoint(_: usize, _: usize, _: usize);
        fn NtUserRealInternalGetMessage(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserRealWaitMessageEx(_: usize, _: usize);
        fn NtUserRedrawWindow(_: usize, _: usize, _: usize, _: usize);
        fn NtUserRegisterClassExWOW(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserRegisterUserApiHook(_: usize, _: usize, _: usize, _: usize);
        fn NtUserRegisterHotKey(_: usize, _: usize, _: usize, _: usize);
        fn NtUserRegisterRawInputDevices(_: usize, _: usize, _: usize);
        fn NtUserRegisterTasklist(_: usize);
        fn NtUserRegisterWindowMessage(_: usize);
        fn NtUserRemoveMenu(_: usize, _: usize, _: usize);
        fn NtUserRemoveProp(_: usize, _: usize);
        fn NtUserResolveDesktop(_: usize, _: usize, _: usize, _: usize);
        fn NtUserResolveDesktopForWOW(_: usize);
        fn NtUserSBGetParms(_: usize, _: usize, _: usize, _: usize);
        fn NtUserScrollDC(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserScrollWindowEx(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserSelectPalette(_: usize, _: usize, _: usize);
        fn NtUserSendInput(_: usize, _: usize, _: usize);
        fn NtUserSetActiveWindow(_: usize);
        fn NtUserSetAppImeLevel(_: usize, _: usize);
        fn NtUserSetCapture(_: usize);
        fn NtUserSetClassLong(_: usize, _: usize, _: usize, _: usize);
        fn NtUserSetClassWord(_: usize, _: usize, _: usize);
        fn NtUserSetClipboardData(_: usize, _: usize, _: usize);
        fn NtUserSetClipboardViewer(_: usize);
        fn NtUserSetConsoleReserveKeys(_: usize, _: usize);
        fn NtUserSetCursor(_: usize);
        fn NtUserSetCursorContents(_: usize, _: usize);
        fn NtUserSetCursorIconData(_: usize, _: usize, _: usize, _: usize);
        fn NtUserSetFocus(_: usize);
        fn NtUserSetImeHotKey(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserSetImeInfoEx(_: usize);
        fn NtUserSetImeOwnerWindow(_: usize, _: usize);
        fn NtUserSetInformationProcess(_: usize, _: usize, _: usize, _: usize);
        fn NtUserSetInformationThread(_: usize, _: usize, _: usize, _: usize);
        fn NtUserSetInternalWindowPos(_: usize, _: usize, _: usize, _: usize);
        fn NtUserSetKeyboardState(_: usize);
        fn NtUserSetLogonNotifyWindow(_: usize);
        fn NtUserSetMenu(_: usize, _: usize, _: usize);
        fn NtUserSetMenuContextHelpId(_: usize, _: usize);
        fn NtUserSetMenuDefaultItem(_: usize, _: usize, _: usize);
        fn NtUserSetMenuFlagRtoL(_: usize);
        fn NtUserSetObjectInformation(_: usize, _: usize, _: usize, _: usize);
        fn NtUserSetParent(_: usize, _: usize);
        fn NtUserSetProcessWindowStation(_: usize);
        fn NtUserSetProp(_: usize, _: usize, _: usize);
        fn NtUserSetScrollInfo(_: usize, _: usize, _: usize, _: usize);
        fn NtUserSetShellWindowEx(_: usize, _: usize);
        fn NtUserSetSysColors(_: usize, _: usize, _: usize, _: usize);
        fn NtUserSetSystemCursor(_: usize, _: usize);
        fn NtUserSetSystemMenu(_: usize, _: usize);
        fn NtUserSetSystemTimer(_: usize, _: usize, _: usize, _: usize);
        fn NtUserSetThreadDesktop(_: usize);
        fn NtUserSetThreadLayoutHandles(_: usize, _: usize);
        fn NtUserSetThreadState(_: usize, _: usize);
        fn NtUserSetTimer(_: usize, _: usize, _: usize, _: usize);
        fn NtUserSetWindowFNID(_: usize, _: usize);
        fn NtUserSetWindowLong(_: usize, _: usize, _: usize, _: usize);
        fn NtUserSetWindowPlacement(_: usize, _: usize);
        fn NtUserSetWindowPos(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserSetWindowRgn(_: usize, _: usize, _: usize);
        fn NtUserSetWindowsHookAW(_: usize, _: usize, _: usize);
        fn NtUserSetWindowsHookEx(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserSetWindowStationUser(_: usize, _: usize, _: usize, _: usize);
        fn NtUserSetWindowWord(_: usize, _: usize, _: usize);
        fn NtUserSetWinEventHook(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserShowCaret(_: usize);
        fn NtUserShowScrollBar(_: usize, _: usize, _: usize);
        fn NtUserShowWindow(_: usize, _: usize);
        fn NtUserShowWindowAsync(_: usize, _: usize);
        fn NtUserSoundSentry();
        fn NtUserSwitchDesktop(_: usize);
        fn NtUserSystemParametersInfo(_: usize, _: usize, _: usize, _: usize);
        fn NtUserTestForInteractiveUser(_: usize);
        fn NtUserThunkedMenuInfo(_: usize, _: usize);
        fn NtUserThunkedMenuItemInfo(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserToUnicodeEx(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserTrackMouseEvent(_: usize);
        fn NtUserTrackPopupMenuEx(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserCalcMenuBar(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserPaintMenuBar(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserTranslateAccelerator(_: usize, _: usize, _: usize);
        fn NtUserTranslateMessage(_: usize, _: usize);
        fn NtUserUnhookWindowsHookEx(_: usize);
        fn NtUserUnhookWinEvent(_: usize);
        fn NtUserUnloadKeyboardLayout(_: usize);
        fn NtUserUnlockWindowStation(_: usize);
        fn NtUserUnregisterClass(_: usize, _: usize, _: usize);
        fn NtUserUnregisterUserApiHook();
        fn NtUserUnregisterHotKey(_: usize, _: usize);
        fn NtUserUpdateInputContext(_: usize, _: usize, _: usize);
        fn NtUserUpdateInstance(_: usize, _: usize, _: usize);
        fn NtUserUpdateLayeredWindow(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserGetLayeredWindowAttributes(_: usize, _: usize, _: usize, _: usize);
        fn NtUserSetLayeredWindowAttributes(_: usize, _: usize, _: usize, _: usize);
        fn NtUserUpdatePerUserSystemParameters(_: usize, _: usize);
        fn NtUserUserHandleGrantAccess(_: usize, _: usize, _: usize);
        fn NtUserValidateHandleSecure(_: usize);
        fn NtUserValidateRect(_: usize, _: usize);
        fn NtUserValidateTimerCallback(_: usize);
        fn NtUserVkKeyScanEx(_: usize, _: usize, _: usize);
        fn NtUserWaitForInputIdle(_: usize, _: usize, _: usize);
        fn NtUserWaitForMsgAndEvent(_: usize);
        fn NtUserWaitMessage();
        fn NtUserWin32PoolAllocationStats(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserWindowFromPoint(_: usize, _: usize);
        fn NtUserYieldTask();
        fn NtUserRemoteConnect(_: usize, _: usize, _: usize);
        fn NtUserRemoteRedrawRectangle(_: usize, _: usize, _: usize, _: usize);
        fn NtUserRemoteRedrawScreen();
        fn NtUserRemoteStopScreenUpdates();
        fn NtUserCtxDisplayIOCtl(_: usize, _: usize, _: usize);
        fn NtGdiEngAssociateSurface(_: usize, _: usize, _: usize);
        fn NtGdiEngCreateBitmap(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiEngCreateDeviceSurface(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiEngCreateDeviceBitmap(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiEngCreatePalette(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiEngComputeGlyphSet(_: usize, _: usize, _: usize);
        fn NtGdiEngCopyBits(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiEngDeletePalette(_: usize);
        fn NtGdiEngDeleteSurface(_: usize);
        fn NtGdiEngEraseSurface(_: usize, _: usize, _: usize);
        fn NtGdiEngUnlockSurface(_: usize);
        fn NtGdiEngLockSurface(_: usize);
        fn NtGdiEngBitBlt(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiEngStretchBlt(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiEngPlgBlt(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiEngMarkBandingSurface(_: usize);
        fn NtGdiEngStrokePath(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiEngFillPath(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiEngStrokeAndFillPath(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiEngPaint(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiEngLineTo(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiEngAlphaBlend(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiEngGradientFill(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiEngTransparentBlt(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiEngTextOut(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiEngStretchBltROP(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiXLATEOBJ_cGetPalette(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiXLATEOBJ_iXlate(_: usize, _: usize);
        fn NtGdiXLATEOBJ_hGetColorTransform(_: usize);
        fn NtGdiCLIPOBJ_bEnum(_: usize, _: usize, _: usize);
        fn NtGdiCLIPOBJ_cEnumStart(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiCLIPOBJ_ppoGetPath(_: usize);
        fn NtGdiEngDeletePath(_: usize);
        fn NtGdiEngCreateClip();
        fn NtGdiEngDeleteClip(_: usize);
        fn NtGdiBRUSHOBJ_ulGetBrushColor(_: usize);
        fn NtGdiBRUSHOBJ_pvAllocRbrush(_: usize, _: usize);
        fn NtGdiBRUSHOBJ_pvGetRbrush(_: usize);
        fn NtGdiBRUSHOBJ_hGetColorTransform(_: usize);
        fn NtGdiXFORMOBJ_bApplyXform(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiXFORMOBJ_iGetXform(_: usize, _: usize);
        fn NtGdiFONTOBJ_vGetInfo(_: usize, _: usize, _: usize);
        fn NtGdiFONTOBJ_pxoGetXform(_: usize);
        fn NtGdiFONTOBJ_cGetGlyphs(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiFONTOBJ_pifi(_: usize);
        fn NtGdiFONTOBJ_pfdg(_: usize);
        fn NtGdiFONTOBJ_pQueryGlyphAttrs(_: usize, _: usize);
        fn NtGdiFONTOBJ_pvTrueTypeFontFile(_: usize, _: usize);
        fn NtGdiFONTOBJ_cGetAllGlyphHandles(_: usize, _: usize);
        fn NtGdiSTROBJ_bEnum(_: usize, _: usize, _: usize);
        fn NtGdiSTROBJ_bEnumPositionsOnly(_: usize, _: usize, _: usize);
        fn NtGdiSTROBJ_bGetAdvanceWidths(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiSTROBJ_vEnumStart(_: usize);
        fn NtGdiSTROBJ_dwGetCodePage(_: usize);
        fn NtGdiPATHOBJ_vGetBounds(_: usize, _: usize);
        fn NtGdiPATHOBJ_bEnum(_: usize, _: usize);
        fn NtGdiPATHOBJ_vEnumStart(_: usize);
        fn NtGdiPATHOBJ_vEnumStartClipLines(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiPATHOBJ_bEnumClipLines(_: usize, _: usize, _: usize);
        fn NtGdiGetDhpdev(_: usize);
        fn NtGdiEngCheckAbort(_: usize);
        fn NtGdiHT_Get8BPPFormatPalette(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiHT_Get8BPPMaskPalette(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiUpdateTransform(_: usize);
        fn NtGdiSetPUMPDOBJ(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiBRUSHOBJ_DeleteRbrush(_: usize, _: usize);
        fn NtGdiUMPDEngFreeUserMem(_: usize);
        fn NtGdiDrawStream(_: usize, _: usize, _: usize);
        fn NtUserDbgWin32HeapFail(_: usize, _: usize);
        fn NtUserDbgWin32HeapStat(_: usize, _: usize);
        fn NtUserSetDbgTag(_: usize, _: usize);
        fn NtUserSetDbgTagCount(_: usize);
        fn NtUserSetRipFlags(_: usize);
        fn NtGdiMakeObjectXferable(_: usize, _: usize);
        fn NtDxEngGetRedirectionBitmap(_: usize);
        fn NtGdiSetViewportOrgEx(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiSetWindowOrgEx(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetFontFamilyInfo(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiOffsetViewportOrgEx(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiOffsetWindowOrgEx(_: usize, _: usize, _: usize, _: usize);
        fn NtUserGetMonitorInfo(_: usize, _: usize);
        fn NtUserMonitorFromPoint(_: usize, _: usize, _: usize);
        fn NtUserMonitorFromRect(_: usize, _: usize);
        fn NtUserMonitorFromWindow(_: usize, _: usize);
        fn NtUserSetScrollBarInfo(_: usize, _: usize, _: usize);
        fn NtGdiDdDDICreateDCFromMemory(_: usize);
        fn NtGdiDdDDIDestroyDCFromMemory(_: usize);
        fn NtGdiDdDDICheckExclusiveOwnership();
        fn NtGdiDdDDICreateAllocation(_: usize);
        fn NtGdiDdDDICheckMonitorPowerState(_: usize);
        fn NtGdiDdDDICheckOcclusion(_: usize);
        fn NtGdiDdDDICloseAdapter(_: usize);
        fn NtGdiDdDDICreateContext(_: usize);
        fn NtGdiDdDDICreateDevice(_: usize);
        fn NtGdiDdDDICreateOverlay(_: usize);
        fn NtGdiDdDDICreateSynchronizationObject(_: usize);
        fn NtGdiDdDDIWaitForVerticalBlankEvent(_: usize);
        fn NtGdiDdDDIWaitForIdle(_: usize);
        fn NtGdiDdDDIUpdateOverlay(_: usize);
        fn NtGdiDdDDIUnlock(_: usize);
        fn NtGdiDdDDIDestroyAllocation(_: usize);
        fn NtGdiDdDDIDestroyContext(_: usize);
        fn NtGdiDdDDIDestroyDevice(_: usize);
        fn NtGdiDdDDIDestroyOverlay(_: usize);
        fn NtGdiDdDDIDestroySynchronizationObject(_: usize);
        fn NtGdiDdDDIEscape(_: usize);
        fn NtGdiDdDDIFlipOverlay(_: usize);
        fn NtGdiDdDDIGetContextSchedulingPriority(_: usize);
        fn NtGdiDdDDIGetDeviceState(_: usize);
        fn NtGdiDdDDIGetDisplayModeList(_: usize);
        fn NtGdiDdDDIGetMultisampleMethodList(_: usize);
        fn NtGdiDdDDIGetPresentHistory(_: usize);
        fn NtGdiDdDDIGetProcessSchedulingPriorityClass(_: usize, _: usize);
        fn NtGdiDdDDIGetRuntimeData(_: usize);
        fn NtGdiDdDDIGetScanLine(_: usize);
        fn NtGdiDdDDIGetSharedPrimaryHandle(_: usize);
        fn NtGdiDdDDIInvalidateActiveVidPn(_: usize);
        fn NtGdiDdDDILock(_: usize);
        fn NtGdiDdDDIOpenAdapterFromDeviceName(_: usize);
        fn NtGdiDdDDIOpenAdapterFromGdiDisplayName(_: usize);
        fn NtGdiDdDDIOpenAdapterFromHdc(_: usize);
        fn NtGdiDdDDIOpenResource(_: usize);
        fn NtGdiDdDDIPollDisplayChildren(_: usize);
        fn NtGdiDdDDIPresent(_: usize);
        fn NtGdiDdDDIQueryAdapterInfo(_: usize);
        fn NtGdiDdDDIQueryAllocationResidency(_: usize);
        fn NtGdiDdDDIQueryResourceInfo(_: usize);
        fn NtGdiDdDDIQueryStatistics(_: usize);
        fn NtGdiDdDDIReleaseProcessVidPnSourceOwners(_: usize);
        fn NtGdiDdDDIRender(_: usize);
        fn NtGdiDdDDISetAllocationPriority(_: usize);
        fn NtGdiDdDDISetContextSchedulingPriority(_: usize);
        fn NtGdiDdDDISetDisplayMode(_: usize);
        fn NtGdiDdDDISetDisplayPrivateDriverFormat(_: usize);
        fn NtGdiDdDDISetGammaRamp(_: usize);
        fn NtGdiDdDDISetProcessSchedulingPriorityClass(_: usize, _: usize);
        fn NtGdiDdDDISetQueuedLimit(_: usize);
        fn NtGdiDdDDISetVidPnSourceOwner(_: usize);
        fn NtGdiDdDDISharedPrimaryLockNotification(_: usize);
        fn NtGdiDdDDISharedPrimaryUnLockNotification(_: usize);
        fn NtGdiDdDDISignalSynchronizationObject(_: usize);
        fn NtGdiDdDDIWaitForSynchronizationObject(_: usize);
        fn NtGdiGetFontFileData(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetFontFileInfo(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetFontRealizationInfo(_: usize, _: usize);
    }

    #[no_mangle]
    pub static mut Win32kSSPT: [u8; W32K_SYSCALL_COUNT_32] = [
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (12 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (10 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (11 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (8 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (8 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (11 * core::mem::size_of::<usize>()) as u8,
        (9 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (7 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (8 * core::mem::size_of::<usize>()) as u8,
        (8 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (11 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (7 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (7 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (11 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (8 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (9 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (9 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (7 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (8 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (7 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (8 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (7 * core::mem::size_of::<usize>()) as u8,
        (10 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (7 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (8 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (13 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (7 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (11 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (7 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (16 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (12 * core::mem::size_of::<usize>()) as u8,
        (16 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (11 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (8 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (7 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (15 * core::mem::size_of::<usize>()) as u8,
        (7 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (8 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (7 * core::mem::size_of::<usize>()) as u8,
        (11 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (12 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (7 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (7 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (7 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (7 * core::mem::size_of::<usize>()) as u8,
        (8 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (7 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (8 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (7 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (10 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (11 * core::mem::size_of::<usize>()) as u8,
        (11 * core::mem::size_of::<usize>()) as u8,
        (11 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (8 * core::mem::size_of::<usize>()) as u8,
        (7 * core::mem::size_of::<usize>()) as u8,
        (10 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (9 * core::mem::size_of::<usize>()) as u8,
        (7 * core::mem::size_of::<usize>()) as u8,
        (10 * core::mem::size_of::<usize>()) as u8,
        (8 * core::mem::size_of::<usize>()) as u8,
        (10 * core::mem::size_of::<usize>()) as u8,
        (13 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
    ];

    #[no_mangle]
    pub static mut Win32kServiceTable: W32K_SERVICE_TABLE<W32K_SYSCALL_COUNT_32> = W32K_SERVICE_TABLE {
        Base: [
            NtGdiAbortDoc as SSDTEntry,
            NtGdiAbortPath as SSDTEntry,
            NtGdiAddFontResourceW as SSDTEntry,
            NtGdiAddRemoteFontToDC as SSDTEntry,
            NtGdiAddFontMemResourceEx as SSDTEntry,
            NtGdiRemoveMergeFont as SSDTEntry,
            NtGdiAddRemoteMMInstanceToDC as SSDTEntry,
            NtGdiAlphaBlend as SSDTEntry,
            NtGdiAngleArc as SSDTEntry,
            NtGdiAnyLinkedFonts as SSDTEntry,
            NtGdiFontIsLinked as SSDTEntry,
            NtGdiArcInternal as SSDTEntry,
            NtGdiBeginPath as SSDTEntry,
            NtGdiBitBlt as SSDTEntry,
            NtGdiCancelDC as SSDTEntry,
            NtGdiCheckBitmapBits as SSDTEntry,
            NtGdiCloseFigure as SSDTEntry,
            NtGdiClearBitmapAttributes as SSDTEntry,
            NtGdiClearBrushAttributes as SSDTEntry,
            NtGdiColorCorrectPalette as SSDTEntry,
            NtGdiCombineRgn as SSDTEntry,
            NtGdiCombineTransform as SSDTEntry,
            NtGdiComputeXformCoefficients as SSDTEntry,
            NtGdiConsoleTextOut as SSDTEntry,
            NtGdiConvertMetafileRect as SSDTEntry,
            NtGdiCreateBitmap as SSDTEntry,
            NtGdiCreateClientObj as SSDTEntry,
            NtGdiCreateColorSpace as SSDTEntry,
            NtGdiCreateColorTransform as SSDTEntry,
            NtGdiCreateCompatibleBitmap as SSDTEntry,
            NtGdiCreateCompatibleDC as SSDTEntry,
            NtGdiCreateDIBBrush as SSDTEntry,
            NtGdiCreateDIBitmapInternal as SSDTEntry,
            NtGdiCreateDIBSection as SSDTEntry,
            NtGdiCreateEllipticRgn as SSDTEntry,
            NtGdiCreateHalftonePalette as SSDTEntry,
            NtGdiCreateHatchBrushInternal as SSDTEntry,
            NtGdiCreateMetafileDC as SSDTEntry,
            NtGdiCreatePaletteInternal as SSDTEntry,
            NtGdiCreatePatternBrushInternal as SSDTEntry,
            NtGdiCreatePen as SSDTEntry,
            NtGdiCreateRectRgn as SSDTEntry,
            NtGdiCreateRoundRectRgn as SSDTEntry,
            NtGdiCreateServerMetaFile as SSDTEntry,
            NtGdiCreateSolidBrush as SSDTEntry,
            NtGdiD3dContextCreate as SSDTEntry,
            NtGdiD3dContextDestroy as SSDTEntry,
            NtGdiD3dContextDestroyAll as SSDTEntry,
            NtGdiD3dValidateTextureStageState as SSDTEntry,
            NtGdiD3dDrawPrimitives2 as SSDTEntry,
            NtGdiDdGetDriverState as SSDTEntry,
            NtGdiDdAddAttachedSurface as SSDTEntry,
            NtGdiDdAlphaBlt as SSDTEntry,
            NtGdiDdAttachSurface as SSDTEntry,
            NtGdiDdBeginMoCompFrame as SSDTEntry,
            NtGdiDdBlt as SSDTEntry,
            NtGdiDdCanCreateSurface as SSDTEntry,
            NtGdiDdCanCreateD3DBuffer as SSDTEntry,
            NtGdiDdColorControl as SSDTEntry,
            NtGdiDdCreateDirectDrawObject as SSDTEntry,
            NtGdiDdCreateSurface as SSDTEntry,
            NtGdiDdCreateD3DBuffer as SSDTEntry,
            NtGdiDdCreateMoComp as SSDTEntry,
            NtGdiDdCreateSurfaceObject as SSDTEntry,
            NtGdiDdDeleteDirectDrawObject as SSDTEntry,
            NtGdiDdDeleteSurfaceObject as SSDTEntry,
            NtGdiDdDestroyMoComp as SSDTEntry,
            NtGdiDdDestroySurface as SSDTEntry,
            NtGdiDdDestroyD3DBuffer as SSDTEntry,
            NtGdiDdEndMoCompFrame as SSDTEntry,
            NtGdiDdFlip as SSDTEntry,
            NtGdiDdFlipToGDISurface as SSDTEntry,
            NtGdiDdGetAvailDriverMemory as SSDTEntry,
            NtGdiDdGetBltStatus as SSDTEntry,
            NtGdiDdGetDC as SSDTEntry,
            NtGdiDdGetDriverInfo as SSDTEntry,
            NtGdiDdGetDxHandle as SSDTEntry,
            NtGdiDdGetFlipStatus as SSDTEntry,
            NtGdiDdGetInternalMoCompInfo as SSDTEntry,
            NtGdiDdGetMoCompBuffInfo as SSDTEntry,
            NtGdiDdGetMoCompGuids as SSDTEntry,
            NtGdiDdGetMoCompFormats as SSDTEntry,
            NtGdiDdGetScanLine as SSDTEntry,
            NtGdiDdLock as SSDTEntry,
            NtGdiDdLockD3D as SSDTEntry,
            NtGdiDdQueryDirectDrawObject as SSDTEntry,
            NtGdiDdQueryMoCompStatus as SSDTEntry,
            NtGdiDdReenableDirectDrawObject as SSDTEntry,
            NtGdiDdReleaseDC as SSDTEntry,
            NtGdiDdRenderMoComp as SSDTEntry,
            NtGdiDdResetVisrgn as SSDTEntry,
            NtGdiDdSetColorKey as SSDTEntry,
            NtGdiDdSetExclusiveMode as SSDTEntry,
            NtGdiDdSetGammaRamp as SSDTEntry,
            NtGdiDdCreateSurfaceEx as SSDTEntry,
            NtGdiDdSetOverlayPosition as SSDTEntry,
            NtGdiDdUnattachSurface as SSDTEntry,
            NtGdiDdUnlock as SSDTEntry,
            NtGdiDdUnlockD3D as SSDTEntry,
            NtGdiDdUpdateOverlay as SSDTEntry,
            NtGdiDdWaitForVerticalBlank as SSDTEntry,
            NtGdiDvpCanCreateVideoPort as SSDTEntry,
            NtGdiDvpColorControl as SSDTEntry,
            NtGdiDvpCreateVideoPort as SSDTEntry,
            NtGdiDvpDestroyVideoPort as SSDTEntry,
            NtGdiDvpFlipVideoPort as SSDTEntry,
            NtGdiDvpGetVideoPortBandwidth as SSDTEntry,
            NtGdiDvpGetVideoPortField as SSDTEntry,
            NtGdiDvpGetVideoPortFlipStatus as SSDTEntry,
            NtGdiDvpGetVideoPortInputFormats as SSDTEntry,
            NtGdiDvpGetVideoPortLine as SSDTEntry,
            NtGdiDvpGetVideoPortOutputFormats as SSDTEntry,
            NtGdiDvpGetVideoPortConnectInfo as SSDTEntry,
            NtGdiDvpGetVideoSignalStatus as SSDTEntry,
            NtGdiDvpUpdateVideoPort as SSDTEntry,
            NtGdiDvpWaitForVideoPortSync as SSDTEntry,
            NtGdiDvpAcquireNotification as SSDTEntry,
            NtGdiDvpReleaseNotification as SSDTEntry,
            NtGdiDxgGenericThunk as SSDTEntry,
            NtGdiDeleteClientObj as SSDTEntry,
            NtGdiDeleteColorSpace as SSDTEntry,
            NtGdiDeleteColorTransform as SSDTEntry,
            NtGdiDeleteObjectApp as SSDTEntry,
            NtGdiDescribePixelFormat as SSDTEntry,
            NtGdiGetPerBandInfo as SSDTEntry,
            NtGdiDoBanding as SSDTEntry,
            NtGdiDoPalette as SSDTEntry,
            NtGdiDrawEscape as SSDTEntry,
            NtGdiEllipse as SSDTEntry,
            NtGdiEnableEudc as SSDTEntry,
            NtGdiEndDoc as SSDTEntry,
            NtGdiEndPage as SSDTEntry,
            NtGdiEndPath as SSDTEntry,
            NtGdiEnumFontChunk as SSDTEntry,
            NtGdiEnumFontClose as SSDTEntry,
            NtGdiEnumFontOpen as SSDTEntry,
            NtGdiEnumObjects as SSDTEntry,
            NtGdiEqualRgn as SSDTEntry,
            NtGdiEudcLoadUnloadLink as SSDTEntry,
            NtGdiExcludeClipRect as SSDTEntry,
            NtGdiExtCreatePen as SSDTEntry,
            NtGdiExtCreateRegion as SSDTEntry,
            NtGdiExtEscape as SSDTEntry,
            NtGdiExtFloodFill as SSDTEntry,
            NtGdiExtGetObjectW as SSDTEntry,
            NtGdiExtSelectClipRgn as SSDTEntry,
            NtGdiExtTextOutW as SSDTEntry,
            NtGdiFillPath as SSDTEntry,
            NtGdiFillRgn as SSDTEntry,
            NtGdiFlattenPath as SSDTEntry,
            NtGdiFlush as SSDTEntry,
            NtGdiForceUFIMapping as SSDTEntry,
            NtGdiFrameRgn as SSDTEntry,
            NtGdiFullscreenControl as SSDTEntry,
            NtGdiGetAndSetDCDword as SSDTEntry,
            NtGdiGetAppClipBox as SSDTEntry,
            NtGdiGetBitmapBits as SSDTEntry,
            NtGdiGetBitmapDimension as SSDTEntry,
            NtGdiGetBoundsRect as SSDTEntry,
            NtGdiGetCharABCWidthsW as SSDTEntry,
            NtGdiGetCharacterPlacementW as SSDTEntry,
            NtGdiGetCharSet as SSDTEntry,
            NtGdiGetCharWidthW as SSDTEntry,
            NtGdiGetCharWidthInfo as SSDTEntry,
            NtGdiGetColorAdjustment as SSDTEntry,
            NtGdiGetColorSpaceforBitmap as SSDTEntry,
            NtGdiGetDCDword as SSDTEntry,
            NtGdiGetDCforBitmap as SSDTEntry,
            NtGdiGetDCObject as SSDTEntry,
            NtGdiGetDCPoint as SSDTEntry,
            NtGdiGetDeviceCaps as SSDTEntry,
            NtGdiGetDeviceGammaRamp as SSDTEntry,
            NtGdiGetDeviceCapsAll as SSDTEntry,
            NtGdiGetDIBitsInternal as SSDTEntry,
            NtGdiGetETM as SSDTEntry,
            NtGdiGetEudcTimeStampEx as SSDTEntry,
            NtGdiGetFontData as SSDTEntry,
            NtGdiGetFontResourceInfoInternalW as SSDTEntry,
            NtGdiGetGlyphIndicesW as SSDTEntry,
            NtGdiGetGlyphIndicesWInternal as SSDTEntry,
            NtGdiGetGlyphOutline as SSDTEntry,
            NtGdiGetKerningPairs as SSDTEntry,
            NtGdiGetLinkedUFIs as SSDTEntry,
            NtGdiGetMiterLimit as SSDTEntry,
            NtGdiGetMonitorID as SSDTEntry,
            NtGdiGetNearestColor as SSDTEntry,
            NtGdiGetNearestPaletteIndex as SSDTEntry,
            NtGdiGetObjectBitmapHandle as SSDTEntry,
            NtGdiGetOutlineTextMetricsInternalW as SSDTEntry,
            NtGdiGetPath as SSDTEntry,
            NtGdiGetPixel as SSDTEntry,
            NtGdiGetRandomRgn as SSDTEntry,
            NtGdiGetRasterizerCaps as SSDTEntry,
            NtGdiGetRealizationInfo as SSDTEntry,
            NtGdiGetRegionData as SSDTEntry,
            NtGdiGetRgnBox as SSDTEntry,
            NtGdiGetServerMetaFileBits as SSDTEntry,
            NtGdiGetSpoolMessage as SSDTEntry,
            NtGdiGetStats as SSDTEntry,
            NtGdiGetStockObject as SSDTEntry,
            NtGdiGetStringBitmapW as SSDTEntry,
            NtGdiGetSystemPaletteUse as SSDTEntry,
            NtGdiGetTextCharsetInfo as SSDTEntry,
            NtGdiGetTextExtent as SSDTEntry,
            NtGdiGetTextExtentExW as SSDTEntry,
            NtGdiGetTextFaceW as SSDTEntry,
            NtGdiGetTextMetricsW as SSDTEntry,
            NtGdiGetTransform as SSDTEntry,
            NtGdiGetUFI as SSDTEntry,
            NtGdiGetEmbUFI as SSDTEntry,
            NtGdiGetUFIPathname as SSDTEntry,
            NtGdiGetEmbedFonts as SSDTEntry,
            NtGdiChangeGhostFont as SSDTEntry,
            NtGdiAddEmbFontToDC as SSDTEntry,
            NtGdiGetFontUnicodeRanges as SSDTEntry,
            NtGdiGetWidthTable as SSDTEntry,
            NtGdiGradientFill as SSDTEntry,
            NtGdiHfontCreate as SSDTEntry,
            NtGdiIcmBrushInfo as SSDTEntry,
            NtGdiInit as SSDTEntry,
            NtGdiInitSpool as SSDTEntry,
            NtGdiIntersectClipRect as SSDTEntry,
            NtGdiInvertRgn as SSDTEntry,
            NtGdiLineTo as SSDTEntry,
            NtGdiMakeFontDir as SSDTEntry,
            NtGdiMakeInfoDC as SSDTEntry,
            NtGdiMaskBlt as SSDTEntry,
            NtGdiModifyWorldTransform as SSDTEntry,
            NtGdiMonoBitmap as SSDTEntry,
            NtGdiMoveTo as SSDTEntry,
            NtGdiOffsetClipRgn as SSDTEntry,
            NtGdiOffsetRgn as SSDTEntry,
            NtGdiOpenDCW as SSDTEntry,
            NtGdiPatBlt as SSDTEntry,
            NtGdiPolyPatBlt as SSDTEntry,
            NtGdiPathToRegion as SSDTEntry,
            NtGdiPlgBlt as SSDTEntry,
            NtGdiPolyDraw as SSDTEntry,
            NtGdiPolyPolyDraw as SSDTEntry,
            NtGdiPolyTextOutW as SSDTEntry,
            NtGdiPtInRegion as SSDTEntry,
            NtGdiPtVisible as SSDTEntry,
            NtGdiQueryFonts as SSDTEntry,
            NtGdiQueryFontAssocInfo as SSDTEntry,
            NtGdiRectangle as SSDTEntry,
            NtGdiRectInRegion as SSDTEntry,
            NtGdiRectVisible as SSDTEntry,
            NtGdiRemoveFontResourceW as SSDTEntry,
            NtGdiRemoveFontMemResourceEx as SSDTEntry,
            NtGdiResetDC as SSDTEntry,
            NtGdiResizePalette as SSDTEntry,
            NtGdiRestoreDC as SSDTEntry,
            NtGdiRoundRect as SSDTEntry,
            NtGdiSaveDC as SSDTEntry,
            NtGdiScaleViewportExtEx as SSDTEntry,
            NtGdiScaleWindowExtEx as SSDTEntry,
            NtGdiSelectBitmap as SSDTEntry,
            NtGdiSelectBrush as SSDTEntry,
            NtGdiSelectClipPath as SSDTEntry,
            NtGdiSelectFont as SSDTEntry,
            NtGdiSelectPen as SSDTEntry,
            NtGdiSetBitmapAttributes as SSDTEntry,
            NtGdiSetBitmapBits as SSDTEntry,
            NtGdiSetBitmapDimension as SSDTEntry,
            NtGdiSetBoundsRect as SSDTEntry,
            NtGdiSetBrushAttributes as SSDTEntry,
            NtGdiSetBrushOrg as SSDTEntry,
            NtGdiSetColorAdjustment as SSDTEntry,
            NtGdiSetColorSpace as SSDTEntry,
            NtGdiSetDeviceGammaRamp as SSDTEntry,
            NtGdiSetDIBitsToDeviceInternal as SSDTEntry,
            NtGdiSetFontEnumeration as SSDTEntry,
            NtGdiSetFontXform as SSDTEntry,
            NtGdiSetIcmMode as SSDTEntry,
            NtGdiSetLinkedUFIs as SSDTEntry,
            NtGdiSetMagicColors as SSDTEntry,
            NtGdiSetMetaRgn as SSDTEntry,
            NtGdiSetMiterLimit as SSDTEntry,
            NtGdiGetDeviceWidth as SSDTEntry,
            NtGdiMirrorWindowOrg as SSDTEntry,
            NtGdiSetLayout as SSDTEntry,
            NtGdiSetPixel as SSDTEntry,
            NtGdiSetPixelFormat as SSDTEntry,
            NtGdiSetRectRgn as SSDTEntry,
            NtGdiSetSystemPaletteUse as SSDTEntry,
            NtGdiSetTextJustification as SSDTEntry,
            NtGdiSetupPublicCFONT as SSDTEntry,
            NtGdiSetVirtualResolution as SSDTEntry,
            NtGdiSetSizeDevice as SSDTEntry,
            NtGdiStartDoc as SSDTEntry,
            NtGdiStartPage as SSDTEntry,
            NtGdiStretchBlt as SSDTEntry,
            NtGdiStretchDIBitsInternal as SSDTEntry,
            NtGdiStrokeAndFillPath as SSDTEntry,
            NtGdiStrokePath as SSDTEntry,
            NtGdiSwapBuffers as SSDTEntry,
            NtGdiTransformPoints as SSDTEntry,
            NtGdiTransparentBlt as SSDTEntry,
            NtGdiUnloadPrinterDriver as SSDTEntry,
            NtGdiUnmapMemFont as SSDTEntry,
            NtGdiUnrealizeObject as SSDTEntry,
            NtGdiUpdateColors as SSDTEntry,
            NtGdiWidenPath as SSDTEntry,
            NtUserActivateKeyboardLayout as SSDTEntry,
            NtUserAlterWindowStyle as SSDTEntry,
            NtUserAssociateInputContext as SSDTEntry,
            NtUserAttachThreadInput as SSDTEntry,
            NtUserBeginPaint as SSDTEntry,
            NtUserBitBltSysBmp as SSDTEntry,
            NtUserBlockInput as SSDTEntry,
            NtUserBuildHimcList as SSDTEntry,
            NtUserBuildHwndList as SSDTEntry,
            NtUserBuildNameList as SSDTEntry,
            NtUserBuildPropList as SSDTEntry,
            NtUserCallHwnd as SSDTEntry,
            NtUserCallHwndLock as SSDTEntry,
            NtUserCallHwndOpt as SSDTEntry,
            NtUserCallHwndParam as SSDTEntry,
            NtUserCallHwndParamLock as SSDTEntry,
            NtUserCallMsgFilter as SSDTEntry,
            NtUserCallNextHookEx as SSDTEntry,
            NtUserCallNoParam as SSDTEntry,
            NtUserCallOneParam as SSDTEntry,
            NtUserCallTwoParam as SSDTEntry,
            NtUserChangeClipboardChain as SSDTEntry,
            NtUserChangeDisplaySettings as SSDTEntry,
            NtUserCheckImeHotKey as SSDTEntry,
            NtUserCheckMenuItem as SSDTEntry,
            NtUserChildWindowFromPointEx as SSDTEntry,
            NtUserClipCursor as SSDTEntry,
            NtUserCloseClipboard as SSDTEntry,
            NtUserCloseDesktop as SSDTEntry,
            NtUserCloseWindowStation as SSDTEntry,
            NtUserConsoleControl as SSDTEntry,
            NtUserConvertMemHandle as SSDTEntry,
            NtUserCopyAcceleratorTable as SSDTEntry,
            NtUserCountClipboardFormats as SSDTEntry,
            NtUserCreateAcceleratorTable as SSDTEntry,
            NtUserCreateCaret as SSDTEntry,
            NtUserCreateDesktop as SSDTEntry,
            NtUserCreateInputContext as SSDTEntry,
            NtUserCreateLocalMemHandle as SSDTEntry,
            NtUserCreateWindowEx as SSDTEntry,
            NtUserCreateWindowStation as SSDTEntry,
            NtUserDdeGetQualityOfService as SSDTEntry,
            NtUserDdeInitialize as SSDTEntry,
            NtUserDdeSetQualityOfService as SSDTEntry,
            NtUserDeferWindowPos as SSDTEntry,
            NtUserDefSetText as SSDTEntry,
            NtUserDeleteMenu as SSDTEntry,
            NtUserDestroyAcceleratorTable as SSDTEntry,
            NtUserDestroyCursor as SSDTEntry,
            NtUserDestroyInputContext as SSDTEntry,
            NtUserDestroyMenu as SSDTEntry,
            NtUserDestroyWindow as SSDTEntry,
            NtUserDisableThreadIme as SSDTEntry,
            NtUserDispatchMessage as SSDTEntry,
            NtUserDragDetect as SSDTEntry,
            NtUserDragObject as SSDTEntry,
            NtUserDrawAnimatedRects as SSDTEntry,
            NtUserDrawCaption as SSDTEntry,
            NtUserDrawCaptionTemp as SSDTEntry,
            NtUserDrawIconEx as SSDTEntry,
            NtUserDrawMenuBarTemp as SSDTEntry,
            NtUserEmptyClipboard as SSDTEntry,
            NtUserEnableMenuItem as SSDTEntry,
            NtUserEnableScrollBar as SSDTEntry,
            NtUserEndDeferWindowPosEx as SSDTEntry,
            NtUserEndMenu as SSDTEntry,
            NtUserEndPaint as SSDTEntry,
            NtUserEnumDisplayDevices as SSDTEntry,
            NtUserEnumDisplayMonitors as SSDTEntry,
            NtUserEnumDisplaySettings as SSDTEntry,
            NtUserEvent as SSDTEntry,
            NtUserExcludeUpdateRgn as SSDTEntry,
            NtUserFillWindow as SSDTEntry,
            NtUserFindExistingCursorIcon as SSDTEntry,
            NtUserFindWindowEx as SSDTEntry,
            NtUserFlashWindowEx as SSDTEntry,
            NtUserGetAltTabInfo as SSDTEntry,
            NtUserGetAncestor as SSDTEntry,
            NtUserGetAppImeLevel as SSDTEntry,
            NtUserGetAsyncKeyState as SSDTEntry,
            NtUserGetAtomName as SSDTEntry,
            NtUserGetCaretBlinkTime as SSDTEntry,
            NtUserGetCaretPos as SSDTEntry,
            NtUserGetClassInfo as SSDTEntry,
            NtUserGetClassName as SSDTEntry,
            NtUserGetClipboardData as SSDTEntry,
            NtUserGetClipboardFormatName as SSDTEntry,
            NtUserGetClipboardOwner as SSDTEntry,
            NtUserGetClipboardSequenceNumber as SSDTEntry,
            NtUserGetClipboardViewer as SSDTEntry,
            NtUserGetClipCursor as SSDTEntry,
            NtUserGetComboBoxInfo as SSDTEntry,
            NtUserGetControlBrush as SSDTEntry,
            NtUserGetControlColor as SSDTEntry,
            NtUserGetCPD as SSDTEntry,
            NtUserGetCursorFrameInfo as SSDTEntry,
            NtUserGetCursorInfo as SSDTEntry,
            NtUserGetDC as SSDTEntry,
            NtUserGetDCEx as SSDTEntry,
            NtUserGetDoubleClickTime as SSDTEntry,
            NtUserGetForegroundWindow as SSDTEntry,
            NtUserGetGuiResources as SSDTEntry,
            NtUserGetGUIThreadInfo as SSDTEntry,
            NtUserGetIconInfo as SSDTEntry,
            NtUserGetIconSize as SSDTEntry,
            NtUserGetImeHotKey as SSDTEntry,
            NtUserGetImeInfoEx as SSDTEntry,
            NtUserGetInternalWindowPos as SSDTEntry,
            NtUserGetKeyboardLayoutList as SSDTEntry,
            NtUserGetKeyboardLayoutName as SSDTEntry,
            NtUserGetKeyboardState as SSDTEntry,
            NtUserGetKeyNameText as SSDTEntry,
            NtUserGetKeyState as SSDTEntry,
            NtUserGetListBoxInfo as SSDTEntry,
            NtUserGetMenuBarInfo as SSDTEntry,
            NtUserGetMenuIndex as SSDTEntry,
            NtUserGetMenuItemRect as SSDTEntry,
            NtUserGetMessage as SSDTEntry,
            NtUserGetMouseMovePointsEx as SSDTEntry,
            NtUserGetObjectInformation as SSDTEntry,
            NtUserGetOpenClipboardWindow as SSDTEntry,
            NtUserGetPriorityClipboardFormat as SSDTEntry,
            NtUserGetProcessWindowStation as SSDTEntry,
            NtUserGetRawInputBuffer as SSDTEntry,
            NtUserGetRawInputData as SSDTEntry,
            NtUserGetRawInputDeviceInfo as SSDTEntry,
            NtUserGetRawInputDeviceList as SSDTEntry,
            NtUserGetRegisteredRawInputDevices as SSDTEntry,
            NtUserGetScrollBarInfo as SSDTEntry,
            NtUserGetSystemMenu as SSDTEntry,
            NtUserGetThreadDesktop as SSDTEntry,
            NtUserGetThreadState as SSDTEntry,
            NtUserGetTitleBarInfo as SSDTEntry,
            NtUserGetUpdateRect as SSDTEntry,
            NtUserGetUpdateRgn as SSDTEntry,
            NtUserGetWindowDC as SSDTEntry,
            NtUserGetWindowPlacement as SSDTEntry,
            NtUserGetWOWClass as SSDTEntry,
            NtUserHardErrorControl as SSDTEntry,
            NtUserHideCaret as SSDTEntry,
            NtUserHiliteMenuItem as SSDTEntry,
            NtUserImpersonateDdeClientWindow as SSDTEntry,
            NtUserInitialize as SSDTEntry,
            NtUserInitializeClientPfnArrays as SSDTEntry,
            NtUserInitTask as SSDTEntry,
            NtUserInternalGetWindowText as SSDTEntry,
            NtUserInvalidateRect as SSDTEntry,
            NtUserInvalidateRgn as SSDTEntry,
            NtUserIsClipboardFormatAvailable as SSDTEntry,
            NtUserKillTimer as SSDTEntry,
            NtUserLoadKeyboardLayoutEx as SSDTEntry,
            NtUserLockWindowStation as SSDTEntry,
            NtUserLockWindowUpdate as SSDTEntry,
            NtUserLockWorkStation as SSDTEntry,
            NtUserMapVirtualKeyEx as SSDTEntry,
            NtUserMenuItemFromPoint as SSDTEntry,
            NtUserMessageCall as SSDTEntry,
            NtUserMinMaximize as SSDTEntry,
            NtUserMNDragLeave as SSDTEntry,
            NtUserMNDragOver as SSDTEntry,
            NtUserModifyUserStartupInfoFlags as SSDTEntry,
            NtUserMoveWindow as SSDTEntry,
            NtUserNotifyIMEStatus as SSDTEntry,
            NtUserNotifyProcessCreate as SSDTEntry,
            NtUserNotifyWinEvent as SSDTEntry,
            NtUserOpenClipboard as SSDTEntry,
            NtUserOpenDesktop as SSDTEntry,
            NtUserOpenInputDesktop as SSDTEntry,
            NtUserOpenWindowStation as SSDTEntry,
            NtUserPaintDesktop as SSDTEntry,
            NtUserPeekMessage as SSDTEntry,
            NtUserPostMessage as SSDTEntry,
            NtUserPostThreadMessage as SSDTEntry,
            NtUserPrintWindow as SSDTEntry,
            NtUserProcessConnect as SSDTEntry,
            NtUserQueryInformationThread as SSDTEntry,
            NtUserQueryInputContext as SSDTEntry,
            NtUserQuerySendMessage as SSDTEntry,
            NtUserQueryWindow as SSDTEntry,
            NtUserRealChildWindowFromPoint as SSDTEntry,
            NtUserRealInternalGetMessage as SSDTEntry,
            NtUserRealWaitMessageEx as SSDTEntry,
            NtUserRedrawWindow as SSDTEntry,
            NtUserRegisterClassExWOW as SSDTEntry,
            NtUserRegisterUserApiHook as SSDTEntry,
            NtUserRegisterHotKey as SSDTEntry,
            NtUserRegisterRawInputDevices as SSDTEntry,
            NtUserRegisterTasklist as SSDTEntry,
            NtUserRegisterWindowMessage as SSDTEntry,
            NtUserRemoveMenu as SSDTEntry,
            NtUserRemoveProp as SSDTEntry,
            NtUserResolveDesktop as SSDTEntry,
            NtUserResolveDesktopForWOW as SSDTEntry,
            NtUserSBGetParms as SSDTEntry,
            NtUserScrollDC as SSDTEntry,
            NtUserScrollWindowEx as SSDTEntry,
            NtUserSelectPalette as SSDTEntry,
            NtUserSendInput as SSDTEntry,
            NtUserSetActiveWindow as SSDTEntry,
            NtUserSetAppImeLevel as SSDTEntry,
            NtUserSetCapture as SSDTEntry,
            NtUserSetClassLong as SSDTEntry,
            NtUserSetClassWord as SSDTEntry,
            NtUserSetClipboardData as SSDTEntry,
            NtUserSetClipboardViewer as SSDTEntry,
            NtUserSetConsoleReserveKeys as SSDTEntry,
            NtUserSetCursor as SSDTEntry,
            NtUserSetCursorContents as SSDTEntry,
            NtUserSetCursorIconData as SSDTEntry,
            NtUserSetFocus as SSDTEntry,
            NtUserSetImeHotKey as SSDTEntry,
            NtUserSetImeInfoEx as SSDTEntry,
            NtUserSetImeOwnerWindow as SSDTEntry,
            NtUserSetInformationProcess as SSDTEntry,
            NtUserSetInformationThread as SSDTEntry,
            NtUserSetInternalWindowPos as SSDTEntry,
            NtUserSetKeyboardState as SSDTEntry,
            NtUserSetLogonNotifyWindow as SSDTEntry,
            NtUserSetMenu as SSDTEntry,
            NtUserSetMenuContextHelpId as SSDTEntry,
            NtUserSetMenuDefaultItem as SSDTEntry,
            NtUserSetMenuFlagRtoL as SSDTEntry,
            NtUserSetObjectInformation as SSDTEntry,
            NtUserSetParent as SSDTEntry,
            NtUserSetProcessWindowStation as SSDTEntry,
            NtUserSetProp as SSDTEntry,
            NtUserSetScrollInfo as SSDTEntry,
            NtUserSetShellWindowEx as SSDTEntry,
            NtUserSetSysColors as SSDTEntry,
            NtUserSetSystemCursor as SSDTEntry,
            NtUserSetSystemMenu as SSDTEntry,
            NtUserSetSystemTimer as SSDTEntry,
            NtUserSetThreadDesktop as SSDTEntry,
            NtUserSetThreadLayoutHandles as SSDTEntry,
            NtUserSetThreadState as SSDTEntry,
            NtUserSetTimer as SSDTEntry,
            NtUserSetWindowFNID as SSDTEntry,
            NtUserSetWindowLong as SSDTEntry,
            NtUserSetWindowPlacement as SSDTEntry,
            NtUserSetWindowPos as SSDTEntry,
            NtUserSetWindowRgn as SSDTEntry,
            NtUserSetWindowsHookAW as SSDTEntry,
            NtUserSetWindowsHookEx as SSDTEntry,
            NtUserSetWindowStationUser as SSDTEntry,
            NtUserSetWindowWord as SSDTEntry,
            NtUserSetWinEventHook as SSDTEntry,
            NtUserShowCaret as SSDTEntry,
            NtUserShowScrollBar as SSDTEntry,
            NtUserShowWindow as SSDTEntry,
            NtUserShowWindowAsync as SSDTEntry,
            NtUserSoundSentry as SSDTEntry,
            NtUserSwitchDesktop as SSDTEntry,
            NtUserSystemParametersInfo as SSDTEntry,
            NtUserTestForInteractiveUser as SSDTEntry,
            NtUserThunkedMenuInfo as SSDTEntry,
            NtUserThunkedMenuItemInfo as SSDTEntry,
            NtUserToUnicodeEx as SSDTEntry,
            NtUserTrackMouseEvent as SSDTEntry,
            NtUserTrackPopupMenuEx as SSDTEntry,
            NtUserCalcMenuBar as SSDTEntry,
            NtUserPaintMenuBar as SSDTEntry,
            NtUserTranslateAccelerator as SSDTEntry,
            NtUserTranslateMessage as SSDTEntry,
            NtUserUnhookWindowsHookEx as SSDTEntry,
            NtUserUnhookWinEvent as SSDTEntry,
            NtUserUnloadKeyboardLayout as SSDTEntry,
            NtUserUnlockWindowStation as SSDTEntry,
            NtUserUnregisterClass as SSDTEntry,
            NtUserUnregisterUserApiHook as SSDTEntry,
            NtUserUnregisterHotKey as SSDTEntry,
            NtUserUpdateInputContext as SSDTEntry,
            NtUserUpdateInstance as SSDTEntry,
            NtUserUpdateLayeredWindow as SSDTEntry,
            NtUserGetLayeredWindowAttributes as SSDTEntry,
            NtUserSetLayeredWindowAttributes as SSDTEntry,
            NtUserUpdatePerUserSystemParameters as SSDTEntry,
            NtUserUserHandleGrantAccess as SSDTEntry,
            NtUserValidateHandleSecure as SSDTEntry,
            NtUserValidateRect as SSDTEntry,
            NtUserValidateTimerCallback as SSDTEntry,
            NtUserVkKeyScanEx as SSDTEntry,
            NtUserWaitForInputIdle as SSDTEntry,
            NtUserWaitForMsgAndEvent as SSDTEntry,
            NtUserWaitMessage as SSDTEntry,
            NtUserWin32PoolAllocationStats as SSDTEntry,
            NtUserWindowFromPoint as SSDTEntry,
            NtUserYieldTask as SSDTEntry,
            NtUserRemoteConnect as SSDTEntry,
            NtUserRemoteRedrawRectangle as SSDTEntry,
            NtUserRemoteRedrawScreen as SSDTEntry,
            NtUserRemoteStopScreenUpdates as SSDTEntry,
            NtUserCtxDisplayIOCtl as SSDTEntry,
            NtGdiEngAssociateSurface as SSDTEntry,
            NtGdiEngCreateBitmap as SSDTEntry,
            NtGdiEngCreateDeviceSurface as SSDTEntry,
            NtGdiEngCreateDeviceBitmap as SSDTEntry,
            NtGdiEngCreatePalette as SSDTEntry,
            NtGdiEngComputeGlyphSet as SSDTEntry,
            NtGdiEngCopyBits as SSDTEntry,
            NtGdiEngDeletePalette as SSDTEntry,
            NtGdiEngDeleteSurface as SSDTEntry,
            NtGdiEngEraseSurface as SSDTEntry,
            NtGdiEngUnlockSurface as SSDTEntry,
            NtGdiEngLockSurface as SSDTEntry,
            NtGdiEngBitBlt as SSDTEntry,
            NtGdiEngStretchBlt as SSDTEntry,
            NtGdiEngPlgBlt as SSDTEntry,
            NtGdiEngMarkBandingSurface as SSDTEntry,
            NtGdiEngStrokePath as SSDTEntry,
            NtGdiEngFillPath as SSDTEntry,
            NtGdiEngStrokeAndFillPath as SSDTEntry,
            NtGdiEngPaint as SSDTEntry,
            NtGdiEngLineTo as SSDTEntry,
            NtGdiEngAlphaBlend as SSDTEntry,
            NtGdiEngGradientFill as SSDTEntry,
            NtGdiEngTransparentBlt as SSDTEntry,
            NtGdiEngTextOut as SSDTEntry,
            NtGdiEngStretchBltROP as SSDTEntry,
            NtGdiXLATEOBJ_cGetPalette as SSDTEntry,
            NtGdiXLATEOBJ_iXlate as SSDTEntry,
            NtGdiXLATEOBJ_hGetColorTransform as SSDTEntry,
            NtGdiCLIPOBJ_bEnum as SSDTEntry,
            NtGdiCLIPOBJ_cEnumStart as SSDTEntry,
            NtGdiCLIPOBJ_ppoGetPath as SSDTEntry,
            NtGdiEngDeletePath as SSDTEntry,
            NtGdiEngCreateClip as SSDTEntry,
            NtGdiEngDeleteClip as SSDTEntry,
            NtGdiBRUSHOBJ_ulGetBrushColor as SSDTEntry,
            NtGdiBRUSHOBJ_pvAllocRbrush as SSDTEntry,
            NtGdiBRUSHOBJ_pvGetRbrush as SSDTEntry,
            NtGdiBRUSHOBJ_hGetColorTransform as SSDTEntry,
            NtGdiXFORMOBJ_bApplyXform as SSDTEntry,
            NtGdiXFORMOBJ_iGetXform as SSDTEntry,
            NtGdiFONTOBJ_vGetInfo as SSDTEntry,
            NtGdiFONTOBJ_pxoGetXform as SSDTEntry,
            NtGdiFONTOBJ_cGetGlyphs as SSDTEntry,
            NtGdiFONTOBJ_pifi as SSDTEntry,
            NtGdiFONTOBJ_pfdg as SSDTEntry,
            NtGdiFONTOBJ_pQueryGlyphAttrs as SSDTEntry,
            NtGdiFONTOBJ_pvTrueTypeFontFile as SSDTEntry,
            NtGdiFONTOBJ_cGetAllGlyphHandles as SSDTEntry,
            NtGdiSTROBJ_bEnum as SSDTEntry,
            NtGdiSTROBJ_bEnumPositionsOnly as SSDTEntry,
            NtGdiSTROBJ_bGetAdvanceWidths as SSDTEntry,
            NtGdiSTROBJ_vEnumStart as SSDTEntry,
            NtGdiSTROBJ_dwGetCodePage as SSDTEntry,
            NtGdiPATHOBJ_vGetBounds as SSDTEntry,
            NtGdiPATHOBJ_bEnum as SSDTEntry,
            NtGdiPATHOBJ_vEnumStart as SSDTEntry,
            NtGdiPATHOBJ_vEnumStartClipLines as SSDTEntry,
            NtGdiPATHOBJ_bEnumClipLines as SSDTEntry,
            NtGdiGetDhpdev as SSDTEntry,
            NtGdiEngCheckAbort as SSDTEntry,
            NtGdiHT_Get8BPPFormatPalette as SSDTEntry,
            NtGdiHT_Get8BPPMaskPalette as SSDTEntry,
            NtGdiUpdateTransform as SSDTEntry,
            NtGdiSetPUMPDOBJ as SSDTEntry,
            NtGdiBRUSHOBJ_DeleteRbrush as SSDTEntry,
            NtGdiUMPDEngFreeUserMem as SSDTEntry,
            NtGdiDrawStream as SSDTEntry,
            NtUserDbgWin32HeapFail as SSDTEntry,
            NtUserDbgWin32HeapStat as SSDTEntry,
            NtUserSetDbgTag as SSDTEntry,
            NtUserSetDbgTagCount as SSDTEntry,
            NtUserSetRipFlags as SSDTEntry,
            NtGdiMakeObjectXferable as SSDTEntry,
            NtDxEngGetRedirectionBitmap as SSDTEntry,
            NtGdiSetViewportOrgEx as SSDTEntry,
            NtGdiSetWindowOrgEx as SSDTEntry,
            NtGdiGetFontFamilyInfo as SSDTEntry,
            NtGdiOffsetViewportOrgEx as SSDTEntry,
            NtGdiOffsetWindowOrgEx as SSDTEntry,
            NtUserGetMonitorInfo as SSDTEntry,
            NtUserMonitorFromPoint as SSDTEntry,
            NtUserMonitorFromRect as SSDTEntry,
            NtUserMonitorFromWindow as SSDTEntry,
            NtUserSetScrollBarInfo as SSDTEntry,
            NtGdiDdDDICreateDCFromMemory as SSDTEntry,
            NtGdiDdDDIDestroyDCFromMemory as SSDTEntry,
            NtGdiDdDDICheckExclusiveOwnership as SSDTEntry,
            NtGdiDdDDICreateAllocation as SSDTEntry,
            NtGdiDdDDICheckMonitorPowerState as SSDTEntry,
            NtGdiDdDDICheckOcclusion as SSDTEntry,
            NtGdiDdDDICloseAdapter as SSDTEntry,
            NtGdiDdDDICreateContext as SSDTEntry,
            NtGdiDdDDICreateDevice as SSDTEntry,
            NtGdiDdDDICreateOverlay as SSDTEntry,
            NtGdiDdDDICreateSynchronizationObject as SSDTEntry,
            NtGdiDdDDIWaitForVerticalBlankEvent as SSDTEntry,
            NtGdiDdDDIWaitForIdle as SSDTEntry,
            NtGdiDdDDIUpdateOverlay as SSDTEntry,
            NtGdiDdDDIUnlock as SSDTEntry,
            NtGdiDdDDIDestroyAllocation as SSDTEntry,
            NtGdiDdDDIDestroyContext as SSDTEntry,
            NtGdiDdDDIDestroyDevice as SSDTEntry,
            NtGdiDdDDIDestroyOverlay as SSDTEntry,
            NtGdiDdDDIDestroySynchronizationObject as SSDTEntry,
            NtGdiDdDDIEscape as SSDTEntry,
            NtGdiDdDDIFlipOverlay as SSDTEntry,
            NtGdiDdDDIGetContextSchedulingPriority as SSDTEntry,
            NtGdiDdDDIGetDeviceState as SSDTEntry,
            NtGdiDdDDIGetDisplayModeList as SSDTEntry,
            NtGdiDdDDIGetMultisampleMethodList as SSDTEntry,
            NtGdiDdDDIGetPresentHistory as SSDTEntry,
            NtGdiDdDDIGetProcessSchedulingPriorityClass as SSDTEntry,
            NtGdiDdDDIGetRuntimeData as SSDTEntry,
            NtGdiDdDDIGetScanLine as SSDTEntry,
            NtGdiDdDDIGetSharedPrimaryHandle as SSDTEntry,
            NtGdiDdDDIInvalidateActiveVidPn as SSDTEntry,
            NtGdiDdDDILock as SSDTEntry,
            NtGdiDdDDIOpenAdapterFromDeviceName as SSDTEntry,
            NtGdiDdDDIOpenAdapterFromGdiDisplayName as SSDTEntry,
            NtGdiDdDDIOpenAdapterFromHdc as SSDTEntry,
            NtGdiDdDDIOpenResource as SSDTEntry,
            NtGdiDdDDIPollDisplayChildren as SSDTEntry,
            NtGdiDdDDIPresent as SSDTEntry,
            NtGdiDdDDIQueryAdapterInfo as SSDTEntry,
            NtGdiDdDDIQueryAllocationResidency as SSDTEntry,
            NtGdiDdDDIQueryResourceInfo as SSDTEntry,
            NtGdiDdDDIQueryStatistics as SSDTEntry,
            NtGdiDdDDIReleaseProcessVidPnSourceOwners as SSDTEntry,
            NtGdiDdDDIRender as SSDTEntry,
            NtGdiDdDDISetAllocationPriority as SSDTEntry,
            NtGdiDdDDISetContextSchedulingPriority as SSDTEntry,
            NtGdiDdDDISetDisplayMode as SSDTEntry,
            NtGdiDdDDISetDisplayPrivateDriverFormat as SSDTEntry,
            NtGdiDdDDISetGammaRamp as SSDTEntry,
            NtGdiDdDDISetProcessSchedulingPriorityClass as SSDTEntry,
            NtGdiDdDDISetQueuedLimit as SSDTEntry,
            NtGdiDdDDISetVidPnSourceOwner as SSDTEntry,
            NtGdiDdDDISharedPrimaryLockNotification as SSDTEntry,
            NtGdiDdDDISharedPrimaryUnLockNotification as SSDTEntry,
            NtGdiDdDDISignalSynchronizationObject as SSDTEntry,
            NtGdiDdDDIWaitForSynchronizationObject as SSDTEntry,
            NtGdiGetFontFileData as SSDTEntry,
            NtGdiGetFontFileInfo as SSDTEntry,
            NtGdiGetFontRealizationInfo as SSDTEntry,
        ],
        FailureValue: [
            1,
            1,
            0,
            0,
            0,
            0,
            0,
            1,
            1,
            0,
            0,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            0,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            0,
            1,
            1,
            1,
            1,
            0,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            0,
            0,
            0,
            0,
            0,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            0,
            0,
            -1,
            0,
            -1,
            -1,
            -1,
            0,
            0,
            1,
            0,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            -1,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            -1,
            0,
            0,
            0,
            -1,
            1,
            0,
            1,
            0,
            1,
            1,
            1,
            1,
            0,
            1,
            1,
            0,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            0,
            0,
            1,
            1,
            1,
            0,
            0,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            0,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            0,
            0,
            1,
            0,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            0,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            0,
            0,
            1,
            0,
            0,
            0,
            0,
            1,
            1,
            1,
            1,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            -1,
            0,
            -1,
            0,
            0,
            0,
            0,
            0,
            1,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            1,
            0,
            0,
            0,
            1,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            -1,
            0,
            0,
            0,
            0,
            1,
            0,
            1,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            -1,
            0,
            0,
            0,
            0,
            -1,
            -1,
            -1,
            -1,
            -1,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            1,
            0,
            0,
            0,
            1,
            1,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            -1,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            1,
            1,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            1,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            1,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            1,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            1,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            -1,
            -1,
            0,
            0,
            0,
            0,
            0,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            0,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            0,
            1,
            1,
            1,
            0,
            0,
            0,
            0,
            0,
            0,
            1,
            1,
            1,
            1,
            1,
            1,
            0,
            0,
            0,
            0,
            0,
            1,
            1,
            0,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
        ],
    };

    #[no_mangle]
    pub static mut Win32kNumberOfSysCalls: u32 = W32K_SYSCALL_COUNT_32 as u32;
}

#[cfg(target_pointer_width = "64")]
mod tables {
    use super::*;

    pub const W32K_SYSCALL_COUNT_64: usize = 743;

    extern "system" {
        fn NtUserGetThreadState(_: usize);
        fn NtUserPeekMessage(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserCallOneParam(_: usize, _: usize);
        fn NtUserGetKeyState(_: usize);
        fn NtUserInvalidateRect(_: usize, _: usize, _: usize);
        fn NtUserCallNoParam(_: usize);
        fn NtUserGetMessage(_: usize, _: usize, _: usize, _: usize);
        fn NtUserMessageCall(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiBitBlt(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetCharSet(_: usize);
        fn NtUserGetDC(_: usize);
        fn NtGdiSelectBitmap(_: usize, _: usize);
        fn NtUserWaitMessage();
        fn NtUserTranslateMessage(_: usize, _: usize);
        fn NtUserPostMessage(_: usize, _: usize, _: usize, _: usize);
        fn NtUserQueryWindow(_: usize, _: usize);
        fn NtUserTranslateAccelerator(_: usize, _: usize, _: usize);
        fn NtGdiFlush();
        fn NtUserRedrawWindow(_: usize, _: usize, _: usize, _: usize);
        fn NtUserWindowFromPoint(_: usize, _: usize);
        fn NtUserCallMsgFilter(_: usize, _: usize);
        fn NtUserValidateTimerCallback(_: usize);
        fn NtUserBeginPaint(_: usize, _: usize);
        fn NtUserSetTimer(_: usize, _: usize, _: usize, _: usize);
        fn NtUserEndPaint(_: usize, _: usize);
        fn NtUserSetCursor(_: usize);
        fn NtUserKillTimer(_: usize, _: usize);
        fn NtUserBuildHwndList(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserSelectPalette(_: usize, _: usize, _: usize);
        fn NtUserCallNextHookEx(_: usize, _: usize, _: usize, _: usize);
        fn NtUserHideCaret(_: usize);
        fn NtGdiIntersectClipRect(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserCallHwndLock(_: usize, _: usize);
        fn NtUserGetProcessWindowStation();
        fn NtGdiDeleteObjectApp(_: usize);
        fn NtUserSetWindowPos(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserShowCaret(_: usize);
        fn NtUserEndDeferWindowPosEx(_: usize, _: usize);
        fn NtUserCallHwndParamLock(_: usize, _: usize, _: usize);
        fn NtUserVkKeyScanEx(_: usize, _: usize, _: usize);
        fn NtGdiSetDIBitsToDeviceInternal(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserCallTwoParam(_: usize, _: usize, _: usize);
        fn NtGdiGetRandomRgn(_: usize, _: usize, _: usize);
        fn NtUserCopyAcceleratorTable(_: usize, _: usize, _: usize);
        fn NtUserNotifyWinEvent(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiExtSelectClipRgn(_: usize, _: usize, _: usize);
        fn NtUserIsClipboardFormatAvailable(_: usize);
        fn NtUserSetScrollInfo(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiStretchBlt(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserCreateCaret(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiRectVisible(_: usize, _: usize);
        fn NtGdiCombineRgn(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetDCObject(_: usize, _: usize);
        fn NtUserDispatchMessage(_: usize);
        fn NtUserRegisterWindowMessage(_: usize);
        fn NtGdiExtTextOutW(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiSelectFont(_: usize, _: usize);
        fn NtGdiRestoreDC(_: usize, _: usize);
        fn NtGdiSaveDC(_: usize);
        fn NtUserGetForegroundWindow();
        fn NtUserShowScrollBar(_: usize, _: usize, _: usize);
        fn NtUserFindExistingCursorIcon(_: usize, _: usize, _: usize);
        fn NtGdiGetDCDword(_: usize, _: usize, _: usize);
        fn NtGdiGetRegionData(_: usize, _: usize, _: usize);
        fn NtGdiLineTo(_: usize, _: usize, _: usize);
        fn NtUserSystemParametersInfo(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetAppClipBox(_: usize, _: usize);
        fn NtUserGetAsyncKeyState(_: usize);
        fn NtUserGetCPD(_: usize, _: usize, _: usize);
        fn NtUserRemoveProp(_: usize, _: usize);
        fn NtGdiDoPalette(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiPolyPolyDraw(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserSetCapture(_: usize);
        fn NtUserEnumDisplayMonitors(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiCreateCompatibleBitmap(_: usize, _: usize, _: usize);
        fn NtUserSetProp(_: usize, _: usize, _: usize);
        fn NtGdiGetTextCharsetInfo(_: usize, _: usize, _: usize);
        fn NtUserSBGetParms(_: usize, _: usize, _: usize, _: usize);
        fn NtUserGetIconInfo(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserExcludeUpdateRgn(_: usize, _: usize);
        fn NtUserSetFocus(_: usize);
        fn NtGdiExtGetObjectW(_: usize, _: usize, _: usize);
        fn NtUserDeferWindowPos(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserGetUpdateRect(_: usize, _: usize, _: usize);
        fn NtGdiCreateCompatibleDC(_: usize);
        fn NtUserGetClipboardSequenceNumber();
        fn NtGdiCreatePen(_: usize, _: usize, _: usize, _: usize);
        fn NtUserShowWindow(_: usize, _: usize);
        fn NtUserGetKeyboardLayoutList(_: usize, _: usize);
        fn NtGdiPatBlt(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserMapVirtualKeyEx(_: usize, _: usize, _: usize, _: usize);
        fn NtUserSetWindowLong(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiHfontCreate(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserMoveWindow(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserPostThreadMessage(_: usize, _: usize, _: usize, _: usize);
        fn NtUserDrawIconEx(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserGetSystemMenu(_: usize, _: usize);
        fn NtGdiDrawStream(_: usize, _: usize, _: usize);
        fn NtUserInternalGetWindowText(_: usize, _: usize, _: usize);
        fn NtUserGetWindowDC(_: usize);
        fn NtGdiD3dDrawPrimitives2(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiInvertRgn(_: usize, _: usize);
        fn NtGdiGetRgnBox(_: usize, _: usize);
        fn NtGdiGetAndSetDCDword(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiMaskBlt(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetWidthTable(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserScrollDC(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserGetObjectInformation(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiCreateBitmap(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiConsoleTextOut(_: usize, _: usize, _: usize, _: usize);
        fn NtUserFindWindowEx(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiPolyPatBlt(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserUnhookWindowsHookEx(_: usize);
        fn NtGdiGetNearestColor(_: usize, _: usize);
        fn NtGdiTransformPoints(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetDCPoint(_: usize, _: usize, _: usize);
        fn NtUserCheckImeHotKey(_: usize, _: usize);
        fn NtGdiCreateDIBBrush(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetTextMetricsW(_: usize, _: usize, _: usize);
        fn NtUserCreateWindowEx(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserSetParent(_: usize, _: usize);
        fn NtUserGetKeyboardState(_: usize);
        fn NtUserToUnicodeEx(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserGetControlBrush(_: usize, _: usize, _: usize);
        fn NtUserGetClassName(_: usize, _: usize, _: usize);
        fn NtGdiAlphaBlend(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiDdBlt(_: usize, _: usize, _: usize);
        fn NtGdiOffsetRgn(_: usize, _: usize, _: usize);
        fn NtUserDefSetText(_: usize, _: usize);
        fn NtGdiGetTextFaceW(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiStretchDIBitsInternal(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserSendInput(_: usize, _: usize, _: usize);
        fn NtUserGetThreadDesktop(_: usize, _: usize);
        fn NtGdiCreateRectRgn(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetDIBitsInternal(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserGetUpdateRgn(_: usize, _: usize, _: usize);
        fn NtGdiDeleteClientObj(_: usize);
        fn NtUserGetIconSize(_: usize, _: usize, _: usize, _: usize);
        fn NtUserFillWindow(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiExtCreateRegion(_: usize, _: usize, _: usize);
        fn NtGdiComputeXformCoefficients(_: usize);
        fn NtUserSetWindowsHookEx(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserNotifyProcessCreate(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiUnrealizeObject(_: usize);
        fn NtUserGetTitleBarInfo(_: usize, _: usize);
        fn NtGdiRectangle(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserSetThreadDesktop(_: usize);
        fn NtUserGetDCEx(_: usize, _: usize, _: usize);
        fn NtUserGetScrollBarInfo(_: usize, _: usize, _: usize);
        fn NtGdiGetTextExtent(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserSetWindowFNID(_: usize, _: usize);
        fn NtGdiSetLayout(_: usize, _: usize, _: usize);
        fn NtUserCalcMenuBar(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserThunkedMenuItemInfo(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiExcludeClipRect(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiCreateDIBSection(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetDCforBitmap(_: usize);
        fn NtUserDestroyCursor(_: usize, _: usize);
        fn NtUserDestroyWindow(_: usize);
        fn NtUserCallHwndParam(_: usize, _: usize, _: usize);
        fn NtGdiCreateDIBitmapInternal(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserOpenWindowStation(_: usize, _: usize);
        fn NtGdiDdDeleteSurfaceObject(_: usize);
        fn NtGdiEnumFontClose(_: usize);
        fn NtGdiEnumFontOpen(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiEnumFontChunk(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiDdCanCreateSurface(_: usize, _: usize);
        fn NtGdiDdCreateSurface(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserSetCursorIconData(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiDdDestroySurface(_: usize, _: usize);
        fn NtUserCloseDesktop(_: usize);
        fn NtUserOpenDesktop(_: usize, _: usize, _: usize);
        fn NtUserSetProcessWindowStation(_: usize);
        fn NtUserGetAtomName(_: usize, _: usize);
        fn NtGdiDdResetVisrgn(_: usize, _: usize);
        fn NtGdiExtCreatePen(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiCreatePaletteInternal(_: usize, _: usize);
        fn NtGdiSetBrushOrg(_: usize, _: usize, _: usize, _: usize);
        fn NtUserBuildNameList(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiSetPixel(_: usize, _: usize, _: usize, _: usize);
        fn NtUserRegisterClassExWOW(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiCreatePatternBrushInternal(_: usize, _: usize, _: usize);
        fn NtUserGetAncestor(_: usize, _: usize);
        fn NtGdiGetOutlineTextMetricsInternalW(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiSetBitmapBits(_: usize, _: usize, _: usize);
        fn NtUserCloseWindowStation(_: usize);
        fn NtUserGetDoubleClickTime();
        fn NtUserEnableScrollBar(_: usize, _: usize, _: usize);
        fn NtGdiCreateSolidBrush(_: usize, _: usize);
        fn NtUserGetClassInfo(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiCreateClientObj(_: usize);
        fn NtUserUnregisterClass(_: usize, _: usize, _: usize);
        fn NtUserDeleteMenu(_: usize, _: usize, _: usize);
        fn NtGdiRectInRegion(_: usize, _: usize);
        fn NtUserScrollWindowEx(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetPixel(_: usize, _: usize, _: usize);
        fn NtUserSetClassLong(_: usize, _: usize, _: usize, _: usize);
        fn NtUserGetMenuBarInfo(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiDdCreateSurfaceEx(_: usize, _: usize, _: usize);
        fn NtGdiDdCreateSurfaceObject(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetNearestPaletteIndex(_: usize, _: usize);
        fn NtGdiDdLockD3D(_: usize, _: usize);
        fn NtGdiDdUnlockD3D(_: usize, _: usize);
        fn NtGdiGetCharWidthW(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserInvalidateRgn(_: usize, _: usize, _: usize);
        fn NtUserGetClipboardOwner();
        fn NtUserSetWindowRgn(_: usize, _: usize, _: usize);
        fn NtUserBitBltSysBmp(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetCharWidthInfo(_: usize, _: usize);
        fn NtUserValidateRect(_: usize, _: usize);
        fn NtUserCloseClipboard();
        fn NtUserOpenClipboard(_: usize, _: usize);
        fn NtGdiGetStockObject(_: usize);
        fn NtUserSetClipboardData(_: usize, _: usize, _: usize);
        fn NtUserEnableMenuItem(_: usize, _: usize, _: usize);
        fn NtUserAlterWindowStyle(_: usize, _: usize, _: usize);
        fn NtGdiFillRgn(_: usize, _: usize, _: usize);
        fn NtUserGetWindowPlacement(_: usize, _: usize);
        fn NtGdiModifyWorldTransform(_: usize, _: usize, _: usize);
        fn NtGdiGetFontData(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserGetOpenClipboardWindow();
        fn NtUserSetThreadState(_: usize, _: usize);
        fn NtGdiOpenDCW(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserTrackMouseEvent(_: usize);
        fn NtGdiGetTransform(_: usize, _: usize, _: usize);
        fn NtUserDestroyMenu(_: usize);
        fn NtGdiGetBitmapBits(_: usize, _: usize, _: usize);
        fn NtUserConsoleControl(_: usize, _: usize, _: usize);
        fn NtUserSetActiveWindow(_: usize);
        fn NtUserSetInformationThread(_: usize, _: usize, _: usize, _: usize);
        fn NtUserSetWindowPlacement(_: usize, _: usize);
        fn NtUserGetControlColor(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiSetMetaRgn(_: usize);
        fn NtGdiSetMiterLimit(_: usize, _: usize, _: usize);
        fn NtGdiSetVirtualResolution(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetRasterizerCaps(_: usize, _: usize);
        fn NtUserSetWindowWord(_: usize, _: usize, _: usize);
        fn NtUserGetClipboardFormatName(_: usize, _: usize, _: usize);
        fn NtUserRealInternalGetMessage(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserCreateLocalMemHandle(_: usize, _: usize, _: usize, _: usize);
        fn NtUserAttachThreadInput(_: usize, _: usize, _: usize);
        fn NtGdiCreateHalftonePalette(_: usize);
        fn NtUserPaintMenuBar(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserSetKeyboardState(_: usize);
        fn NtGdiCombineTransform(_: usize, _: usize, _: usize);
        fn NtUserCreateAcceleratorTable(_: usize, _: usize);
        fn NtUserGetCursorFrameInfo(_: usize, _: usize, _: usize, _: usize);
        fn NtUserGetAltTabInfo(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserGetCaretBlinkTime();
        fn NtGdiQueryFontAssocInfo(_: usize);
        fn NtUserProcessConnect(_: usize, _: usize, _: usize);
        fn NtUserEnumDisplayDevices(_: usize, _: usize, _: usize, _: usize);
        fn NtUserEmptyClipboard();
        fn NtUserGetClipboardData(_: usize, _: usize);
        fn NtUserRemoveMenu(_: usize, _: usize, _: usize);
        fn NtGdiSetBoundsRect(_: usize, _: usize, _: usize);
        fn NtUserSetInformationProcess(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetBitmapDimension(_: usize, _: usize);
        fn NtUserConvertMemHandle(_: usize, _: usize);
        fn NtUserDestroyAcceleratorTable(_: usize);
        fn NtUserGetGUIThreadInfo(_: usize, _: usize);
        fn NtGdiCloseFigure(_: usize);
        fn NtUserSetWindowsHookAW(_: usize, _: usize, _: usize);
        fn NtUserSetMenuDefaultItem(_: usize, _: usize, _: usize);
        fn NtUserCheckMenuItem(_: usize, _: usize, _: usize);
        fn NtUserSetWinEventHook(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserUnhookWinEvent(_: usize);
        fn NtGdiSetupPublicCFONT(_: usize, _: usize, _: usize);
        fn NtUserLockWindowUpdate(_: usize);
        fn NtUserSetSystemMenu(_: usize, _: usize);
        fn NtUserThunkedMenuInfo(_: usize, _: usize);
        fn NtGdiBeginPath(_: usize);
        fn NtGdiEndPath(_: usize);
        fn NtGdiFillPath(_: usize);
        fn NtUserCallHwnd(_: usize, _: usize);
        fn NtUserDdeInitialize(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserModifyUserStartupInfoFlags(_: usize, _: usize);
        fn NtUserCountClipboardFormats();
        fn NtGdiAddFontMemResourceEx(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiEqualRgn(_: usize, _: usize);
        fn NtGdiGetSystemPaletteUse(_: usize);
        fn NtGdiRemoveFontMemResourceEx(_: usize);
        fn NtUserEnumDisplaySettings(_: usize, _: usize, _: usize, _: usize);
        fn NtUserPaintDesktop(_: usize);
        fn NtGdiExtEscape(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiSetBitmapDimension(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiSetFontEnumeration(_: usize);
        fn NtUserChangeClipboardChain(_: usize, _: usize);
        fn NtUserResolveDesktop(_: usize, _: usize, _: usize, _: usize);
        fn NtUserSetClipboardViewer(_: usize);
        fn NtUserShowWindowAsync(_: usize, _: usize);
        fn NtUserSetConsoleReserveKeys(_: usize, _: usize);
        fn NtGdiCreateColorSpace(_: usize);
        fn NtGdiDeleteColorSpace(_: usize);
        fn NtUserActivateKeyboardLayout(_: usize, _: usize);
        fn NtGdiAbortDoc(_: usize);
        fn NtGdiAbortPath(_: usize);
        fn NtGdiAddEmbFontToDC(_: usize, _: usize);
        fn NtGdiAddFontResourceW(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiAddRemoteFontToDC(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiAddRemoteMMInstanceToDC(_: usize, _: usize, _: usize);
        fn NtGdiAngleArc(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiAnyLinkedFonts();
        fn NtGdiArcInternal(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiBRUSHOBJ_DeleteRbrush(_: usize, _: usize);
        fn NtGdiBRUSHOBJ_hGetColorTransform(_: usize);
        fn NtGdiBRUSHOBJ_pvAllocRbrush(_: usize, _: usize);
        fn NtGdiBRUSHOBJ_pvGetRbrush(_: usize);
        fn NtGdiBRUSHOBJ_ulGetBrushColor(_: usize);
        fn NtGdiCLIPOBJ_bEnum(_: usize, _: usize, _: usize);
        fn NtGdiCLIPOBJ_cEnumStart(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiCLIPOBJ_ppoGetPath(_: usize);
        fn NtGdiCancelDC(_: usize);
        fn NtGdiChangeGhostFont(_: usize, _: usize);
        fn NtGdiCheckBitmapBits(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiClearBitmapAttributes(_: usize, _: usize);
        fn NtGdiClearBrushAttributes(_: usize, _: usize);
        fn NtGdiColorCorrectPalette(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiConvertMetafileRect(_: usize, _: usize);
        fn NtGdiCreateColorTransform(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiCreateEllipticRgn(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiCreateHatchBrushInternal(_: usize, _: usize, _: usize);
        fn NtGdiCreateMetafileDC(_: usize);
        fn NtGdiCreateRoundRectRgn(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiCreateServerMetaFile(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiD3dContextCreate(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiD3dContextDestroy(_: usize);
        fn NtGdiD3dContextDestroyAll(_: usize);
        fn NtGdiD3dValidateTextureStageState(_: usize);
        fn NtGdiDdAddAttachedSurface(_: usize, _: usize, _: usize);
        fn NtGdiDdAlphaBlt(_: usize, _: usize, _: usize);
        fn NtGdiDdAttachSurface(_: usize, _: usize);
        fn NtGdiDdBeginMoCompFrame(_: usize, _: usize);
        fn NtGdiDdCanCreateD3DBuffer(_: usize, _: usize);
        fn NtGdiDdColorControl(_: usize, _: usize);
        fn NtGdiDdCreateD3DBuffer(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiDdCreateDirectDrawObject(_: usize);
        fn NtGdiDdCreateMoComp(_: usize, _: usize);
        fn NtGdiDdDeleteDirectDrawObject(_: usize);
        fn NtGdiDdDestroyD3DBuffer(_: usize);
        fn NtGdiDdDestroyMoComp(_: usize, _: usize);
        fn NtGdiDdEndMoCompFrame(_: usize, _: usize);
        fn NtGdiDdFlip(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiDdFlipToGDISurface(_: usize, _: usize);
        fn NtGdiDdGetAvailDriverMemory(_: usize, _: usize);
        fn NtGdiDdGetBltStatus(_: usize, _: usize);
        fn NtGdiDdGetDC(_: usize, _: usize);
        fn NtGdiDdGetDriverInfo(_: usize, _: usize);
        fn NtGdiDdGetDriverState(_: usize);
        fn NtGdiDdGetDxHandle(_: usize, _: usize, _: usize);
        fn NtGdiDdGetFlipStatus(_: usize, _: usize);
        fn NtGdiDdGetInternalMoCompInfo(_: usize, _: usize);
        fn NtGdiDdGetMoCompBuffInfo(_: usize, _: usize);
        fn NtGdiDdGetMoCompFormats(_: usize, _: usize);
        fn NtGdiDdGetMoCompGuids(_: usize, _: usize);
        fn NtGdiDdGetScanLine(_: usize, _: usize);
        fn NtGdiDdLock(_: usize, _: usize, _: usize);
        fn NtGdiDdQueryDirectDrawObject(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiDdQueryMoCompStatus(_: usize, _: usize);
        fn NtGdiDdReenableDirectDrawObject(_: usize, _: usize);
        fn NtGdiDdReleaseDC(_: usize);
        fn NtGdiDdRenderMoComp(_: usize, _: usize);
        fn NtGdiDdSetColorKey(_: usize, _: usize);
        fn NtGdiDdSetExclusiveMode(_: usize, _: usize);
        fn NtGdiDdSetGammaRamp(_: usize, _: usize, _: usize);
        fn NtGdiDdSetOverlayPosition(_: usize, _: usize, _: usize);
        fn NtGdiDdUnattachSurface(_: usize, _: usize);
        fn NtGdiDdUnlock(_: usize, _: usize);
        fn NtGdiDdUpdateOverlay(_: usize, _: usize, _: usize);
        fn NtGdiDdWaitForVerticalBlank(_: usize, _: usize);
        fn NtGdiDeleteColorTransform(_: usize, _: usize);
        fn NtGdiDescribePixelFormat(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiDoBanding(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiDrawEscape(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiDvpAcquireNotification(_: usize, _: usize, _: usize);
        fn NtGdiDvpCanCreateVideoPort(_: usize, _: usize);
        fn NtGdiDvpColorControl(_: usize, _: usize);
        fn NtGdiDvpCreateVideoPort(_: usize, _: usize);
        fn NtGdiDvpDestroyVideoPort(_: usize, _: usize);
        fn NtGdiDvpFlipVideoPort(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiDvpGetVideoPortBandwidth(_: usize, _: usize);
        fn NtGdiDvpGetVideoPortConnectInfo(_: usize, _: usize);
        fn NtGdiDvpGetVideoPortField(_: usize, _: usize);
        fn NtGdiDvpGetVideoPortFlipStatus(_: usize, _: usize);
        fn NtGdiDvpGetVideoPortInputFormats(_: usize, _: usize);
        fn NtGdiDvpGetVideoPortLine(_: usize, _: usize);
        fn NtGdiDvpGetVideoPortOutputFormats(_: usize, _: usize);
        fn NtGdiDvpGetVideoSignalStatus(_: usize, _: usize);
        fn NtGdiDvpReleaseNotification(_: usize, _: usize);
        fn NtGdiDvpUpdateVideoPort(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiDvpWaitForVideoPortSync(_: usize, _: usize);
        fn NtGdiDxgGenericThunk(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiEllipse(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiEnableEudc(_: usize);
        fn NtGdiEndDoc(_: usize);
        fn NtGdiEndPage(_: usize);
        fn NtGdiEngAlphaBlend(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiEngAssociateSurface(_: usize, _: usize, _: usize);
        fn NtGdiEngBitBlt(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiEngCheckAbort(_: usize);
        fn NtGdiEngComputeGlyphSet(_: usize, _: usize, _: usize);
        fn NtGdiEngCopyBits(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiEngCreateBitmap(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiEngCreateClip();
        fn NtGdiEngCreateDeviceBitmap(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiEngCreateDeviceSurface(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiEngCreatePalette(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiEngDeleteClip(_: usize);
        fn NtGdiEngDeletePalette(_: usize);
        fn NtGdiEngDeletePath(_: usize);
        fn NtGdiEngDeleteSurface(_: usize);
        fn NtGdiEngEraseSurface(_: usize, _: usize, _: usize);
        fn NtGdiEngFillPath(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiEngGradientFill(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiEngLineTo(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiEngLockSurface(_: usize);
        fn NtGdiEngMarkBandingSurface(_: usize);
        fn NtGdiEngPaint(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiEngPlgBlt(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiEngStretchBlt(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiEngStretchBltROP(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiEngStrokeAndFillPath(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiEngStrokePath(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiEngTextOut(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiEngTransparentBlt(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiEngUnlockSurface(_: usize);
        fn NtGdiEnumObjects(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiEudcLoadUnloadLink(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiExtFloodFill(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiFONTOBJ_cGetAllGlyphHandles(_: usize, _: usize);
        fn NtGdiFONTOBJ_cGetGlyphs(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiFONTOBJ_pQueryGlyphAttrs(_: usize, _: usize);
        fn NtGdiFONTOBJ_pfdg(_: usize);
        fn NtGdiFONTOBJ_pifi(_: usize);
        fn NtGdiFONTOBJ_pvTrueTypeFontFile(_: usize, _: usize);
        fn NtGdiFONTOBJ_pxoGetXform(_: usize);
        fn NtGdiFONTOBJ_vGetInfo(_: usize, _: usize, _: usize);
        fn NtGdiFlattenPath(_: usize);
        fn NtGdiFontIsLinked(_: usize);
        fn NtGdiForceUFIMapping(_: usize, _: usize);
        fn NtGdiFrameRgn(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiFullscreenControl(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetBoundsRect(_: usize, _: usize, _: usize);
        fn NtGdiGetCharABCWidthsW(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetCharacterPlacementW(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetColorAdjustment(_: usize, _: usize);
        fn NtGdiGetColorSpaceforBitmap(_: usize);
        fn NtGdiGetDeviceCaps(_: usize, _: usize);
        fn NtGdiGetDeviceCapsAll(_: usize, _: usize);
        fn NtGdiGetDeviceGammaRamp(_: usize, _: usize);
        fn NtGdiGetDeviceWidth(_: usize);
        fn NtGdiGetDhpdev(_: usize);
        fn NtGdiGetETM(_: usize, _: usize);
        fn NtGdiGetEmbUFI(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetEmbedFonts();
        fn NtGdiGetEudcTimeStampEx(_: usize, _: usize, _: usize);
        fn NtGdiGetFontResourceInfoInternalW(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetFontUnicodeRanges(_: usize, _: usize);
        fn NtGdiGetGlyphIndicesW(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetGlyphIndicesWInternal(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetGlyphOutline(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetKerningPairs(_: usize, _: usize, _: usize);
        fn NtGdiGetLinkedUFIs(_: usize, _: usize, _: usize);
        fn NtGdiGetMiterLimit(_: usize, _: usize);
        fn NtGdiGetMonitorID(_: usize, _: usize, _: usize);
        fn NtGdiGetObjectBitmapHandle(_: usize, _: usize);
        fn NtGdiGetPath(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetPerBandInfo(_: usize, _: usize);
        fn NtGdiGetRealizationInfo(_: usize, _: usize, _: usize);
        fn NtGdiGetServerMetaFileBits(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetSpoolMessage(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetStats(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetStringBitmapW(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetTextExtentExW(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetUFI(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetUFIPathname(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGradientFill(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiHT_Get8BPPFormatPalette(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiHT_Get8BPPMaskPalette(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiIcmBrushInfo(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiInit();
        fn NtGdiInitSpool();
        fn NtGdiMakeFontDir(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiMakeInfoDC(_: usize, _: usize);
        fn NtGdiMakeObjectUnXferable();
        fn NtGdiMakeObjectXferable(_: usize, _: usize);
        fn NtGdiMirrorWindowOrg(_: usize);
        fn NtGdiMonoBitmap(_: usize);
        fn NtGdiMoveTo(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiOffsetClipRgn(_: usize, _: usize, _: usize);
        fn NtGdiPATHOBJ_bEnum(_: usize, _: usize);
        fn NtGdiPATHOBJ_bEnumClipLines(_: usize, _: usize, _: usize);
        fn NtGdiPATHOBJ_vEnumStart(_: usize);
        fn NtGdiPATHOBJ_vEnumStartClipLines(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiPATHOBJ_vGetBounds(_: usize, _: usize);
        fn NtGdiPathToRegion(_: usize);
        fn NtGdiPlgBlt(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiPolyDraw(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiPolyTextOutW(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiPtInRegion(_: usize, _: usize, _: usize);
        fn NtGdiPtVisible(_: usize, _: usize, _: usize);
        fn NtGdiQueryFonts(_: usize, _: usize, _: usize);
        fn NtGdiRemoveFontResourceW(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiRemoveMergeFont(_: usize, _: usize);
        fn NtGdiResetDC(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiResizePalette(_: usize, _: usize);
        fn NtGdiRoundRect(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiSTROBJ_bEnum(_: usize, _: usize, _: usize);
        fn NtGdiSTROBJ_bEnumPositionsOnly(_: usize, _: usize, _: usize);
        fn NtGdiSTROBJ_bGetAdvanceWidths(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiSTROBJ_dwGetCodePage(_: usize);
        fn NtGdiSTROBJ_vEnumStart(_: usize);
        fn NtGdiScaleViewportExtEx(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiScaleWindowExtEx(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiSelectBrush(_: usize, _: usize);
        fn NtGdiSelectClipPath(_: usize, _: usize);
        fn NtGdiSelectPen(_: usize, _: usize);
        fn NtGdiSetBitmapAttributes(_: usize, _: usize);
        fn NtGdiSetBrushAttributes(_: usize, _: usize);
        fn NtGdiSetColorAdjustment(_: usize, _: usize);
        fn NtGdiSetColorSpace(_: usize, _: usize);
        fn NtGdiSetDeviceGammaRamp(_: usize, _: usize);
        fn NtGdiSetFontXform(_: usize, _: usize, _: usize);
        fn NtGdiSetIcmMode(_: usize, _: usize, _: usize);
        fn NtGdiSetLinkedUFIs(_: usize, _: usize, _: usize);
        fn NtGdiSetMagicColors(_: usize, _: usize, _: usize);
        fn NtGdiSetPUMPDOBJ(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiSetPixelFormat(_: usize, _: usize);
        fn NtGdiSetRectRgn(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiSetSizeDevice(_: usize, _: usize, _: usize);
        fn NtGdiSetSystemPaletteUse(_: usize, _: usize);
        fn NtGdiSetTextJustification(_: usize, _: usize, _: usize);
        fn NtGdiStartDoc(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiStartPage(_: usize);
        fn NtGdiStrokeAndFillPath(_: usize);
        fn NtGdiStrokePath(_: usize);
        fn NtGdiSwapBuffers(_: usize);
        fn NtGdiTransparentBlt(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiUMPDEngFreeUserMem(_: usize);
        fn NtGdiUnloadPrinterDriver(_: usize, _: usize);
        fn NtGdiUnmapMemFont(_: usize);
        fn NtGdiUpdateColors(_: usize);
        fn NtGdiUpdateTransform(_: usize);
        fn NtGdiWidenPath(_: usize);
        fn NtGdiXFORMOBJ_bApplyXform(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiXFORMOBJ_iGetXform(_: usize, _: usize);
        fn NtGdiXLATEOBJ_cGetPalette(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiXLATEOBJ_hGetColorTransform(_: usize);
        fn NtGdiXLATEOBJ_iXlate(_: usize, _: usize);
        fn NtUserAssociateInputContext(_: usize, _: usize, _: usize);
        fn NtUserBlockInput(_: usize);
        fn NtUserBuildHimcList(_: usize, _: usize, _: usize, _: usize);
        fn NtUserBuildPropList(_: usize, _: usize, _: usize, _: usize);
        fn NtUserCallHwndOpt(_: usize, _: usize);
        fn NtUserChangeDisplaySettings(_: usize, _: usize, _: usize, _: usize);
        fn NtUserChildWindowFromPointEx(_: usize, _: usize, _: usize, _: usize);
        fn NtUserClipCursor(_: usize);
        fn NtUserCreateDesktop(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserCreateInputContext(_: usize);
        fn NtUserCreateWindowStation(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserCtxDisplayIOCtl(_: usize, _: usize, _: usize);
        fn NtUserDdeGetQualityOfService(_: usize, _: usize, _: usize);
        fn NtUserDdeSetQualityOfService(_: usize, _: usize, _: usize);
        fn NtUserDestroyInputContext(_: usize);
        fn NtUserDisableThreadIme(_: usize);
        fn NtUserDragDetect(_: usize, _: usize, _: usize);
        fn NtUserDragObject(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserDrawAnimatedRects(_: usize, _: usize, _: usize, _: usize);
        fn NtUserDrawCaption(_: usize, _: usize, _: usize, _: usize);
        fn NtUserDrawCaptionTemp(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserDrawMenuBarTemp(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserEndMenu();
        fn NtUserEvent(_: usize);
        fn NtUserFlashWindowEx(_: usize);
        fn NtUserGetAppImeLevel(_: usize);
        fn NtUserGetCaretPos(_: usize);
        fn NtUserGetClipCursor(_: usize);
        fn NtUserGetClipboardViewer();
        fn NtUserGetComboBoxInfo(_: usize, _: usize);
        fn NtUserGetCursorInfo(_: usize);
        fn NtUserGetGuiResources(_: usize, _: usize);
        fn NtUserGetImeHotKey(_: usize, _: usize, _: usize, _: usize);
        fn NtUserGetImeInfoEx(_: usize, _: usize);
        fn NtUserGetInternalWindowPos(_: usize, _: usize, _: usize);
        fn NtUserGetKeyNameText(_: usize, _: usize, _: usize);
        fn NtUserGetKeyboardLayoutName(_: usize);
        fn NtUserGetLayeredWindowAttributes(_: usize, _: usize, _: usize, _: usize);
        fn NtUserGetListBoxInfo(_: usize);
        fn NtUserGetMenuIndex(_: usize, _: usize);
        fn NtUserGetMenuItemRect(_: usize, _: usize, _: usize, _: usize);
        fn NtUserGetMouseMovePointsEx(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserGetPriorityClipboardFormat(_: usize, _: usize);
        fn NtUserGetRawInputBuffer(_: usize, _: usize, _: usize);
        fn NtUserGetRawInputData(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserGetRawInputDeviceInfo(_: usize, _: usize, _: usize, _: usize);
        fn NtUserGetRawInputDeviceList(_: usize, _: usize, _: usize);
        fn NtUserGetRegisteredRawInputDevices(_: usize, _: usize, _: usize);
        fn NtUserGetWOWClass(_: usize, _: usize);
        fn NtUserHardErrorControl(_: usize, _: usize, _: usize);
        fn NtUserHiliteMenuItem(_: usize, _: usize, _: usize, _: usize);
        fn NtUserImpersonateDdeClientWindow(_: usize, _: usize);
        fn NtUserInitTask(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserInitialize(_: usize, _: usize, _: usize);
        fn NtUserInitializeClientPfnArrays(_: usize, _: usize, _: usize, _: usize);
        fn NtUserLoadKeyboardLayoutEx(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserLockWindowStation(_: usize);
        fn NtUserLockWorkStation();
        fn NtUserMNDragLeave();
        fn NtUserMNDragOver(_: usize, _: usize);
        fn NtUserMenuItemFromPoint(_: usize, _: usize, _: usize, _: usize);
        fn NtUserMinMaximize(_: usize, _: usize, _: usize);
        fn NtUserNotifyIMEStatus(_: usize, _: usize, _: usize);
        fn NtUserOpenInputDesktop(_: usize, _: usize, _: usize);
        fn NtUserPrintWindow(_: usize, _: usize, _: usize);
        fn NtUserQueryInformationThread(_: usize, _: usize, _: usize, _: usize);
        fn NtUserQueryInputContext(_: usize, _: usize);
        fn NtUserQuerySendMessage(_: usize);
        fn NtUserRealChildWindowFromPoint(_: usize, _: usize, _: usize);
        fn NtUserRealWaitMessageEx(_: usize, _: usize);
        fn NtUserRegisterHotKey(_: usize, _: usize, _: usize, _: usize);
        fn NtUserRegisterRawInputDevices(_: usize, _: usize, _: usize);
        fn NtUserRegisterTasklist(_: usize);
        fn NtUserRegisterUserApiHook(_: usize, _: usize, _: usize, _: usize);
        fn NtUserRemoteConnect(_: usize, _: usize, _: usize);
        fn NtUserRemoteRedrawRectangle(_: usize, _: usize, _: usize, _: usize);
        fn NtUserRemoteRedrawScreen();
        fn NtUserRemoteStopScreenUpdates();
        fn NtUserResolveDesktopForWOW(_: usize);
        fn NtUserSetAppImeLevel(_: usize, _: usize);
        fn NtUserSetClassWord(_: usize, _: usize, _: usize);
        fn NtUserSetCursorContents(_: usize, _: usize);
        fn NtUserSetImeHotKey(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserSetImeInfoEx(_: usize);
        fn NtUserSetImeOwnerWindow(_: usize, _: usize);
        fn NtUserSetInternalWindowPos(_: usize, _: usize, _: usize, _: usize);
        fn NtUserSetLayeredWindowAttributes(_: usize, _: usize, _: usize, _: usize);
        fn NtUserSetLogonNotifyWindow(_: usize);
        fn NtUserSetMenu(_: usize, _: usize, _: usize);
        fn NtUserSetMenuContextHelpId(_: usize, _: usize);
        fn NtUserSetMenuFlagRtoL(_: usize);
        fn NtUserSetObjectInformation(_: usize, _: usize, _: usize, _: usize);
        fn NtUserSetShellWindowEx(_: usize, _: usize);
        fn NtUserSetSysColors(_: usize, _: usize, _: usize, _: usize);
        fn NtUserSetSystemCursor(_: usize, _: usize);
        fn NtUserSetSystemTimer(_: usize, _: usize, _: usize, _: usize);
        fn NtUserSetThreadLayoutHandles(_: usize, _: usize);
        fn NtUserSetWindowStationUser(_: usize, _: usize, _: usize, _: usize);
        fn NtUserSoundSentry();
        fn NtUserSwitchDesktop(_: usize);
        fn NtUserTestForInteractiveUser(_: usize);
        fn NtUserTrackPopupMenuEx(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserUnloadKeyboardLayout(_: usize);
        fn NtUserUnlockWindowStation(_: usize);
        fn NtUserUnregisterHotKey(_: usize, _: usize);
        fn NtUserUnregisterUserApiHook();
        fn NtUserUpdateInputContext(_: usize, _: usize, _: usize);
        fn NtUserUpdateInstance(_: usize, _: usize, _: usize);
        fn NtUserUpdateLayeredWindow(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserUpdatePerUserSystemParameters(_: usize, _: usize);
        fn NtUserUserHandleGrantAccess(_: usize, _: usize, _: usize);
        fn NtUserValidateHandleSecure(_: usize);
        fn NtUserWaitForInputIdle(_: usize, _: usize, _: usize);
        fn NtUserWaitForMsgAndEvent(_: usize);
        fn NtUserSetClassLongPtr(_: usize, _: usize, _: usize, _: usize);
        fn NtUserSetWindowLongPtr(_: usize, _: usize, _: usize, _: usize);
        fn NtUserWin32PoolAllocationStats(_: usize, _: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtUserYieldTask();
        fn NtDxEngGetRedirectionBitmap(_: usize);
        fn NtGdiDdDDICreateDCFromMemory(_: usize);
        fn NtGdiDdDDIDestroyDCFromMemory(_: usize);
        fn NtGdiGetFontFamilyInfo(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiOffsetViewportOrgEx(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiOffsetWindowOrgEx(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiSetViewportOrgEx(_: usize, _: usize, _: usize, _: usize);
        fn NtGdiSetWindowOrgEx(_: usize, _: usize, _: usize, _: usize);
        fn NtUserDbgWin32HeapFail(_: usize, _: usize);
        fn NtUserDbgWin32HeapStat(_: usize, _: usize);
        fn NtUserGetMonitorInfo(_: usize, _: usize);
        fn NtUserMonitorFromPoint(_: usize, _: usize, _: usize);
        fn NtUserMonitorFromRect(_: usize, _: usize);
        fn NtUserMonitorFromWindow(_: usize, _: usize);
        fn NtUserSetDbgTag(_: usize, _: usize);
        fn NtUserSetDbgTagCount(_: usize);
        fn NtUserSetRipFlags(_: usize);
        fn NtUserSetScrollBarInfo(_: usize, _: usize, _: usize);
        fn NtGdiDdDDICheckExclusiveOwnership();
        fn NtGdiDdDDICreateAllocation(_: usize);
        fn NtGdiDdDDICheckMonitorPowerState(_: usize);
        fn NtGdiDdDDICheckOcclusion(_: usize);
        fn NtGdiDdDDICloseAdapter(_: usize);
        fn NtGdiDdDDICreateContext(_: usize);
        fn NtGdiDdDDICreateDevice(_: usize);
        fn NtGdiDdDDICreateOverlay(_: usize);
        fn NtGdiDdDDICreateSynchronizationObject(_: usize);
        fn NtGdiDdDDIWaitForVerticalBlankEvent(_: usize);
        fn NtGdiDdDDIWaitForIdle(_: usize);
        fn NtGdiDdDDIUpdateOverlay(_: usize);
        fn NtGdiDdDDIUnlock(_: usize);
        fn NtGdiDdDDIDestroyAllocation(_: usize);
        fn NtGdiDdDDIDestroyContext(_: usize);
        fn NtGdiDdDDIDestroyDevice(_: usize);
        fn NtGdiDdDDIDestroyOverlay(_: usize);
        fn NtGdiDdDDIDestroySynchronizationObject(_: usize);
        fn NtGdiDdDDIEscape(_: usize);
        fn NtGdiDdDDIFlipOverlay(_: usize);
        fn NtGdiDdDDIGetContextSchedulingPriority(_: usize);
        fn NtGdiDdDDIGetDeviceState(_: usize);
        fn NtGdiDdDDIGetDisplayModeList(_: usize);
        fn NtGdiDdDDIGetMultisampleMethodList(_: usize);
        fn NtGdiDdDDIGetPresentHistory(_: usize);
        fn NtGdiDdDDIGetProcessSchedulingPriorityClass(_: usize, _: usize);
        fn NtGdiDdDDIGetRuntimeData(_: usize);
        fn NtGdiDdDDIGetScanLine(_: usize);
        fn NtGdiDdDDIGetSharedPrimaryHandle(_: usize);
        fn NtGdiDdDDIInvalidateActiveVidPn(_: usize);
        fn NtGdiDdDDILock(_: usize);
        fn NtGdiDdDDIOpenAdapterFromDeviceName(_: usize);
        fn NtGdiDdDDIOpenAdapterFromGdiDisplayName(_: usize);
        fn NtGdiDdDDIOpenAdapterFromHdc(_: usize);
        fn NtGdiDdDDIOpenResource(_: usize);
        fn NtGdiDdDDIPollDisplayChildren(_: usize);
        fn NtGdiDdDDIPresent(_: usize);
        fn NtGdiDdDDIQueryAdapterInfo(_: usize);
        fn NtGdiDdDDIQueryAllocationResidency(_: usize);
        fn NtGdiDdDDIQueryResourceInfo(_: usize);
        fn NtGdiDdDDIQueryStatistics(_: usize);
        fn NtGdiDdDDIReleaseProcessVidPnSourceOwners(_: usize);
        fn NtGdiDdDDIRender(_: usize);
        fn NtGdiDdDDISetAllocationPriority(_: usize);
        fn NtGdiDdDDISetContextSchedulingPriority(_: usize);
        fn NtGdiDdDDISetDisplayMode(_: usize);
        fn NtGdiDdDDISetDisplayPrivateDriverFormat(_: usize);
        fn NtGdiDdDDISetGammaRamp(_: usize);
        fn NtGdiDdDDISetProcessSchedulingPriorityClass(_: usize, _: usize);
        fn NtGdiDdDDISetQueuedLimit(_: usize);
        fn NtGdiDdDDISetVidPnSourceOwner(_: usize);
        fn NtGdiDdDDISharedPrimaryLockNotification(_: usize);
        fn NtGdiDdDDISharedPrimaryUnLockNotification(_: usize);
        fn NtGdiDdDDISignalSynchronizationObject(_: usize);
        fn NtGdiDdDDIWaitForSynchronizationObject(_: usize);
        fn NtGdiGetFontFileData(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetFontFileInfo(_: usize, _: usize, _: usize, _: usize, _: usize);
        fn NtGdiGetFontRealizationInfo(_: usize, _: usize);
    }

    #[no_mangle]
    pub static mut Win32kSSPT: [u8; W32K_SYSCALL_COUNT_64] = [
        (1 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (7 * core::mem::size_of::<usize>()) as u8,
        (11 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (7 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (7 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (16 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (12 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (9 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (8 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (11 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (7 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (13 * core::mem::size_of::<usize>()) as u8,
        (7 * core::mem::size_of::<usize>()) as u8,
        (7 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (15 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (7 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (12 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (16 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (9 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (9 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (11 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (7 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (8 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (11 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (7 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (8 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (8 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (7 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (8 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (8 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (10 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (8 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (8 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (8 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (11 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (7 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (11 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (7 * core::mem::size_of::<usize>()) as u8,
        (10 * core::mem::size_of::<usize>()) as u8,
        (9 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (11 * core::mem::size_of::<usize>()) as u8,
        (11 * core::mem::size_of::<usize>()) as u8,
        (13 * core::mem::size_of::<usize>()) as u8,
        (10 * core::mem::size_of::<usize>()) as u8,
        (8 * core::mem::size_of::<usize>()) as u8,
        (10 * core::mem::size_of::<usize>()) as u8,
        (8 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (7 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (7 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (7 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (8 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (7 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (8 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (10 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (8 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (11 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (7 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (11 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (7 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (7 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (12 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (7 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (10 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (6 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (4 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (3 * core::mem::size_of::<usize>()) as u8,
        (0 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (1 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (5 * core::mem::size_of::<usize>()) as u8,
        (2 * core::mem::size_of::<usize>()) as u8,
    ];

    #[no_mangle]
    pub static mut Win32kServiceTable: W32K_SERVICE_TABLE<W32K_SYSCALL_COUNT_64> = W32K_SERVICE_TABLE {
        Base: [
            NtUserGetThreadState as SSDTEntry,
            NtUserPeekMessage as SSDTEntry,
            NtUserCallOneParam as SSDTEntry,
            NtUserGetKeyState as SSDTEntry,
            NtUserInvalidateRect as SSDTEntry,
            NtUserCallNoParam as SSDTEntry,
            NtUserGetMessage as SSDTEntry,
            NtUserMessageCall as SSDTEntry,
            NtGdiBitBlt as SSDTEntry,
            NtGdiGetCharSet as SSDTEntry,
            NtUserGetDC as SSDTEntry,
            NtGdiSelectBitmap as SSDTEntry,
            NtUserWaitMessage as SSDTEntry,
            NtUserTranslateMessage as SSDTEntry,
            NtUserPostMessage as SSDTEntry,
            NtUserQueryWindow as SSDTEntry,
            NtUserTranslateAccelerator as SSDTEntry,
            NtGdiFlush as SSDTEntry,
            NtUserRedrawWindow as SSDTEntry,
            NtUserWindowFromPoint as SSDTEntry,
            NtUserCallMsgFilter as SSDTEntry,
            NtUserValidateTimerCallback as SSDTEntry,
            NtUserBeginPaint as SSDTEntry,
            NtUserSetTimer as SSDTEntry,
            NtUserEndPaint as SSDTEntry,
            NtUserSetCursor as SSDTEntry,
            NtUserKillTimer as SSDTEntry,
            NtUserBuildHwndList as SSDTEntry,
            NtUserSelectPalette as SSDTEntry,
            NtUserCallNextHookEx as SSDTEntry,
            NtUserHideCaret as SSDTEntry,
            NtGdiIntersectClipRect as SSDTEntry,
            NtUserCallHwndLock as SSDTEntry,
            NtUserGetProcessWindowStation as SSDTEntry,
            NtGdiDeleteObjectApp as SSDTEntry,
            NtUserSetWindowPos as SSDTEntry,
            NtUserShowCaret as SSDTEntry,
            NtUserEndDeferWindowPosEx as SSDTEntry,
            NtUserCallHwndParamLock as SSDTEntry,
            NtUserVkKeyScanEx as SSDTEntry,
            NtGdiSetDIBitsToDeviceInternal as SSDTEntry,
            NtUserCallTwoParam as SSDTEntry,
            NtGdiGetRandomRgn as SSDTEntry,
            NtUserCopyAcceleratorTable as SSDTEntry,
            NtUserNotifyWinEvent as SSDTEntry,
            NtGdiExtSelectClipRgn as SSDTEntry,
            NtUserIsClipboardFormatAvailable as SSDTEntry,
            NtUserSetScrollInfo as SSDTEntry,
            NtGdiStretchBlt as SSDTEntry,
            NtUserCreateCaret as SSDTEntry,
            NtGdiRectVisible as SSDTEntry,
            NtGdiCombineRgn as SSDTEntry,
            NtGdiGetDCObject as SSDTEntry,
            NtUserDispatchMessage as SSDTEntry,
            NtUserRegisterWindowMessage as SSDTEntry,
            NtGdiExtTextOutW as SSDTEntry,
            NtGdiSelectFont as SSDTEntry,
            NtGdiRestoreDC as SSDTEntry,
            NtGdiSaveDC as SSDTEntry,
            NtUserGetForegroundWindow as SSDTEntry,
            NtUserShowScrollBar as SSDTEntry,
            NtUserFindExistingCursorIcon as SSDTEntry,
            NtGdiGetDCDword as SSDTEntry,
            NtGdiGetRegionData as SSDTEntry,
            NtGdiLineTo as SSDTEntry,
            NtUserSystemParametersInfo as SSDTEntry,
            NtGdiGetAppClipBox as SSDTEntry,
            NtUserGetAsyncKeyState as SSDTEntry,
            NtUserGetCPD as SSDTEntry,
            NtUserRemoveProp as SSDTEntry,
            NtGdiDoPalette as SSDTEntry,
            NtGdiPolyPolyDraw as SSDTEntry,
            NtUserSetCapture as SSDTEntry,
            NtUserEnumDisplayMonitors as SSDTEntry,
            NtGdiCreateCompatibleBitmap as SSDTEntry,
            NtUserSetProp as SSDTEntry,
            NtGdiGetTextCharsetInfo as SSDTEntry,
            NtUserSBGetParms as SSDTEntry,
            NtUserGetIconInfo as SSDTEntry,
            NtUserExcludeUpdateRgn as SSDTEntry,
            NtUserSetFocus as SSDTEntry,
            NtGdiExtGetObjectW as SSDTEntry,
            NtUserDeferWindowPos as SSDTEntry,
            NtUserGetUpdateRect as SSDTEntry,
            NtGdiCreateCompatibleDC as SSDTEntry,
            NtUserGetClipboardSequenceNumber as SSDTEntry,
            NtGdiCreatePen as SSDTEntry,
            NtUserShowWindow as SSDTEntry,
            NtUserGetKeyboardLayoutList as SSDTEntry,
            NtGdiPatBlt as SSDTEntry,
            NtUserMapVirtualKeyEx as SSDTEntry,
            NtUserSetWindowLong as SSDTEntry,
            NtGdiHfontCreate as SSDTEntry,
            NtUserMoveWindow as SSDTEntry,
            NtUserPostThreadMessage as SSDTEntry,
            NtUserDrawIconEx as SSDTEntry,
            NtUserGetSystemMenu as SSDTEntry,
            NtGdiDrawStream as SSDTEntry,
            NtUserInternalGetWindowText as SSDTEntry,
            NtUserGetWindowDC as SSDTEntry,
            NtGdiD3dDrawPrimitives2 as SSDTEntry,
            NtGdiInvertRgn as SSDTEntry,
            NtGdiGetRgnBox as SSDTEntry,
            NtGdiGetAndSetDCDword as SSDTEntry,
            NtGdiMaskBlt as SSDTEntry,
            NtGdiGetWidthTable as SSDTEntry,
            NtUserScrollDC as SSDTEntry,
            NtUserGetObjectInformation as SSDTEntry,
            NtGdiCreateBitmap as SSDTEntry,
            NtGdiConsoleTextOut as SSDTEntry,
            NtUserFindWindowEx as SSDTEntry,
            NtGdiPolyPatBlt as SSDTEntry,
            NtUserUnhookWindowsHookEx as SSDTEntry,
            NtGdiGetNearestColor as SSDTEntry,
            NtGdiTransformPoints as SSDTEntry,
            NtGdiGetDCPoint as SSDTEntry,
            NtUserCheckImeHotKey as SSDTEntry,
            NtGdiCreateDIBBrush as SSDTEntry,
            NtGdiGetTextMetricsW as SSDTEntry,
            NtUserCreateWindowEx as SSDTEntry,
            NtUserSetParent as SSDTEntry,
            NtUserGetKeyboardState as SSDTEntry,
            NtUserToUnicodeEx as SSDTEntry,
            NtUserGetControlBrush as SSDTEntry,
            NtUserGetClassName as SSDTEntry,
            NtGdiAlphaBlend as SSDTEntry,
            NtGdiDdBlt as SSDTEntry,
            NtGdiOffsetRgn as SSDTEntry,
            NtUserDefSetText as SSDTEntry,
            NtGdiGetTextFaceW as SSDTEntry,
            NtGdiStretchDIBitsInternal as SSDTEntry,
            NtUserSendInput as SSDTEntry,
            NtUserGetThreadDesktop as SSDTEntry,
            NtGdiCreateRectRgn as SSDTEntry,
            NtGdiGetDIBitsInternal as SSDTEntry,
            NtUserGetUpdateRgn as SSDTEntry,
            NtGdiDeleteClientObj as SSDTEntry,
            NtUserGetIconSize as SSDTEntry,
            NtUserFillWindow as SSDTEntry,
            NtGdiExtCreateRegion as SSDTEntry,
            NtGdiComputeXformCoefficients as SSDTEntry,
            NtUserSetWindowsHookEx as SSDTEntry,
            NtUserNotifyProcessCreate as SSDTEntry,
            NtGdiUnrealizeObject as SSDTEntry,
            NtUserGetTitleBarInfo as SSDTEntry,
            NtGdiRectangle as SSDTEntry,
            NtUserSetThreadDesktop as SSDTEntry,
            NtUserGetDCEx as SSDTEntry,
            NtUserGetScrollBarInfo as SSDTEntry,
            NtGdiGetTextExtent as SSDTEntry,
            NtUserSetWindowFNID as SSDTEntry,
            NtGdiSetLayout as SSDTEntry,
            NtUserCalcMenuBar as SSDTEntry,
            NtUserThunkedMenuItemInfo as SSDTEntry,
            NtGdiExcludeClipRect as SSDTEntry,
            NtGdiCreateDIBSection as SSDTEntry,
            NtGdiGetDCforBitmap as SSDTEntry,
            NtUserDestroyCursor as SSDTEntry,
            NtUserDestroyWindow as SSDTEntry,
            NtUserCallHwndParam as SSDTEntry,
            NtGdiCreateDIBitmapInternal as SSDTEntry,
            NtUserOpenWindowStation as SSDTEntry,
            NtGdiDdDeleteSurfaceObject as SSDTEntry,
            NtGdiEnumFontClose as SSDTEntry,
            NtGdiEnumFontOpen as SSDTEntry,
            NtGdiEnumFontChunk as SSDTEntry,
            NtGdiDdCanCreateSurface as SSDTEntry,
            NtGdiDdCreateSurface as SSDTEntry,
            NtUserSetCursorIconData as SSDTEntry,
            NtGdiDdDestroySurface as SSDTEntry,
            NtUserCloseDesktop as SSDTEntry,
            NtUserOpenDesktop as SSDTEntry,
            NtUserSetProcessWindowStation as SSDTEntry,
            NtUserGetAtomName as SSDTEntry,
            NtGdiDdResetVisrgn as SSDTEntry,
            NtGdiExtCreatePen as SSDTEntry,
            NtGdiCreatePaletteInternal as SSDTEntry,
            NtGdiSetBrushOrg as SSDTEntry,
            NtUserBuildNameList as SSDTEntry,
            NtGdiSetPixel as SSDTEntry,
            NtUserRegisterClassExWOW as SSDTEntry,
            NtGdiCreatePatternBrushInternal as SSDTEntry,
            NtUserGetAncestor as SSDTEntry,
            NtGdiGetOutlineTextMetricsInternalW as SSDTEntry,
            NtGdiSetBitmapBits as SSDTEntry,
            NtUserCloseWindowStation as SSDTEntry,
            NtUserGetDoubleClickTime as SSDTEntry,
            NtUserEnableScrollBar as SSDTEntry,
            NtGdiCreateSolidBrush as SSDTEntry,
            NtUserGetClassInfo as SSDTEntry,
            NtGdiCreateClientObj as SSDTEntry,
            NtUserUnregisterClass as SSDTEntry,
            NtUserDeleteMenu as SSDTEntry,
            NtGdiRectInRegion as SSDTEntry,
            NtUserScrollWindowEx as SSDTEntry,
            NtGdiGetPixel as SSDTEntry,
            NtUserSetClassLong as SSDTEntry,
            NtUserGetMenuBarInfo as SSDTEntry,
            NtGdiDdCreateSurfaceEx as SSDTEntry,
            NtGdiDdCreateSurfaceObject as SSDTEntry,
            NtGdiGetNearestPaletteIndex as SSDTEntry,
            NtGdiDdLockD3D as SSDTEntry,
            NtGdiDdUnlockD3D as SSDTEntry,
            NtGdiGetCharWidthW as SSDTEntry,
            NtUserInvalidateRgn as SSDTEntry,
            NtUserGetClipboardOwner as SSDTEntry,
            NtUserSetWindowRgn as SSDTEntry,
            NtUserBitBltSysBmp as SSDTEntry,
            NtGdiGetCharWidthInfo as SSDTEntry,
            NtUserValidateRect as SSDTEntry,
            NtUserCloseClipboard as SSDTEntry,
            NtUserOpenClipboard as SSDTEntry,
            NtGdiGetStockObject as SSDTEntry,
            NtUserSetClipboardData as SSDTEntry,
            NtUserEnableMenuItem as SSDTEntry,
            NtUserAlterWindowStyle as SSDTEntry,
            NtGdiFillRgn as SSDTEntry,
            NtUserGetWindowPlacement as SSDTEntry,
            NtGdiModifyWorldTransform as SSDTEntry,
            NtGdiGetFontData as SSDTEntry,
            NtUserGetOpenClipboardWindow as SSDTEntry,
            NtUserSetThreadState as SSDTEntry,
            NtGdiOpenDCW as SSDTEntry,
            NtUserTrackMouseEvent as SSDTEntry,
            NtGdiGetTransform as SSDTEntry,
            NtUserDestroyMenu as SSDTEntry,
            NtGdiGetBitmapBits as SSDTEntry,
            NtUserConsoleControl as SSDTEntry,
            NtUserSetActiveWindow as SSDTEntry,
            NtUserSetInformationThread as SSDTEntry,
            NtUserSetWindowPlacement as SSDTEntry,
            NtUserGetControlColor as SSDTEntry,
            NtGdiSetMetaRgn as SSDTEntry,
            NtGdiSetMiterLimit as SSDTEntry,
            NtGdiSetVirtualResolution as SSDTEntry,
            NtGdiGetRasterizerCaps as SSDTEntry,
            NtUserSetWindowWord as SSDTEntry,
            NtUserGetClipboardFormatName as SSDTEntry,
            NtUserRealInternalGetMessage as SSDTEntry,
            NtUserCreateLocalMemHandle as SSDTEntry,
            NtUserAttachThreadInput as SSDTEntry,
            NtGdiCreateHalftonePalette as SSDTEntry,
            NtUserPaintMenuBar as SSDTEntry,
            NtUserSetKeyboardState as SSDTEntry,
            NtGdiCombineTransform as SSDTEntry,
            NtUserCreateAcceleratorTable as SSDTEntry,
            NtUserGetCursorFrameInfo as SSDTEntry,
            NtUserGetAltTabInfo as SSDTEntry,
            NtUserGetCaretBlinkTime as SSDTEntry,
            NtGdiQueryFontAssocInfo as SSDTEntry,
            NtUserProcessConnect as SSDTEntry,
            NtUserEnumDisplayDevices as SSDTEntry,
            NtUserEmptyClipboard as SSDTEntry,
            NtUserGetClipboardData as SSDTEntry,
            NtUserRemoveMenu as SSDTEntry,
            NtGdiSetBoundsRect as SSDTEntry,
            NtUserSetInformationProcess as SSDTEntry,
            NtGdiGetBitmapDimension as SSDTEntry,
            NtUserConvertMemHandle as SSDTEntry,
            NtUserDestroyAcceleratorTable as SSDTEntry,
            NtUserGetGUIThreadInfo as SSDTEntry,
            NtGdiCloseFigure as SSDTEntry,
            NtUserSetWindowsHookAW as SSDTEntry,
            NtUserSetMenuDefaultItem as SSDTEntry,
            NtUserCheckMenuItem as SSDTEntry,
            NtUserSetWinEventHook as SSDTEntry,
            NtUserUnhookWinEvent as SSDTEntry,
            NtGdiSetupPublicCFONT as SSDTEntry,
            NtUserLockWindowUpdate as SSDTEntry,
            NtUserSetSystemMenu as SSDTEntry,
            NtUserThunkedMenuInfo as SSDTEntry,
            NtGdiBeginPath as SSDTEntry,
            NtGdiEndPath as SSDTEntry,
            NtGdiFillPath as SSDTEntry,
            NtUserCallHwnd as SSDTEntry,
            NtUserDdeInitialize as SSDTEntry,
            NtUserModifyUserStartupInfoFlags as SSDTEntry,
            NtUserCountClipboardFormats as SSDTEntry,
            NtGdiAddFontMemResourceEx as SSDTEntry,
            NtGdiEqualRgn as SSDTEntry,
            NtGdiGetSystemPaletteUse as SSDTEntry,
            NtGdiRemoveFontMemResourceEx as SSDTEntry,
            NtUserEnumDisplaySettings as SSDTEntry,
            NtUserPaintDesktop as SSDTEntry,
            NtGdiExtEscape as SSDTEntry,
            NtGdiSetBitmapDimension as SSDTEntry,
            NtGdiSetFontEnumeration as SSDTEntry,
            NtUserChangeClipboardChain as SSDTEntry,
            NtUserResolveDesktop as SSDTEntry,
            NtUserSetClipboardViewer as SSDTEntry,
            NtUserShowWindowAsync as SSDTEntry,
            NtUserSetConsoleReserveKeys as SSDTEntry,
            NtGdiCreateColorSpace as SSDTEntry,
            NtGdiDeleteColorSpace as SSDTEntry,
            NtUserActivateKeyboardLayout as SSDTEntry,
            NtGdiAbortDoc as SSDTEntry,
            NtGdiAbortPath as SSDTEntry,
            NtGdiAddEmbFontToDC as SSDTEntry,
            NtGdiAddFontResourceW as SSDTEntry,
            NtGdiAddRemoteFontToDC as SSDTEntry,
            NtGdiAddRemoteMMInstanceToDC as SSDTEntry,
            NtGdiAngleArc as SSDTEntry,
            NtGdiAnyLinkedFonts as SSDTEntry,
            NtGdiArcInternal as SSDTEntry,
            NtGdiBRUSHOBJ_DeleteRbrush as SSDTEntry,
            NtGdiBRUSHOBJ_hGetColorTransform as SSDTEntry,
            NtGdiBRUSHOBJ_pvAllocRbrush as SSDTEntry,
            NtGdiBRUSHOBJ_pvGetRbrush as SSDTEntry,
            NtGdiBRUSHOBJ_ulGetBrushColor as SSDTEntry,
            NtGdiCLIPOBJ_bEnum as SSDTEntry,
            NtGdiCLIPOBJ_cEnumStart as SSDTEntry,
            NtGdiCLIPOBJ_ppoGetPath as SSDTEntry,
            NtGdiCancelDC as SSDTEntry,
            NtGdiChangeGhostFont as SSDTEntry,
            NtGdiCheckBitmapBits as SSDTEntry,
            NtGdiClearBitmapAttributes as SSDTEntry,
            NtGdiClearBrushAttributes as SSDTEntry,
            NtGdiColorCorrectPalette as SSDTEntry,
            NtGdiConvertMetafileRect as SSDTEntry,
            NtGdiCreateColorTransform as SSDTEntry,
            NtGdiCreateEllipticRgn as SSDTEntry,
            NtGdiCreateHatchBrushInternal as SSDTEntry,
            NtGdiCreateMetafileDC as SSDTEntry,
            NtGdiCreateRoundRectRgn as SSDTEntry,
            NtGdiCreateServerMetaFile as SSDTEntry,
            NtGdiD3dContextCreate as SSDTEntry,
            NtGdiD3dContextDestroy as SSDTEntry,
            NtGdiD3dContextDestroyAll as SSDTEntry,
            NtGdiD3dValidateTextureStageState as SSDTEntry,
            NtGdiDdAddAttachedSurface as SSDTEntry,
            NtGdiDdAlphaBlt as SSDTEntry,
            NtGdiDdAttachSurface as SSDTEntry,
            NtGdiDdBeginMoCompFrame as SSDTEntry,
            NtGdiDdCanCreateD3DBuffer as SSDTEntry,
            NtGdiDdColorControl as SSDTEntry,
            NtGdiDdCreateD3DBuffer as SSDTEntry,
            NtGdiDdCreateDirectDrawObject as SSDTEntry,
            NtGdiDdCreateMoComp as SSDTEntry,
            NtGdiDdDeleteDirectDrawObject as SSDTEntry,
            NtGdiDdDestroyD3DBuffer as SSDTEntry,
            NtGdiDdDestroyMoComp as SSDTEntry,
            NtGdiDdEndMoCompFrame as SSDTEntry,
            NtGdiDdFlip as SSDTEntry,
            NtGdiDdFlipToGDISurface as SSDTEntry,
            NtGdiDdGetAvailDriverMemory as SSDTEntry,
            NtGdiDdGetBltStatus as SSDTEntry,
            NtGdiDdGetDC as SSDTEntry,
            NtGdiDdGetDriverInfo as SSDTEntry,
            NtGdiDdGetDriverState as SSDTEntry,
            NtGdiDdGetDxHandle as SSDTEntry,
            NtGdiDdGetFlipStatus as SSDTEntry,
            NtGdiDdGetInternalMoCompInfo as SSDTEntry,
            NtGdiDdGetMoCompBuffInfo as SSDTEntry,
            NtGdiDdGetMoCompFormats as SSDTEntry,
            NtGdiDdGetMoCompGuids as SSDTEntry,
            NtGdiDdGetScanLine as SSDTEntry,
            NtGdiDdLock as SSDTEntry,
            NtGdiDdQueryDirectDrawObject as SSDTEntry,
            NtGdiDdQueryMoCompStatus as SSDTEntry,
            NtGdiDdReenableDirectDrawObject as SSDTEntry,
            NtGdiDdReleaseDC as SSDTEntry,
            NtGdiDdRenderMoComp as SSDTEntry,
            NtGdiDdSetColorKey as SSDTEntry,
            NtGdiDdSetExclusiveMode as SSDTEntry,
            NtGdiDdSetGammaRamp as SSDTEntry,
            NtGdiDdSetOverlayPosition as SSDTEntry,
            NtGdiDdUnattachSurface as SSDTEntry,
            NtGdiDdUnlock as SSDTEntry,
            NtGdiDdUpdateOverlay as SSDTEntry,
            NtGdiDdWaitForVerticalBlank as SSDTEntry,
            NtGdiDeleteColorTransform as SSDTEntry,
            NtGdiDescribePixelFormat as SSDTEntry,
            NtGdiDoBanding as SSDTEntry,
            NtGdiDrawEscape as SSDTEntry,
            NtGdiDvpAcquireNotification as SSDTEntry,
            NtGdiDvpCanCreateVideoPort as SSDTEntry,
            NtGdiDvpColorControl as SSDTEntry,
            NtGdiDvpCreateVideoPort as SSDTEntry,
            NtGdiDvpDestroyVideoPort as SSDTEntry,
            NtGdiDvpFlipVideoPort as SSDTEntry,
            NtGdiDvpGetVideoPortBandwidth as SSDTEntry,
            NtGdiDvpGetVideoPortConnectInfo as SSDTEntry,
            NtGdiDvpGetVideoPortField as SSDTEntry,
            NtGdiDvpGetVideoPortFlipStatus as SSDTEntry,
            NtGdiDvpGetVideoPortInputFormats as SSDTEntry,
            NtGdiDvpGetVideoPortLine as SSDTEntry,
            NtGdiDvpGetVideoPortOutputFormats as SSDTEntry,
            NtGdiDvpGetVideoSignalStatus as SSDTEntry,
            NtGdiDvpReleaseNotification as SSDTEntry,
            NtGdiDvpUpdateVideoPort as SSDTEntry,
            NtGdiDvpWaitForVideoPortSync as SSDTEntry,
            NtGdiDxgGenericThunk as SSDTEntry,
            NtGdiEllipse as SSDTEntry,
            NtGdiEnableEudc as SSDTEntry,
            NtGdiEndDoc as SSDTEntry,
            NtGdiEndPage as SSDTEntry,
            NtGdiEngAlphaBlend as SSDTEntry,
            NtGdiEngAssociateSurface as SSDTEntry,
            NtGdiEngBitBlt as SSDTEntry,
            NtGdiEngCheckAbort as SSDTEntry,
            NtGdiEngComputeGlyphSet as SSDTEntry,
            NtGdiEngCopyBits as SSDTEntry,
            NtGdiEngCreateBitmap as SSDTEntry,
            NtGdiEngCreateClip as SSDTEntry,
            NtGdiEngCreateDeviceBitmap as SSDTEntry,
            NtGdiEngCreateDeviceSurface as SSDTEntry,
            NtGdiEngCreatePalette as SSDTEntry,
            NtGdiEngDeleteClip as SSDTEntry,
            NtGdiEngDeletePalette as SSDTEntry,
            NtGdiEngDeletePath as SSDTEntry,
            NtGdiEngDeleteSurface as SSDTEntry,
            NtGdiEngEraseSurface as SSDTEntry,
            NtGdiEngFillPath as SSDTEntry,
            NtGdiEngGradientFill as SSDTEntry,
            NtGdiEngLineTo as SSDTEntry,
            NtGdiEngLockSurface as SSDTEntry,
            NtGdiEngMarkBandingSurface as SSDTEntry,
            NtGdiEngPaint as SSDTEntry,
            NtGdiEngPlgBlt as SSDTEntry,
            NtGdiEngStretchBlt as SSDTEntry,
            NtGdiEngStretchBltROP as SSDTEntry,
            NtGdiEngStrokeAndFillPath as SSDTEntry,
            NtGdiEngStrokePath as SSDTEntry,
            NtGdiEngTextOut as SSDTEntry,
            NtGdiEngTransparentBlt as SSDTEntry,
            NtGdiEngUnlockSurface as SSDTEntry,
            NtGdiEnumObjects as SSDTEntry,
            NtGdiEudcLoadUnloadLink as SSDTEntry,
            NtGdiExtFloodFill as SSDTEntry,
            NtGdiFONTOBJ_cGetAllGlyphHandles as SSDTEntry,
            NtGdiFONTOBJ_cGetGlyphs as SSDTEntry,
            NtGdiFONTOBJ_pQueryGlyphAttrs as SSDTEntry,
            NtGdiFONTOBJ_pfdg as SSDTEntry,
            NtGdiFONTOBJ_pifi as SSDTEntry,
            NtGdiFONTOBJ_pvTrueTypeFontFile as SSDTEntry,
            NtGdiFONTOBJ_pxoGetXform as SSDTEntry,
            NtGdiFONTOBJ_vGetInfo as SSDTEntry,
            NtGdiFlattenPath as SSDTEntry,
            NtGdiFontIsLinked as SSDTEntry,
            NtGdiForceUFIMapping as SSDTEntry,
            NtGdiFrameRgn as SSDTEntry,
            NtGdiFullscreenControl as SSDTEntry,
            NtGdiGetBoundsRect as SSDTEntry,
            NtGdiGetCharABCWidthsW as SSDTEntry,
            NtGdiGetCharacterPlacementW as SSDTEntry,
            NtGdiGetColorAdjustment as SSDTEntry,
            NtGdiGetColorSpaceforBitmap as SSDTEntry,
            NtGdiGetDeviceCaps as SSDTEntry,
            NtGdiGetDeviceCapsAll as SSDTEntry,
            NtGdiGetDeviceGammaRamp as SSDTEntry,
            NtGdiGetDeviceWidth as SSDTEntry,
            NtGdiGetDhpdev as SSDTEntry,
            NtGdiGetETM as SSDTEntry,
            NtGdiGetEmbUFI as SSDTEntry,
            NtGdiGetEmbedFonts as SSDTEntry,
            NtGdiGetEudcTimeStampEx as SSDTEntry,
            NtGdiGetFontResourceInfoInternalW as SSDTEntry,
            NtGdiGetFontUnicodeRanges as SSDTEntry,
            NtGdiGetGlyphIndicesW as SSDTEntry,
            NtGdiGetGlyphIndicesWInternal as SSDTEntry,
            NtGdiGetGlyphOutline as SSDTEntry,
            NtGdiGetKerningPairs as SSDTEntry,
            NtGdiGetLinkedUFIs as SSDTEntry,
            NtGdiGetMiterLimit as SSDTEntry,
            NtGdiGetMonitorID as SSDTEntry,
            NtGdiGetObjectBitmapHandle as SSDTEntry,
            NtGdiGetPath as SSDTEntry,
            NtGdiGetPerBandInfo as SSDTEntry,
            NtGdiGetRealizationInfo as SSDTEntry,
            NtGdiGetServerMetaFileBits as SSDTEntry,
            NtGdiGetSpoolMessage as SSDTEntry,
            NtGdiGetStats as SSDTEntry,
            NtGdiGetStringBitmapW as SSDTEntry,
            NtGdiGetTextExtentExW as SSDTEntry,
            NtGdiGetUFI as SSDTEntry,
            NtGdiGetUFIPathname as SSDTEntry,
            NtGdiGradientFill as SSDTEntry,
            NtGdiHT_Get8BPPFormatPalette as SSDTEntry,
            NtGdiHT_Get8BPPMaskPalette as SSDTEntry,
            NtGdiIcmBrushInfo as SSDTEntry,
            NtGdiInit as SSDTEntry,
            NtGdiInitSpool as SSDTEntry,
            NtGdiMakeFontDir as SSDTEntry,
            NtGdiMakeInfoDC as SSDTEntry,
            NtGdiMakeObjectUnXferable as SSDTEntry,
            NtGdiMakeObjectXferable as SSDTEntry,
            NtGdiMirrorWindowOrg as SSDTEntry,
            NtGdiMonoBitmap as SSDTEntry,
            NtGdiMoveTo as SSDTEntry,
            NtGdiOffsetClipRgn as SSDTEntry,
            NtGdiPATHOBJ_bEnum as SSDTEntry,
            NtGdiPATHOBJ_bEnumClipLines as SSDTEntry,
            NtGdiPATHOBJ_vEnumStart as SSDTEntry,
            NtGdiPATHOBJ_vEnumStartClipLines as SSDTEntry,
            NtGdiPATHOBJ_vGetBounds as SSDTEntry,
            NtGdiPathToRegion as SSDTEntry,
            NtGdiPlgBlt as SSDTEntry,
            NtGdiPolyDraw as SSDTEntry,
            NtGdiPolyTextOutW as SSDTEntry,
            NtGdiPtInRegion as SSDTEntry,
            NtGdiPtVisible as SSDTEntry,
            NtGdiQueryFonts as SSDTEntry,
            NtGdiRemoveFontResourceW as SSDTEntry,
            NtGdiRemoveMergeFont as SSDTEntry,
            NtGdiResetDC as SSDTEntry,
            NtGdiResizePalette as SSDTEntry,
            NtGdiRoundRect as SSDTEntry,
            NtGdiSTROBJ_bEnum as SSDTEntry,
            NtGdiSTROBJ_bEnumPositionsOnly as SSDTEntry,
            NtGdiSTROBJ_bGetAdvanceWidths as SSDTEntry,
            NtGdiSTROBJ_dwGetCodePage as SSDTEntry,
            NtGdiSTROBJ_vEnumStart as SSDTEntry,
            NtGdiScaleViewportExtEx as SSDTEntry,
            NtGdiScaleWindowExtEx as SSDTEntry,
            NtGdiSelectBrush as SSDTEntry,
            NtGdiSelectClipPath as SSDTEntry,
            NtGdiSelectPen as SSDTEntry,
            NtGdiSetBitmapAttributes as SSDTEntry,
            NtGdiSetBrushAttributes as SSDTEntry,
            NtGdiSetColorAdjustment as SSDTEntry,
            NtGdiSetColorSpace as SSDTEntry,
            NtGdiSetDeviceGammaRamp as SSDTEntry,
            NtGdiSetFontXform as SSDTEntry,
            NtGdiSetIcmMode as SSDTEntry,
            NtGdiSetLinkedUFIs as SSDTEntry,
            NtGdiSetMagicColors as SSDTEntry,
            NtGdiSetPUMPDOBJ as SSDTEntry,
            NtGdiSetPixelFormat as SSDTEntry,
            NtGdiSetRectRgn as SSDTEntry,
            NtGdiSetSizeDevice as SSDTEntry,
            NtGdiSetSystemPaletteUse as SSDTEntry,
            NtGdiSetTextJustification as SSDTEntry,
            NtGdiStartDoc as SSDTEntry,
            NtGdiStartPage as SSDTEntry,
            NtGdiStrokeAndFillPath as SSDTEntry,
            NtGdiStrokePath as SSDTEntry,
            NtGdiSwapBuffers as SSDTEntry,
            NtGdiTransparentBlt as SSDTEntry,
            NtGdiUMPDEngFreeUserMem as SSDTEntry,
            NtGdiUnloadPrinterDriver as SSDTEntry,
            NtGdiUnmapMemFont as SSDTEntry,
            NtGdiUpdateColors as SSDTEntry,
            NtGdiUpdateTransform as SSDTEntry,
            NtGdiWidenPath as SSDTEntry,
            NtGdiXFORMOBJ_bApplyXform as SSDTEntry,
            NtGdiXFORMOBJ_iGetXform as SSDTEntry,
            NtGdiXLATEOBJ_cGetPalette as SSDTEntry,
            NtGdiXLATEOBJ_hGetColorTransform as SSDTEntry,
            NtGdiXLATEOBJ_iXlate as SSDTEntry,
            NtUserAssociateInputContext as SSDTEntry,
            NtUserBlockInput as SSDTEntry,
            NtUserBuildHimcList as SSDTEntry,
            NtUserBuildPropList as SSDTEntry,
            NtUserCallHwndOpt as SSDTEntry,
            NtUserChangeDisplaySettings as SSDTEntry,
            NtUserChildWindowFromPointEx as SSDTEntry,
            NtUserClipCursor as SSDTEntry,
            NtUserCreateDesktop as SSDTEntry,
            NtUserCreateInputContext as SSDTEntry,
            NtUserCreateWindowStation as SSDTEntry,
            NtUserCtxDisplayIOCtl as SSDTEntry,
            NtUserDdeGetQualityOfService as SSDTEntry,
            NtUserDdeSetQualityOfService as SSDTEntry,
            NtUserDestroyInputContext as SSDTEntry,
            NtUserDisableThreadIme as SSDTEntry,
            NtUserDragDetect as SSDTEntry,
            NtUserDragObject as SSDTEntry,
            NtUserDrawAnimatedRects as SSDTEntry,
            NtUserDrawCaption as SSDTEntry,
            NtUserDrawCaptionTemp as SSDTEntry,
            NtUserDrawMenuBarTemp as SSDTEntry,
            NtUserEndMenu as SSDTEntry,
            NtUserEvent as SSDTEntry,
            NtUserFlashWindowEx as SSDTEntry,
            NtUserGetAppImeLevel as SSDTEntry,
            NtUserGetCaretPos as SSDTEntry,
            NtUserGetClipCursor as SSDTEntry,
            NtUserGetClipboardViewer as SSDTEntry,
            NtUserGetComboBoxInfo as SSDTEntry,
            NtUserGetCursorInfo as SSDTEntry,
            NtUserGetGuiResources as SSDTEntry,
            NtUserGetImeHotKey as SSDTEntry,
            NtUserGetImeInfoEx as SSDTEntry,
            NtUserGetInternalWindowPos as SSDTEntry,
            NtUserGetKeyNameText as SSDTEntry,
            NtUserGetKeyboardLayoutName as SSDTEntry,
            NtUserGetLayeredWindowAttributes as SSDTEntry,
            NtUserGetListBoxInfo as SSDTEntry,
            NtUserGetMenuIndex as SSDTEntry,
            NtUserGetMenuItemRect as SSDTEntry,
            NtUserGetMouseMovePointsEx as SSDTEntry,
            NtUserGetPriorityClipboardFormat as SSDTEntry,
            NtUserGetRawInputBuffer as SSDTEntry,
            NtUserGetRawInputData as SSDTEntry,
            NtUserGetRawInputDeviceInfo as SSDTEntry,
            NtUserGetRawInputDeviceList as SSDTEntry,
            NtUserGetRegisteredRawInputDevices as SSDTEntry,
            NtUserGetWOWClass as SSDTEntry,
            NtUserHardErrorControl as SSDTEntry,
            NtUserHiliteMenuItem as SSDTEntry,
            NtUserImpersonateDdeClientWindow as SSDTEntry,
            NtUserInitTask as SSDTEntry,
            NtUserInitialize as SSDTEntry,
            NtUserInitializeClientPfnArrays as SSDTEntry,
            NtUserLoadKeyboardLayoutEx as SSDTEntry,
            NtUserLockWindowStation as SSDTEntry,
            NtUserLockWorkStation as SSDTEntry,
            NtUserMNDragLeave as SSDTEntry,
            NtUserMNDragOver as SSDTEntry,
            NtUserMenuItemFromPoint as SSDTEntry,
            NtUserMinMaximize as SSDTEntry,
            NtUserNotifyIMEStatus as SSDTEntry,
            NtUserOpenInputDesktop as SSDTEntry,
            NtUserPrintWindow as SSDTEntry,
            NtUserQueryInformationThread as SSDTEntry,
            NtUserQueryInputContext as SSDTEntry,
            NtUserQuerySendMessage as SSDTEntry,
            NtUserRealChildWindowFromPoint as SSDTEntry,
            NtUserRealWaitMessageEx as SSDTEntry,
            NtUserRegisterHotKey as SSDTEntry,
            NtUserRegisterRawInputDevices as SSDTEntry,
            NtUserRegisterTasklist as SSDTEntry,
            NtUserRegisterUserApiHook as SSDTEntry,
            NtUserRemoteConnect as SSDTEntry,
            NtUserRemoteRedrawRectangle as SSDTEntry,
            NtUserRemoteRedrawScreen as SSDTEntry,
            NtUserRemoteStopScreenUpdates as SSDTEntry,
            NtUserResolveDesktopForWOW as SSDTEntry,
            NtUserSetAppImeLevel as SSDTEntry,
            NtUserSetClassWord as SSDTEntry,
            NtUserSetCursorContents as SSDTEntry,
            NtUserSetImeHotKey as SSDTEntry,
            NtUserSetImeInfoEx as SSDTEntry,
            NtUserSetImeOwnerWindow as SSDTEntry,
            NtUserSetInternalWindowPos as SSDTEntry,
            NtUserSetLayeredWindowAttributes as SSDTEntry,
            NtUserSetLogonNotifyWindow as SSDTEntry,
            NtUserSetMenu as SSDTEntry,
            NtUserSetMenuContextHelpId as SSDTEntry,
            NtUserSetMenuFlagRtoL as SSDTEntry,
            NtUserSetObjectInformation as SSDTEntry,
            NtUserSetShellWindowEx as SSDTEntry,
            NtUserSetSysColors as SSDTEntry,
            NtUserSetSystemCursor as SSDTEntry,
            NtUserSetSystemTimer as SSDTEntry,
            NtUserSetThreadLayoutHandles as SSDTEntry,
            NtUserSetWindowStationUser as SSDTEntry,
            NtUserSoundSentry as SSDTEntry,
            NtUserSwitchDesktop as SSDTEntry,
            NtUserTestForInteractiveUser as SSDTEntry,
            NtUserTrackPopupMenuEx as SSDTEntry,
            NtUserUnloadKeyboardLayout as SSDTEntry,
            NtUserUnlockWindowStation as SSDTEntry,
            NtUserUnregisterHotKey as SSDTEntry,
            NtUserUnregisterUserApiHook as SSDTEntry,
            NtUserUpdateInputContext as SSDTEntry,
            NtUserUpdateInstance as SSDTEntry,
            NtUserUpdateLayeredWindow as SSDTEntry,
            NtUserUpdatePerUserSystemParameters as SSDTEntry,
            NtUserUserHandleGrantAccess as SSDTEntry,
            NtUserValidateHandleSecure as SSDTEntry,
            NtUserWaitForInputIdle as SSDTEntry,
            NtUserWaitForMsgAndEvent as SSDTEntry,
            NtUserSetClassLongPtr as SSDTEntry,
            NtUserSetWindowLongPtr as SSDTEntry,
            NtUserWin32PoolAllocationStats as SSDTEntry,
            NtUserYieldTask as SSDTEntry,
            NtDxEngGetRedirectionBitmap as SSDTEntry,
            NtGdiDdDDICreateDCFromMemory as SSDTEntry,
            NtGdiDdDDIDestroyDCFromMemory as SSDTEntry,
            NtGdiGetFontFamilyInfo as SSDTEntry,
            NtGdiOffsetViewportOrgEx as SSDTEntry,
            NtGdiOffsetWindowOrgEx as SSDTEntry,
            NtGdiSetViewportOrgEx as SSDTEntry,
            NtGdiSetWindowOrgEx as SSDTEntry,
            NtUserDbgWin32HeapFail as SSDTEntry,
            NtUserDbgWin32HeapStat as SSDTEntry,
            NtUserGetMonitorInfo as SSDTEntry,
            NtUserMonitorFromPoint as SSDTEntry,
            NtUserMonitorFromRect as SSDTEntry,
            NtUserMonitorFromWindow as SSDTEntry,
            NtUserSetDbgTag as SSDTEntry,
            NtUserSetDbgTagCount as SSDTEntry,
            NtUserSetRipFlags as SSDTEntry,
            NtUserSetScrollBarInfo as SSDTEntry,
            NtGdiDdDDICheckExclusiveOwnership as SSDTEntry,
            NtGdiDdDDICreateAllocation as SSDTEntry,
            NtGdiDdDDICheckMonitorPowerState as SSDTEntry,
            NtGdiDdDDICheckOcclusion as SSDTEntry,
            NtGdiDdDDICloseAdapter as SSDTEntry,
            NtGdiDdDDICreateContext as SSDTEntry,
            NtGdiDdDDICreateDevice as SSDTEntry,
            NtGdiDdDDICreateOverlay as SSDTEntry,
            NtGdiDdDDICreateSynchronizationObject as SSDTEntry,
            NtGdiDdDDIWaitForVerticalBlankEvent as SSDTEntry,
            NtGdiDdDDIWaitForIdle as SSDTEntry,
            NtGdiDdDDIUpdateOverlay as SSDTEntry,
            NtGdiDdDDIUnlock as SSDTEntry,
            NtGdiDdDDIDestroyAllocation as SSDTEntry,
            NtGdiDdDDIDestroyContext as SSDTEntry,
            NtGdiDdDDIDestroyDevice as SSDTEntry,
            NtGdiDdDDIDestroyOverlay as SSDTEntry,
            NtGdiDdDDIDestroySynchronizationObject as SSDTEntry,
            NtGdiDdDDIEscape as SSDTEntry,
            NtGdiDdDDIFlipOverlay as SSDTEntry,
            NtGdiDdDDIGetContextSchedulingPriority as SSDTEntry,
            NtGdiDdDDIGetDeviceState as SSDTEntry,
            NtGdiDdDDIGetDisplayModeList as SSDTEntry,
            NtGdiDdDDIGetMultisampleMethodList as SSDTEntry,
            NtGdiDdDDIGetPresentHistory as SSDTEntry,
            NtGdiDdDDIGetProcessSchedulingPriorityClass as SSDTEntry,
            NtGdiDdDDIGetRuntimeData as SSDTEntry,
            NtGdiDdDDIGetScanLine as SSDTEntry,
            NtGdiDdDDIGetSharedPrimaryHandle as SSDTEntry,
            NtGdiDdDDIInvalidateActiveVidPn as SSDTEntry,
            NtGdiDdDDILock as SSDTEntry,
            NtGdiDdDDIOpenAdapterFromDeviceName as SSDTEntry,
            NtGdiDdDDIOpenAdapterFromGdiDisplayName as SSDTEntry,
            NtGdiDdDDIOpenAdapterFromHdc as SSDTEntry,
            NtGdiDdDDIOpenResource as SSDTEntry,
            NtGdiDdDDIPollDisplayChildren as SSDTEntry,
            NtGdiDdDDIPresent as SSDTEntry,
            NtGdiDdDDIQueryAdapterInfo as SSDTEntry,
            NtGdiDdDDIQueryAllocationResidency as SSDTEntry,
            NtGdiDdDDIQueryResourceInfo as SSDTEntry,
            NtGdiDdDDIQueryStatistics as SSDTEntry,
            NtGdiDdDDIReleaseProcessVidPnSourceOwners as SSDTEntry,
            NtGdiDdDDIRender as SSDTEntry,
            NtGdiDdDDISetAllocationPriority as SSDTEntry,
            NtGdiDdDDISetContextSchedulingPriority as SSDTEntry,
            NtGdiDdDDISetDisplayMode as SSDTEntry,
            NtGdiDdDDISetDisplayPrivateDriverFormat as SSDTEntry,
            NtGdiDdDDISetGammaRamp as SSDTEntry,
            NtGdiDdDDISetProcessSchedulingPriorityClass as SSDTEntry,
            NtGdiDdDDISetQueuedLimit as SSDTEntry,
            NtGdiDdDDISetVidPnSourceOwner as SSDTEntry,
            NtGdiDdDDISharedPrimaryLockNotification as SSDTEntry,
            NtGdiDdDDISharedPrimaryUnLockNotification as SSDTEntry,
            NtGdiDdDDISignalSynchronizationObject as SSDTEntry,
            NtGdiDdDDIWaitForSynchronizationObject as SSDTEntry,
            NtGdiGetFontFileData as SSDTEntry,
            NtGdiGetFontFileInfo as SSDTEntry,
            NtGdiGetFontRealizationInfo as SSDTEntry,
        ],
        FailureValue: [
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            1,
            0,
            0,
            1,
            0,
            0,
            0,
            0,
            0,
            1,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            1,
            0,
            0,
            0,
            1,
            0,
            0,
            1,
            0,
            0,
            0,
            0,
            -1,
            1,
            0,
            1,
            0,
            0,
            1,
            0,
            0,
            1,
            0,
            1,
            1,
            1,
            0,
            0,
            0,
            0,
            1,
            1,
            0,
            0,
            0,
            1,
            1,
            1,
            0,
            1,
            0,
            0,
            0,
            1,
            1,
            0,
            0,
            1,
            0,
            -1,
            0,
            0,
            0,
            0,
            1,
            0,
            0,
            1,
            0,
            1,
            0,
            0,
            1,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            1,
            0,
            0,
            1,
            1,
            1,
            1,
            1,
            -1,
            0,
            0,
            1,
            1,
            0,
            1,
            0,
            1,
            1,
            1,
            0,
            1,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            1,
            1,
            1,
            0,
            0,
            1,
            0,
            0,
            1,
            1,
            0,
            1,
            0,
            0,
            1,
            1,
            0,
            0,
            1,
            0,
            1,
            0,
            0,
            0,
            0,
            0,
            1,
            0,
            0,
            1,
            1,
            1,
            0,
            0,
            0,
            1,
            0,
            1,
            1,
            1,
            1,
            1,
            1,
            0,
            1,
            0,
            0,
            0,
            0,
            1,
            1,
            1,
            1,
            1,
            1,
            0,
            1,
            0,
            1,
            1,
            0,
            0,
            0,
            1,
            0,
            1,
            0,
            0,
            1,
            0,
            1,
            0,
            0,
            1,
            1,
            1,
            1,
            1,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            1,
            0,
            -1,
            0,
            1,
            0,
            0,
            -1,
            0,
            0,
            1,
            0,
            0,
            0,
            1,
            1,
            0,
            1,
            0,
            0,
            1,
            1,
            1,
            1,
            0,
            0,
            0,
            1,
            0,
            1,
            0,
            0,
            1,
            0,
            0,
            0,
            0,
            0,
            1,
            1,
            0,
            0,
            0,
            1,
            0,
            1,
            0,
            0,
            0,
            1,
            0,
            0,
            -1,
            0,
            0,
            1,
            0,
            0,
            0,
            1,
            1,
            1,
            0,
            1,
            0,
            0,
            0,
            1,
            1,
            0,
            1,
            0,
            1,
            1,
            0,
            0,
            0,
            0,
            0,
            0,
            1,
            1,
            0,
            1,
            1,
            0,
            0,
            0,
            0,
            1,
            0,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            0,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            0,
            1,
            1,
            1,
            0,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            0,
            0,
            1,
            1,
            1,
            0,
            0,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            0,
            0,
            -1,
            0,
            0,
            0,
            -1,
            -1,
            -1,
            0,
            0,
            1,
            0,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            0,
            0,
            0,
            1,
            1,
            1,
            1,
            0,
            1,
            0,
            1,
            0,
            0,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            0,
            0,
            0,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            0,
            1,
            0,
            1,
            0,
            1,
            1,
            1,
            1,
            0,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            0,
            1,
            1,
            0,
            -1,
            0,
            0,
            0,
            0,
            0,
            1,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            -1,
            0,
            -1,
            -1,
            -1,
            -1,
            -1,
            0,
            1,
            0,
            0,
            0,
            1,
            1,
            0,
            0,
            0,
            0,
            0,
            -1,
            0,
            0,
            0,
            0,
            1,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            1,
            1,
            1,
            1,
            1,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            1,
            0,
            0,
            0,
            0,
            0,
            0,
            1,
            0,
            0,
            0,
            0,
            -1,
            0,
            0,
            0,
            0,
            0,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            1,
        ],
    };

    #[no_mangle]
    pub static mut Win32kNumberOfSysCalls: u32 = W32K_SYSCALL_COUNT_64 as u32;
}

pub use tables::*;
