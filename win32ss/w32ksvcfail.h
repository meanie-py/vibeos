/*
 * PURPOSE: What a win32k system call returns when the thread's conversion to a GUI
 *          thread FAILS (win32k's thread callout failed, e.g. user32's ClientThreadSetup
 *          callback failed in a process that never loaded user32). One signed byte per
 *          service, laid out after Win32kSSDT the way NT lays it out (napi.h):
 *            <= 0  the call returns that value sign-extended (0, or -1);
 *            >  0  the call returns STATUS_INVALID_SYSTEM_SERVICE.
 *          The kernel's failed-conversion path reads it (ke/amd64/traphandler.rs).
 *
 * MEASURED on real Windows 11 (build 26300.9457, `vibeos-cli winref run`), by
 * tools/winref-probes/w32map.c: raw syscalls from a process with no user32 and a VEH
 * failing the callback; output kept in tools/winref-probes/w32map.win11-26300.txt.
 * 616 of these names match a Windows 11 service exactly. The other 127 are ReactOS-era or
 * renamed services with no Windows 11 counterpart; they take their family's dominant
 * Windows value (NtUser*: 659 of 726 return 0; NtGdi*: 470 of 535 return INVALID).
 * The umkm apitest pins two of them: SystemCall.c:227 (0x1000 -> 0) and :237.
 */
#pragma once
#define W32KFAIL_UserGetThreadState 0                         /* win11 */
#define W32KFAIL_UserPeekMessage 0                            /* win11 */
#define W32KFAIL_UserCallOneParam 0                           /* family default */
#define W32KFAIL_UserGetKeyState 0                            /* win11 */
#define W32KFAIL_UserInvalidateRect 0                         /* win11 */
#define W32KFAIL_UserCallNoParam 0                            /* family default */
#define W32KFAIL_UserGetMessage 0                             /* win11 */
#define W32KFAIL_UserMessageCall 0                            /* win11 */
#define W32KFAIL_GdiBitBlt 1                                  /* win11 */
#define W32KFAIL_GdiGetCharSet 0                              /* win11 */
#define W32KFAIL_UserGetDC 0                                  /* win11 */
#define W32KFAIL_GdiSelectBitmap 1                            /* win11 */
#define W32KFAIL_UserWaitMessage 0                            /* win11 */
#define W32KFAIL_UserTranslateMessage 0                       /* win11 */
#define W32KFAIL_UserPostMessage 0                            /* win11 */
#define W32KFAIL_UserQueryWindow 0                            /* win11 */
#define W32KFAIL_UserTranslateAccelerator 0                   /* win11 */
#define W32KFAIL_GdiFlush 1                                   /* win11 */
#define W32KFAIL_UserRedrawWindow 0                           /* win11 */
#define W32KFAIL_UserWindowFromPoint 0                        /* win11 */
#define W32KFAIL_UserCallMsgFilter 0                          /* win11 */
#define W32KFAIL_UserValidateTimerCallback 0                  /* win11 */
#define W32KFAIL_UserBeginPaint 0                             /* win11 */
#define W32KFAIL_UserSetTimer 0                               /* win11 */
#define W32KFAIL_UserEndPaint 0                               /* win11 */
#define W32KFAIL_UserSetCursor 0                              /* win11 */
#define W32KFAIL_UserKillTimer 0                              /* win11 */
#define W32KFAIL_UserBuildHwndList 1                          /* win11 */
#define W32KFAIL_UserSelectPalette 0                          /* win11 */
#define W32KFAIL_UserCallNextHookEx 0                         /* win11 */
#define W32KFAIL_UserHideCaret 0                              /* win11 */
#define W32KFAIL_GdiIntersectClipRect 1                       /* win11 */
#define W32KFAIL_UserCallHwndLock 0                           /* family default */
#define W32KFAIL_UserGetProcessWindowStation 0                /* win11 */
#define W32KFAIL_GdiDeleteObjectApp 1                         /* win11 */
#define W32KFAIL_UserSetWindowPos 0                           /* win11 */
#define W32KFAIL_UserShowCaret 0                              /* win11 */
#define W32KFAIL_UserEndDeferWindowPosEx 0                    /* win11 */
#define W32KFAIL_UserCallHwndParamLock 0                      /* family default */
#define W32KFAIL_UserVkKeyScanEx -1                           /* win11 */
#define W32KFAIL_GdiSetDIBitsToDeviceInternal 1               /* win11 */
#define W32KFAIL_UserCallTwoParam 0                           /* family default */
#define W32KFAIL_GdiGetRandomRgn 1                            /* win11 */
#define W32KFAIL_UserCopyAcceleratorTable 0                   /* win11 */
#define W32KFAIL_UserNotifyWinEvent 0                         /* win11 */
#define W32KFAIL_GdiExtSelectClipRgn 1                        /* win11 */
#define W32KFAIL_UserIsClipboardFormatAvailable 0             /* win11 */
#define W32KFAIL_UserSetScrollInfo 0                          /* win11 */
#define W32KFAIL_GdiStretchBlt 1                              /* win11 */
#define W32KFAIL_UserCreateCaret 0                            /* win11 */
#define W32KFAIL_GdiRectVisible 1                             /* win11 */
#define W32KFAIL_GdiCombineRgn 1                              /* win11 */
#define W32KFAIL_GdiGetDCObject 1                             /* win11 */
#define W32KFAIL_UserDispatchMessage 0                        /* win11 */
#define W32KFAIL_UserRegisterWindowMessage 0                  /* win11 */
#define W32KFAIL_GdiExtTextOutW 0                             /* win11 */
#define W32KFAIL_GdiSelectFont 0                              /* win11 */
#define W32KFAIL_GdiRestoreDC 1                               /* win11 */
#define W32KFAIL_GdiSaveDC 1                                  /* win11 */
#define W32KFAIL_UserGetForegroundWindow 0                    /* win11 */
#define W32KFAIL_UserShowScrollBar 0                          /* win11 */
#define W32KFAIL_UserFindExistingCursorIcon 0                 /* win11 */
#define W32KFAIL_GdiGetDCDword 1                              /* win11 */
#define W32KFAIL_GdiGetRegionData 1                           /* win11 */
#define W32KFAIL_GdiLineTo 1                                  /* win11 */
#define W32KFAIL_UserSystemParametersInfo 0                   /* win11 */
#define W32KFAIL_GdiGetAppClipBox 1                           /* win11 */
#define W32KFAIL_UserGetAsyncKeyState 0                       /* win11 */
#define W32KFAIL_UserGetCPD 0                                 /* win11 */
#define W32KFAIL_UserRemoveProp 0                             /* win11 */
#define W32KFAIL_GdiDoPalette 1                               /* win11 */
#define W32KFAIL_GdiPolyPolyDraw 1                            /* win11 */
#define W32KFAIL_UserSetCapture 0                             /* win11 */
#define W32KFAIL_UserEnumDisplayMonitors 0                    /* win11 */
#define W32KFAIL_GdiCreateCompatibleBitmap 1                  /* win11 */
#define W32KFAIL_UserSetProp 0                                /* win11 */
#define W32KFAIL_GdiGetTextCharsetInfo -1                     /* win11 */
#define W32KFAIL_UserSBGetParms 0                             /* win11 */
#define W32KFAIL_UserGetIconInfo 0                            /* win11 */
#define W32KFAIL_UserExcludeUpdateRgn 0                       /* win11 */
#define W32KFAIL_UserSetFocus 0                               /* win11 */
#define W32KFAIL_GdiExtGetObjectW 1                           /* win11 */
#define W32KFAIL_UserDeferWindowPos 0                         /* family default */
#define W32KFAIL_UserGetUpdateRect 0                          /* win11 */
#define W32KFAIL_GdiCreateCompatibleDC 1                      /* win11 */
#define W32KFAIL_UserGetClipboardSequenceNumber 0             /* win11 */
#define W32KFAIL_GdiCreatePen 1                               /* win11 */
#define W32KFAIL_UserShowWindow 0                             /* win11 */
#define W32KFAIL_UserGetKeyboardLayoutList 0                  /* win11 */
#define W32KFAIL_GdiPatBlt 1                                  /* win11 */
#define W32KFAIL_UserMapVirtualKeyEx 0                        /* win11 */
#define W32KFAIL_UserSetWindowLong 0                          /* win11 */
#define W32KFAIL_GdiHfontCreate 0                             /* win11 */
#define W32KFAIL_UserMoveWindow 0                             /* win11 */
#define W32KFAIL_UserPostThreadMessage 0                      /* win11 */
#define W32KFAIL_UserDrawIconEx 0                             /* win11 */
#define W32KFAIL_UserGetSystemMenu 0                          /* win11 */
#define W32KFAIL_GdiDrawStream 1                              /* win11 */
#define W32KFAIL_UserInternalGetWindowText 0                  /* win11 */
#define W32KFAIL_UserGetWindowDC 0                            /* win11 */
#define W32KFAIL_GdiD3dDrawPrimitives2 1                      /* family default */
#define W32KFAIL_GdiInvertRgn 1                               /* win11 */
#define W32KFAIL_GdiGetRgnBox 1                               /* win11 */
#define W32KFAIL_GdiGetAndSetDCDword 1                        /* win11 */
#define W32KFAIL_GdiMaskBlt 1                                 /* win11 */
#define W32KFAIL_GdiGetWidthTable -1                          /* win11 */
#define W32KFAIL_UserScrollDC 0                               /* win11 */
#define W32KFAIL_UserGetObjectInformation 0                   /* win11 */
#define W32KFAIL_GdiCreateBitmap 1                            /* win11 */
#define W32KFAIL_GdiConsoleTextOut 1                          /* family default */
#define W32KFAIL_UserFindWindowEx 0                           /* win11 */
#define W32KFAIL_GdiPolyPatBlt 1                              /* win11 */
#define W32KFAIL_UserUnhookWindowsHookEx 0                    /* win11 */
#define W32KFAIL_GdiGetNearestColor 1                         /* win11 */
#define W32KFAIL_GdiTransformPoints 1                         /* win11 */
#define W32KFAIL_GdiGetDCPoint 1                              /* win11 */
#define W32KFAIL_UserCheckImeHotKey 0                         /* family default */
#define W32KFAIL_GdiCreateDIBBrush 1                          /* win11 */
#define W32KFAIL_GdiGetTextMetricsW 0                         /* win11 */
#define W32KFAIL_UserCreateWindowEx 0                         /* win11 */
#define W32KFAIL_UserSetParent 0                              /* win11 */
#define W32KFAIL_UserGetKeyboardState 0                       /* win11 */
#define W32KFAIL_UserToUnicodeEx 0                            /* win11 */
#define W32KFAIL_UserGetControlBrush 0                        /* win11 */
#define W32KFAIL_UserGetClassName 0                           /* win11 */
#define W32KFAIL_GdiAlphaBlend 1                              /* win11 */
#define W32KFAIL_GdiDdBlt 1                                   /* family default */
#define W32KFAIL_GdiOffsetRgn 1                               /* win11 */
#define W32KFAIL_UserDefSetText 0                             /* win11 */
#define W32KFAIL_GdiGetTextFaceW 0                            /* win11 */
#define W32KFAIL_GdiStretchDIBitsInternal 1                   /* win11 */
#define W32KFAIL_UserSendInput 0                              /* win11 */
#define W32KFAIL_UserGetThreadDesktop 0                       /* win11 */
#define W32KFAIL_GdiCreateRectRgn 1                           /* win11 */
#define W32KFAIL_GdiGetDIBitsInternal 1                       /* win11 */
#define W32KFAIL_UserGetUpdateRgn 0                           /* win11 */
#define W32KFAIL_GdiDeleteClientObj 1                         /* win11 */
#define W32KFAIL_UserGetIconSize 0                            /* win11 */
#define W32KFAIL_UserFillWindow 0                             /* win11 */
#define W32KFAIL_GdiExtCreateRegion 1                         /* win11 */
#define W32KFAIL_GdiComputeXformCoefficients 1                /* win11 */
#define W32KFAIL_UserSetWindowsHookEx 0                       /* win11 */
#define W32KFAIL_UserNotifyProcessCreate 0                    /* win11 */
#define W32KFAIL_GdiUnrealizeObject 1                         /* win11 */
#define W32KFAIL_UserGetTitleBarInfo 0                        /* win11 */
#define W32KFAIL_GdiRectangle 1                               /* win11 */
#define W32KFAIL_UserSetThreadDesktop 0                       /* win11 */
#define W32KFAIL_UserGetDCEx 0                                /* win11 */
#define W32KFAIL_UserGetScrollBarInfo 0                       /* win11 */
#define W32KFAIL_GdiGetTextExtent 0                           /* win11 */
#define W32KFAIL_UserSetWindowFNID 0                          /* win11 */
#define W32KFAIL_GdiSetLayout 1                               /* win11 */
#define W32KFAIL_UserCalcMenuBar 0                            /* win11 */
#define W32KFAIL_UserThunkedMenuItemInfo 0                    /* win11 */
#define W32KFAIL_GdiExcludeClipRect 1                         /* win11 */
#define W32KFAIL_GdiCreateDIBSection 1                        /* win11 */
#define W32KFAIL_GdiGetDCforBitmap 1                          /* win11 */
#define W32KFAIL_UserDestroyCursor 0                          /* win11 */
#define W32KFAIL_UserDestroyWindow 0                          /* win11 */
#define W32KFAIL_UserCallHwndParam 0                          /* family default */
#define W32KFAIL_GdiCreateDIBitmapInternal 1                  /* win11 */
#define W32KFAIL_UserOpenWindowStation 0                      /* win11 */
#define W32KFAIL_GdiDdDeleteSurfaceObject 1                   /* family default */
#define W32KFAIL_GdiEnumFontClose 1                           /* family default */
#define W32KFAIL_GdiEnumFontOpen 1                            /* family default */
#define W32KFAIL_GdiEnumFontChunk 1                           /* family default */
#define W32KFAIL_GdiDdCanCreateSurface 1                      /* family default */
#define W32KFAIL_GdiDdCreateSurface 1                         /* family default */
#define W32KFAIL_UserSetCursorIconData 0                      /* win11 */
#define W32KFAIL_GdiDdDestroySurface 1                        /* family default */
#define W32KFAIL_UserCloseDesktop 0                           /* win11 */
#define W32KFAIL_UserOpenDesktop 0                            /* win11 */
#define W32KFAIL_UserSetProcessWindowStation 0                /* win11 */
#define W32KFAIL_UserGetAtomName 0                            /* win11 */
#define W32KFAIL_GdiDdResetVisrgn 1                           /* family default */
#define W32KFAIL_GdiExtCreatePen 1                            /* win11 */
#define W32KFAIL_GdiCreatePaletteInternal 1                   /* win11 */
#define W32KFAIL_GdiSetBrushOrg 1                             /* win11 */
#define W32KFAIL_UserBuildNameList 1                          /* win11 */
#define W32KFAIL_GdiSetPixel 1                                /* win11 */
#define W32KFAIL_UserRegisterClassExWOW 0                     /* win11 */
#define W32KFAIL_GdiCreatePatternBrushInternal 1              /* win11 */
#define W32KFAIL_UserGetAncestor 0                            /* win11 */
#define W32KFAIL_GdiGetOutlineTextMetricsInternalW 1          /* win11 */
#define W32KFAIL_GdiSetBitmapBits 1                           /* win11 */
#define W32KFAIL_UserCloseWindowStation 0                     /* win11 */
#define W32KFAIL_UserGetDoubleClickTime 0                     /* win11 */
#define W32KFAIL_UserEnableScrollBar 0                        /* win11 */
#define W32KFAIL_GdiCreateSolidBrush 1                        /* win11 */
#define W32KFAIL_UserGetClassInfo 0                           /* family default */
#define W32KFAIL_GdiCreateClientObj 1                         /* win11 */
#define W32KFAIL_UserUnregisterClass 0                        /* win11 */
#define W32KFAIL_UserDeleteMenu 0                             /* win11 */
#define W32KFAIL_GdiRectInRegion 1                            /* win11 */
#define W32KFAIL_UserScrollWindowEx 0                         /* win11 */
#define W32KFAIL_GdiGetPixel 1                                /* win11 */
#define W32KFAIL_UserSetClassLong 0                           /* win11 */
#define W32KFAIL_UserGetMenuBarInfo 0                         /* win11 */
#define W32KFAIL_GdiDdCreateSurfaceEx 1                       /* family default */
#define W32KFAIL_GdiDdCreateSurfaceObject 1                   /* family default */
#define W32KFAIL_GdiGetNearestPaletteIndex 1                  /* win11 */
#define W32KFAIL_GdiDdLockD3D 1                               /* family default */
#define W32KFAIL_GdiDdUnlockD3D 1                             /* family default */
#define W32KFAIL_GdiGetCharWidthW 0                           /* win11 */
#define W32KFAIL_UserInvalidateRgn 0                          /* win11 */
#define W32KFAIL_UserGetClipboardOwner 0                      /* win11 */
#define W32KFAIL_UserSetWindowRgn 0                           /* win11 */
#define W32KFAIL_UserBitBltSysBmp 0                           /* win11 */
#define W32KFAIL_GdiGetCharWidthInfo 0                        /* win11 */
#define W32KFAIL_UserValidateRect 0                           /* win11 */
#define W32KFAIL_UserCloseClipboard 0                         /* win11 */
#define W32KFAIL_UserOpenClipboard 0                          /* win11 */
#define W32KFAIL_GdiGetStockObject 1                          /* family default */
#define W32KFAIL_UserSetClipboardData 0                       /* win11 */
#define W32KFAIL_UserEnableMenuItem -1                        /* win11 */
#define W32KFAIL_UserAlterWindowStyle 0                       /* win11 */
#define W32KFAIL_GdiFillRgn 1                                 /* win11 */
#define W32KFAIL_UserGetWindowPlacement 0                     /* win11 */
#define W32KFAIL_GdiModifyWorldTransform 0                    /* win11 */
#define W32KFAIL_GdiGetFontData -1                            /* win11 */
#define W32KFAIL_UserGetOpenClipboardWindow 0                 /* win11 */
#define W32KFAIL_UserSetThreadState 0                         /* win11 */
#define W32KFAIL_GdiOpenDCW 1                                 /* win11 */
#define W32KFAIL_UserTrackMouseEvent 0                        /* win11 */
#define W32KFAIL_GdiGetTransform 0                            /* win11 */
#define W32KFAIL_UserDestroyMenu 0                            /* win11 */
#define W32KFAIL_GdiGetBitmapBits 1                           /* win11 */
#define W32KFAIL_UserConsoleControl 1                         /* win11 */
#define W32KFAIL_UserSetActiveWindow 0                        /* win11 */
#define W32KFAIL_UserSetInformationThread 1                   /* win11 */
#define W32KFAIL_UserSetWindowPlacement 0                     /* win11 */
#define W32KFAIL_UserGetControlColor 0                        /* win11 */
#define W32KFAIL_GdiSetMetaRgn 1                              /* win11 */
#define W32KFAIL_GdiSetMiterLimit 1                           /* win11 */
#define W32KFAIL_GdiSetVirtualResolution 1                    /* win11 */
#define W32KFAIL_GdiGetRasterizerCaps 1                       /* win11 */
#define W32KFAIL_UserSetWindowWord 0                          /* win11 */
#define W32KFAIL_UserGetClipboardFormatName 0                 /* win11 */
#define W32KFAIL_UserRealInternalGetMessage 0                 /* win11 */
#define W32KFAIL_UserCreateLocalMemHandle 1                   /* win11 */
#define W32KFAIL_UserAttachThreadInput 0                      /* win11 */
#define W32KFAIL_GdiCreateHalftonePalette 1                   /* win11 */
#define W32KFAIL_UserPaintMenuBar 0                           /* win11 */
#define W32KFAIL_UserSetKeyboardState 0                       /* win11 */
#define W32KFAIL_GdiCombineTransform 1                        /* win11 */
#define W32KFAIL_UserCreateAcceleratorTable 0                 /* win11 */
#define W32KFAIL_UserGetCursorFrameInfo 0                     /* win11 */
#define W32KFAIL_UserGetAltTabInfo 0                          /* family default */
#define W32KFAIL_UserGetCaretBlinkTime 0                      /* win11 */
#define W32KFAIL_GdiQueryFontAssocInfo 0                      /* win11 */
#define W32KFAIL_UserProcessConnect 1                         /* win11 */
#define W32KFAIL_UserEnumDisplayDevices 1                     /* win11 */
#define W32KFAIL_UserEmptyClipboard 0                         /* win11 */
#define W32KFAIL_UserGetClipboardData 0                       /* win11 */
#define W32KFAIL_UserRemoveMenu 0                             /* win11 */
#define W32KFAIL_GdiSetBoundsRect 1                           /* win11 */
#define W32KFAIL_UserSetInformationProcess 0                  /* family default */
#define W32KFAIL_GdiGetBitmapDimension 1                      /* win11 */
#define W32KFAIL_UserConvertMemHandle 0                       /* win11 */
#define W32KFAIL_UserDestroyAcceleratorTable 0                /* win11 */
#define W32KFAIL_UserGetGUIThreadInfo 0                       /* win11 */
#define W32KFAIL_GdiCloseFigure 1                             /* win11 */
#define W32KFAIL_UserSetWindowsHookAW 0                       /* win11 */
#define W32KFAIL_UserSetMenuDefaultItem 0                     /* win11 */
#define W32KFAIL_UserCheckMenuItem -1                         /* win11 */
#define W32KFAIL_UserSetWinEventHook 0                        /* win11 */
#define W32KFAIL_UserUnhookWinEvent 0                         /* win11 */
#define W32KFAIL_GdiSetupPublicCFONT 1                        /* family default */
#define W32KFAIL_UserLockWindowUpdate 0                       /* win11 */
#define W32KFAIL_UserSetSystemMenu 0                          /* win11 */
#define W32KFAIL_UserThunkedMenuInfo 0                        /* win11 */
#define W32KFAIL_GdiBeginPath 1                               /* win11 */
#define W32KFAIL_GdiEndPath 1                                 /* win11 */
#define W32KFAIL_GdiFillPath 1                                /* win11 */
#define W32KFAIL_UserCallHwnd 0                               /* family default */
#define W32KFAIL_UserDdeInitialize 1                          /* win11 */
#define W32KFAIL_UserModifyUserStartupInfoFlags 0             /* win11 */
#define W32KFAIL_UserCountClipboardFormats 0                  /* win11 */
#define W32KFAIL_GdiAddFontMemResourceEx 0                    /* win11 */
#define W32KFAIL_GdiEqualRgn 1                                /* win11 */
#define W32KFAIL_GdiGetSystemPaletteUse 1                     /* win11 */
#define W32KFAIL_GdiRemoveFontMemResourceEx 0                 /* win11 */
#define W32KFAIL_UserEnumDisplaySettings 1                    /* win11 */
#define W32KFAIL_UserPaintDesktop 0                           /* win11 */
#define W32KFAIL_GdiExtEscape 1                               /* win11 */
#define W32KFAIL_GdiSetBitmapDimension 1                      /* win11 */
#define W32KFAIL_GdiSetFontEnumeration 0                      /* win11 */
#define W32KFAIL_UserChangeClipboardChain 0                   /* win11 */
#define W32KFAIL_UserResolveDesktop 0                         /* family default */
#define W32KFAIL_UserSetClipboardViewer 0                     /* win11 */
#define W32KFAIL_UserShowWindowAsync 0                        /* win11 */
#define W32KFAIL_UserSetConsoleReserveKeys 0                  /* family default */
#define W32KFAIL_GdiCreateColorSpace 1                        /* win11 */
#define W32KFAIL_GdiDeleteColorSpace 1                        /* win11 */
#define W32KFAIL_UserActivateKeyboardLayout 0                 /* win11 */
#define W32KFAIL_GdiAbortDoc 1                                /* win11 */
#define W32KFAIL_GdiAbortPath 1                               /* win11 */
#define W32KFAIL_GdiAddEmbFontToDC 0                          /* win11 */
#define W32KFAIL_GdiAddFontResourceW 0                        /* win11 */
#define W32KFAIL_GdiAddRemoteFontToDC 0                       /* win11 */
#define W32KFAIL_GdiAddRemoteMMInstanceToDC 0                 /* win11 */
#define W32KFAIL_GdiAngleArc 1                                /* win11 */
#define W32KFAIL_GdiAnyLinkedFonts 0                          /* win11 */
#define W32KFAIL_GdiArcInternal 1                             /* win11 */
#define W32KFAIL_GdiBRUSHOBJ_DeleteRbrush 1                   /* win11 */
#define W32KFAIL_GdiBRUSHOBJ_hGetColorTransform 1             /* win11 */
#define W32KFAIL_GdiBRUSHOBJ_pvAllocRbrush 1                  /* win11 */
#define W32KFAIL_GdiBRUSHOBJ_pvGetRbrush 1                    /* win11 */
#define W32KFAIL_GdiBRUSHOBJ_ulGetBrushColor 1                /* win11 */
#define W32KFAIL_GdiCLIPOBJ_bEnum 1                           /* win11 */
#define W32KFAIL_GdiCLIPOBJ_cEnumStart 1                      /* win11 */
#define W32KFAIL_GdiCLIPOBJ_ppoGetPath 1                      /* win11 */
#define W32KFAIL_GdiCancelDC 1                                /* win11 */
#define W32KFAIL_GdiChangeGhostFont 0                         /* win11 */
#define W32KFAIL_GdiCheckBitmapBits 1                         /* win11 */
#define W32KFAIL_GdiClearBitmapAttributes 1                   /* win11 */
#define W32KFAIL_GdiClearBrushAttributes 1                    /* win11 */
#define W32KFAIL_GdiColorCorrectPalette 1                     /* win11 */
#define W32KFAIL_GdiConvertMetafileRect 1                     /* win11 */
#define W32KFAIL_GdiCreateColorTransform 1                    /* win11 */
#define W32KFAIL_GdiCreateEllipticRgn 1                       /* win11 */
#define W32KFAIL_GdiCreateHatchBrushInternal 1                /* win11 */
#define W32KFAIL_GdiCreateMetafileDC 1                        /* win11 */
#define W32KFAIL_GdiCreateRoundRectRgn 1                      /* win11 */
#define W32KFAIL_GdiCreateServerMetaFile 1                    /* win11 */
#define W32KFAIL_GdiD3dContextCreate 1                        /* family default */
#define W32KFAIL_GdiD3dContextDestroy 1                       /* family default */
#define W32KFAIL_GdiD3dContextDestroyAll 1                    /* family default */
#define W32KFAIL_GdiD3dValidateTextureStageState 1            /* family default */
#define W32KFAIL_GdiDdAddAttachedSurface 1                    /* family default */
#define W32KFAIL_GdiDdAlphaBlt 1                              /* family default */
#define W32KFAIL_GdiDdAttachSurface 1                         /* family default */
#define W32KFAIL_GdiDdBeginMoCompFrame 1                      /* family default */
#define W32KFAIL_GdiDdCanCreateD3DBuffer 1                    /* family default */
#define W32KFAIL_GdiDdColorControl 1                          /* family default */
#define W32KFAIL_GdiDdCreateD3DBuffer 1                       /* family default */
#define W32KFAIL_GdiDdCreateDirectDrawObject 1                /* family default */
#define W32KFAIL_GdiDdCreateMoComp 1                          /* family default */
#define W32KFAIL_GdiDdDeleteDirectDrawObject 1                /* family default */
#define W32KFAIL_GdiDdDestroyD3DBuffer 1                      /* family default */
#define W32KFAIL_GdiDdDestroyMoComp 1                         /* family default */
#define W32KFAIL_GdiDdEndMoCompFrame 1                        /* family default */
#define W32KFAIL_GdiDdFlip 1                                  /* family default */
#define W32KFAIL_GdiDdFlipToGDISurface 1                      /* family default */
#define W32KFAIL_GdiDdGetAvailDriverMemory 1                  /* family default */
#define W32KFAIL_GdiDdGetBltStatus 1                          /* family default */
#define W32KFAIL_GdiDdGetDC 1                                 /* family default */
#define W32KFAIL_GdiDdGetDriverInfo 1                         /* family default */
#define W32KFAIL_GdiDdGetDriverState 1                        /* family default */
#define W32KFAIL_GdiDdGetDxHandle 1                           /* family default */
#define W32KFAIL_GdiDdGetFlipStatus 1                         /* family default */
#define W32KFAIL_GdiDdGetInternalMoCompInfo 1                 /* family default */
#define W32KFAIL_GdiDdGetMoCompBuffInfo 1                     /* family default */
#define W32KFAIL_GdiDdGetMoCompFormats 1                      /* family default */
#define W32KFAIL_GdiDdGetMoCompGuids 1                        /* family default */
#define W32KFAIL_GdiDdGetScanLine 1                           /* family default */
#define W32KFAIL_GdiDdLock 1                                  /* family default */
#define W32KFAIL_GdiDdQueryDirectDrawObject 1                 /* family default */
#define W32KFAIL_GdiDdQueryMoCompStatus 1                     /* family default */
#define W32KFAIL_GdiDdReenableDirectDrawObject 1              /* family default */
#define W32KFAIL_GdiDdReleaseDC 1                             /* family default */
#define W32KFAIL_GdiDdRenderMoComp 1                          /* family default */
#define W32KFAIL_GdiDdSetColorKey 1                           /* family default */
#define W32KFAIL_GdiDdSetExclusiveMode 1                      /* family default */
#define W32KFAIL_GdiDdSetGammaRamp 1                          /* family default */
#define W32KFAIL_GdiDdSetOverlayPosition 1                    /* family default */
#define W32KFAIL_GdiDdUnattachSurface 1                       /* family default */
#define W32KFAIL_GdiDdUnlock 1                                /* family default */
#define W32KFAIL_GdiDdUpdateOverlay 1                         /* family default */
#define W32KFAIL_GdiDdWaitForVerticalBlank 1                  /* family default */
#define W32KFAIL_GdiDeleteColorTransform 1                    /* win11 */
#define W32KFAIL_GdiDescribePixelFormat 1                     /* win11 */
#define W32KFAIL_GdiDoBanding 1                               /* win11 */
#define W32KFAIL_GdiDrawEscape 1                              /* win11 */
#define W32KFAIL_GdiDvpAcquireNotification 1                  /* family default */
#define W32KFAIL_GdiDvpCanCreateVideoPort 1                   /* family default */
#define W32KFAIL_GdiDvpColorControl 1                         /* family default */
#define W32KFAIL_GdiDvpCreateVideoPort 1                      /* family default */
#define W32KFAIL_GdiDvpDestroyVideoPort 1                     /* family default */
#define W32KFAIL_GdiDvpFlipVideoPort 1                        /* family default */
#define W32KFAIL_GdiDvpGetVideoPortBandwidth 1                /* family default */
#define W32KFAIL_GdiDvpGetVideoPortConnectInfo 1              /* family default */
#define W32KFAIL_GdiDvpGetVideoPortField 1                    /* family default */
#define W32KFAIL_GdiDvpGetVideoPortFlipStatus 1               /* family default */
#define W32KFAIL_GdiDvpGetVideoPortInputFormats 1             /* family default */
#define W32KFAIL_GdiDvpGetVideoPortLine 1                     /* family default */
#define W32KFAIL_GdiDvpGetVideoPortOutputFormats 1            /* family default */
#define W32KFAIL_GdiDvpGetVideoSignalStatus 1                 /* family default */
#define W32KFAIL_GdiDvpReleaseNotification 1                  /* family default */
#define W32KFAIL_GdiDvpUpdateVideoPort 1                      /* family default */
#define W32KFAIL_GdiDvpWaitForVideoPortSync 1                 /* family default */
#define W32KFAIL_GdiDxgGenericThunk 1                         /* family default */
#define W32KFAIL_GdiEllipse 1                                 /* win11 */
#define W32KFAIL_GdiEnableEudc 1                              /* win11 */
#define W32KFAIL_GdiEndDoc 1                                  /* win11 */
#define W32KFAIL_GdiEndPage 1                                 /* win11 */
#define W32KFAIL_GdiEngAlphaBlend 1                           /* win11 */
#define W32KFAIL_GdiEngAssociateSurface 1                     /* win11 */
#define W32KFAIL_GdiEngBitBlt 1                               /* win11 */
#define W32KFAIL_GdiEngCheckAbort 1                           /* win11 */
#define W32KFAIL_GdiEngComputeGlyphSet 1                      /* win11 */
#define W32KFAIL_GdiEngCopyBits 1                             /* win11 */
#define W32KFAIL_GdiEngCreateBitmap 1                         /* win11 */
#define W32KFAIL_GdiEngCreateClip 1                           /* win11 */
#define W32KFAIL_GdiEngCreateDeviceBitmap 1                   /* win11 */
#define W32KFAIL_GdiEngCreateDeviceSurface 1                  /* win11 */
#define W32KFAIL_GdiEngCreatePalette 1                        /* win11 */
#define W32KFAIL_GdiEngDeleteClip 1                           /* win11 */
#define W32KFAIL_GdiEngDeletePalette 1                        /* win11 */
#define W32KFAIL_GdiEngDeletePath 1                           /* win11 */
#define W32KFAIL_GdiEngDeleteSurface 1                        /* win11 */
#define W32KFAIL_GdiEngEraseSurface 1                         /* win11 */
#define W32KFAIL_GdiEngFillPath 1                             /* win11 */
#define W32KFAIL_GdiEngGradientFill 1                         /* win11 */
#define W32KFAIL_GdiEngLineTo 1                               /* win11 */
#define W32KFAIL_GdiEngLockSurface 1                          /* win11 */
#define W32KFAIL_GdiEngMarkBandingSurface 1                   /* win11 */
#define W32KFAIL_GdiEngPaint 1                                /* win11 */
#define W32KFAIL_GdiEngPlgBlt 1                               /* win11 */
#define W32KFAIL_GdiEngStretchBlt 1                           /* win11 */
#define W32KFAIL_GdiEngStretchBltROP 1                        /* win11 */
#define W32KFAIL_GdiEngStrokeAndFillPath 1                    /* win11 */
#define W32KFAIL_GdiEngStrokePath 1                           /* win11 */
#define W32KFAIL_GdiEngTextOut 0                              /* win11 */
#define W32KFAIL_GdiEngTransparentBlt 1                       /* win11 */
#define W32KFAIL_GdiEngUnlockSurface 1                        /* win11 */
#define W32KFAIL_GdiEnumObjects 1                             /* win11 */
#define W32KFAIL_GdiEudcLoadUnloadLink 0                      /* win11 */
#define W32KFAIL_GdiExtFloodFill 1                            /* win11 */
#define W32KFAIL_GdiFONTOBJ_cGetAllGlyphHandles 1             /* win11 */
#define W32KFAIL_GdiFONTOBJ_cGetGlyphs 1                      /* win11 */
#define W32KFAIL_GdiFONTOBJ_pQueryGlyphAttrs 1                /* win11 */
#define W32KFAIL_GdiFONTOBJ_pfdg 1                            /* win11 */
#define W32KFAIL_GdiFONTOBJ_pifi 1                            /* win11 */
#define W32KFAIL_GdiFONTOBJ_pvTrueTypeFontFile 1              /* win11 */
#define W32KFAIL_GdiFONTOBJ_pxoGetXform 1                     /* win11 */
#define W32KFAIL_GdiFONTOBJ_vGetInfo 1                        /* win11 */
#define W32KFAIL_GdiFlattenPath 1                             /* win11 */
#define W32KFAIL_GdiFontIsLinked 0                            /* win11 */
#define W32KFAIL_GdiForceUFIMapping 0                         /* win11 */
#define W32KFAIL_GdiFrameRgn 1                                /* win11 */
#define W32KFAIL_GdiFullscreenControl 1                       /* win11 */
#define W32KFAIL_GdiGetBoundsRect 1                           /* win11 */
#define W32KFAIL_GdiGetCharABCWidthsW 0                       /* win11 */
#define W32KFAIL_GdiGetCharacterPlacementW 0                  /* win11 */
#define W32KFAIL_GdiGetColorAdjustment 1                      /* win11 */
#define W32KFAIL_GdiGetColorSpaceforBitmap 1                  /* win11 */
#define W32KFAIL_GdiGetDeviceCaps 1                           /* win11 */
#define W32KFAIL_GdiGetDeviceCapsAll 1                        /* win11 */
#define W32KFAIL_GdiGetDeviceGammaRamp 1                      /* family default */
#define W32KFAIL_GdiGetDeviceWidth 1                          /* win11 */
#define W32KFAIL_GdiGetDhpdev 1                               /* win11 */
#define W32KFAIL_GdiGetETM 0                                  /* win11 */
#define W32KFAIL_GdiGetEmbUFI 0                               /* win11 */
#define W32KFAIL_GdiGetEmbedFonts -1                          /* win11 */
#define W32KFAIL_GdiGetEudcTimeStampEx 0                      /* win11 */
#define W32KFAIL_GdiGetFontResourceInfoInternalW 0            /* win11 */
#define W32KFAIL_GdiGetFontUnicodeRanges 0                    /* win11 */
#define W32KFAIL_GdiGetGlyphIndicesW -1                       /* win11 */
#define W32KFAIL_GdiGetGlyphIndicesWInternal -1               /* win11 */
#define W32KFAIL_GdiGetGlyphOutline -1                        /* win11 */
#define W32KFAIL_GdiGetKerningPairs 0                         /* win11 */
#define W32KFAIL_GdiGetLinkedUFIs 0                           /* win11 */
#define W32KFAIL_GdiGetMiterLimit 1                           /* win11 */
#define W32KFAIL_GdiGetMonitorID 0                            /* win11 */
#define W32KFAIL_GdiGetObjectBitmapHandle 1                   /* win11 */
#define W32KFAIL_GdiGetPath 1                                 /* win11 */
#define W32KFAIL_GdiGetPerBandInfo 1                          /* win11 */
#define W32KFAIL_GdiGetRealizationInfo 1                      /* win11 */
#define W32KFAIL_GdiGetServerMetaFileBits 1                   /* win11 */
#define W32KFAIL_GdiGetSpoolMessage 1                         /* win11 */
#define W32KFAIL_GdiGetStats 1                                /* win11 */
#define W32KFAIL_GdiGetStringBitmapW 1                        /* win11 */
#define W32KFAIL_GdiGetTextExtentExW 0                        /* win11 */
#define W32KFAIL_GdiGetUFI 0                                  /* win11 */
#define W32KFAIL_GdiGetUFIPathname 0                          /* win11 */
#define W32KFAIL_GdiGradientFill 1                            /* win11 */
#define W32KFAIL_GdiHT_Get8BPPFormatPalette 1                 /* win11 */
#define W32KFAIL_GdiHT_Get8BPPMaskPalette 1                   /* win11 */
#define W32KFAIL_GdiIcmBrushInfo 1                            /* win11 */
#define W32KFAIL_GdiInit 0                                    /* win11 */
#define W32KFAIL_GdiInitSpool 1                               /* win11 */
#define W32KFAIL_GdiMakeFontDir 0                             /* win11 */
#define W32KFAIL_GdiMakeInfoDC 1                              /* win11 */
#define W32KFAIL_GdiMakeObjectUnXferable 0                    /* win11 */
#define W32KFAIL_GdiMakeObjectXferable 0                      /* win11 */
#define W32KFAIL_GdiMirrorWindowOrg 1                         /* win11 */
#define W32KFAIL_GdiMonoBitmap 1                              /* win11 */
#define W32KFAIL_GdiMoveTo 1                                  /* win11 */
#define W32KFAIL_GdiOffsetClipRgn 1                           /* win11 */
#define W32KFAIL_GdiPATHOBJ_bEnum 1                           /* win11 */
#define W32KFAIL_GdiPATHOBJ_bEnumClipLines 1                  /* win11 */
#define W32KFAIL_GdiPATHOBJ_vEnumStart 1                      /* win11 */
#define W32KFAIL_GdiPATHOBJ_vEnumStartClipLines 1             /* win11 */
#define W32KFAIL_GdiPATHOBJ_vGetBounds 1                      /* win11 */
#define W32KFAIL_GdiPathToRegion 1                            /* win11 */
#define W32KFAIL_GdiPlgBlt 1                                  /* win11 */
#define W32KFAIL_GdiPolyDraw 1                                /* win11 */
#define W32KFAIL_GdiPolyTextOutW 1                            /* win11 */
#define W32KFAIL_GdiPtInRegion 1                              /* win11 */
#define W32KFAIL_GdiPtVisible 1                               /* win11 */
#define W32KFAIL_GdiQueryFonts 0                              /* win11 */
#define W32KFAIL_GdiRemoveFontResourceW 0                     /* win11 */
#define W32KFAIL_GdiRemoveMergeFont 0                         /* win11 */
#define W32KFAIL_GdiResetDC 1                                 /* win11 */
#define W32KFAIL_GdiResizePalette 1                           /* win11 */
#define W32KFAIL_GdiRoundRect 1                               /* win11 */
#define W32KFAIL_GdiSTROBJ_bEnum 1                            /* win11 */
#define W32KFAIL_GdiSTROBJ_bEnumPositionsOnly 1               /* win11 */
#define W32KFAIL_GdiSTROBJ_bGetAdvanceWidths 1                /* win11 */
#define W32KFAIL_GdiSTROBJ_dwGetCodePage 1                    /* win11 */
#define W32KFAIL_GdiSTROBJ_vEnumStart 1                       /* win11 */
#define W32KFAIL_GdiScaleViewportExtEx 1                      /* win11 */
#define W32KFAIL_GdiScaleWindowExtEx 1                        /* win11 */
#define W32KFAIL_GdiSelectBrush 1                             /* win11 */
#define W32KFAIL_GdiSelectClipPath 1                          /* win11 */
#define W32KFAIL_GdiSelectPen 1                               /* win11 */
#define W32KFAIL_GdiSetBitmapAttributes 1                     /* win11 */
#define W32KFAIL_GdiSetBrushAttributes 1                      /* win11 */
#define W32KFAIL_GdiSetColorAdjustment 1                      /* win11 */
#define W32KFAIL_GdiSetColorSpace 1                           /* win11 */
#define W32KFAIL_GdiSetDeviceGammaRamp 1                      /* family default */
#define W32KFAIL_GdiSetFontXform 0                            /* win11 */
#define W32KFAIL_GdiSetIcmMode 1                              /* win11 */
#define W32KFAIL_GdiSetLinkedUFIs 0                           /* win11 */
#define W32KFAIL_GdiSetMagicColors 1                          /* win11 */
#define W32KFAIL_GdiSetPUMPDOBJ 0                             /* win11 */
#define W32KFAIL_GdiSetPixelFormat 1                          /* win11 */
#define W32KFAIL_GdiSetRectRgn 1                              /* win11 */
#define W32KFAIL_GdiSetSizeDevice 1                           /* win11 */
#define W32KFAIL_GdiSetSystemPaletteUse 1                     /* win11 */
#define W32KFAIL_GdiSetTextJustification 0                    /* win11 */
#define W32KFAIL_GdiStartDoc 1                                /* win11 */
#define W32KFAIL_GdiStartPage 1                               /* win11 */
#define W32KFAIL_GdiStrokeAndFillPath 1                       /* win11 */
#define W32KFAIL_GdiStrokePath 1                              /* win11 */
#define W32KFAIL_GdiSwapBuffers 1                             /* win11 */
#define W32KFAIL_GdiTransparentBlt 1                          /* win11 */
#define W32KFAIL_GdiUMPDEngFreeUserMem 1                      /* win11 */
#define W32KFAIL_GdiUnloadPrinterDriver 1                     /* win11 */
#define W32KFAIL_GdiUnmapMemFont 1                            /* win11 */
#define W32KFAIL_GdiUpdateColors 1                            /* win11 */
#define W32KFAIL_GdiUpdateTransform 1                         /* win11 */
#define W32KFAIL_GdiWidenPath 1                               /* win11 */
#define W32KFAIL_GdiXFORMOBJ_bApplyXform 1                    /* win11 */
#define W32KFAIL_GdiXFORMOBJ_iGetXform 1                      /* win11 */
#define W32KFAIL_GdiXLATEOBJ_cGetPalette 1                    /* win11 */
#define W32KFAIL_GdiXLATEOBJ_hGetColorTransform 1             /* win11 */
#define W32KFAIL_GdiXLATEOBJ_iXlate 1                         /* win11 */
#define W32KFAIL_UserAssociateInputContext 1                  /* win11 */
#define W32KFAIL_UserBlockInput 0                             /* win11 */
#define W32KFAIL_UserBuildHimcList 1                          /* win11 */
#define W32KFAIL_UserBuildPropList 1                          /* win11 */
#define W32KFAIL_UserCallHwndOpt 0                            /* family default */
#define W32KFAIL_UserChangeDisplaySettings -1                 /* win11 */
#define W32KFAIL_UserChildWindowFromPointEx 0                 /* win11 */
#define W32KFAIL_UserClipCursor 0                             /* win11 */
#define W32KFAIL_UserCreateDesktop 0                          /* family default */
#define W32KFAIL_UserCreateInputContext 0                     /* win11 */
#define W32KFAIL_UserCreateWindowStation 0                    /* win11 */
#define W32KFAIL_UserCtxDisplayIOCtl 1                        /* win11 */
#define W32KFAIL_UserDdeGetQualityOfService 0                 /* family default */
#define W32KFAIL_UserDdeSetQualityOfService 0                 /* family default */
#define W32KFAIL_UserDestroyInputContext 0                    /* win11 */
#define W32KFAIL_UserDisableThreadIme 0                       /* win11 */
#define W32KFAIL_UserDragDetect 0                             /* win11 */
#define W32KFAIL_UserDragObject 0                             /* win11 */
#define W32KFAIL_UserDrawAnimatedRects 0                      /* win11 */
#define W32KFAIL_UserDrawCaption 0                            /* win11 */
#define W32KFAIL_UserDrawCaptionTemp 0                        /* win11 */
#define W32KFAIL_UserDrawMenuBarTemp 0                        /* win11 */
#define W32KFAIL_UserEndMenu 0                                /* win11 */
#define W32KFAIL_UserEvent 0                                  /* win11 */
#define W32KFAIL_UserFlashWindowEx 0                          /* win11 */
#define W32KFAIL_UserGetAppImeLevel 0                         /* win11 */
#define W32KFAIL_UserGetCaretPos 0                            /* win11 */
#define W32KFAIL_UserGetClipCursor 0                          /* win11 */
#define W32KFAIL_UserGetClipboardViewer 0                     /* win11 */
#define W32KFAIL_UserGetComboBoxInfo 0                        /* win11 */
#define W32KFAIL_UserGetCursorInfo 0                          /* win11 */
#define W32KFAIL_UserGetGuiResources 0                        /* win11 */
#define W32KFAIL_UserGetImeHotKey 0                           /* win11 */
#define W32KFAIL_UserGetImeInfoEx 0                           /* win11 */
#define W32KFAIL_UserGetInternalWindowPos 0                   /* family default */
#define W32KFAIL_UserGetKeyNameText 0                         /* win11 */
#define W32KFAIL_UserGetKeyboardLayoutName 0                  /* win11 */
#define W32KFAIL_UserGetLayeredWindowAttributes 0             /* win11 */
#define W32KFAIL_UserGetListBoxInfo 0                         /* win11 */
#define W32KFAIL_UserGetMenuIndex 0                           /* win11 */
#define W32KFAIL_UserGetMenuItemRect 0                        /* win11 */
#define W32KFAIL_UserGetMouseMovePointsEx -1                  /* win11 */
#define W32KFAIL_UserGetPriorityClipboardFormat 0             /* win11 */
#define W32KFAIL_UserGetRawInputBuffer -1                     /* win11 */
#define W32KFAIL_UserGetRawInputData -1                       /* win11 */
#define W32KFAIL_UserGetRawInputDeviceInfo -1                 /* win11 */
#define W32KFAIL_UserGetRawInputDeviceList -1                 /* win11 */
#define W32KFAIL_UserGetRegisteredRawInputDevices -1          /* win11 */
#define W32KFAIL_UserGetWOWClass 0                            /* win11 */
#define W32KFAIL_UserHardErrorControl 1                       /* win11 */
#define W32KFAIL_UserHiliteMenuItem 0                         /* win11 */
#define W32KFAIL_UserImpersonateDdeClientWindow 0             /* win11 */
#define W32KFAIL_UserInitTask 0                               /* family default */
#define W32KFAIL_UserInitialize 1                             /* win11 */
#define W32KFAIL_UserInitializeClientPfnArrays 1              /* win11 */
#define W32KFAIL_UserLoadKeyboardLayoutEx 0                   /* win11 */
#define W32KFAIL_UserLockWindowStation 0                      /* win11 */
#define W32KFAIL_UserLockWorkStation 0                        /* win11 */
#define W32KFAIL_UserMNDragLeave 0                            /* win11 */
#define W32KFAIL_UserMNDragOver 0                             /* win11 */
#define W32KFAIL_UserMenuItemFromPoint -1                     /* win11 */
#define W32KFAIL_UserMinMaximize 0                            /* win11 */
#define W32KFAIL_UserNotifyIMEStatus 0                        /* win11 */
#define W32KFAIL_UserOpenInputDesktop 0                       /* win11 */
#define W32KFAIL_UserPrintWindow 0                            /* win11 */
#define W32KFAIL_UserQueryInformationThread 1                 /* win11 */
#define W32KFAIL_UserQueryInputContext 0                      /* win11 */
#define W32KFAIL_UserQuerySendMessage 0                       /* family default */
#define W32KFAIL_UserRealChildWindowFromPoint 0               /* win11 */
#define W32KFAIL_UserRealWaitMessageEx 0                      /* win11 */
#define W32KFAIL_UserRegisterHotKey 0                         /* win11 */
#define W32KFAIL_UserRegisterRawInputDevices 0                /* win11 */
#define W32KFAIL_UserRegisterTasklist 0                       /* win11 */
#define W32KFAIL_UserRegisterUserApiHook 0                    /* win11 */
#define W32KFAIL_UserRemoteConnect 1                          /* win11 */
#define W32KFAIL_UserRemoteRedrawRectangle 1                  /* win11 */
#define W32KFAIL_UserRemoteRedrawScreen 1                     /* win11 */
#define W32KFAIL_UserRemoteStopScreenUpdates 1                /* win11 */
#define W32KFAIL_UserResolveDesktopForWOW 1                   /* win11 */
#define W32KFAIL_UserSetAppImeLevel 0                         /* win11 */
#define W32KFAIL_UserSetClassWord 0                           /* win11 */
#define W32KFAIL_UserSetCursorContents 0                      /* family default */
#define W32KFAIL_UserSetImeHotKey 0                           /* win11 */
#define W32KFAIL_UserSetImeInfoEx 0                           /* win11 */
#define W32KFAIL_UserSetImeOwnerWindow 0                      /* win11 */
#define W32KFAIL_UserSetInternalWindowPos 0                   /* win11 */
#define W32KFAIL_UserSetLayeredWindowAttributes 0             /* win11 */
#define W32KFAIL_UserSetLogonNotifyWindow 0                   /* family default */
#define W32KFAIL_UserSetMenu 0                                /* win11 */
#define W32KFAIL_UserSetMenuContextHelpId 0                   /* win11 */
#define W32KFAIL_UserSetMenuFlagRtoL 0                        /* win11 */
#define W32KFAIL_UserSetObjectInformation 0                   /* win11 */
#define W32KFAIL_UserSetShellWindowEx 0                       /* win11 */
#define W32KFAIL_UserSetSysColors 0                           /* win11 */
#define W32KFAIL_UserSetSystemCursor 0                        /* win11 */
#define W32KFAIL_UserSetSystemTimer 0                         /* win11 */
#define W32KFAIL_UserSetThreadLayoutHandles 0                 /* win11 */
#define W32KFAIL_UserSetWindowStationUser 0                   /* win11 */
#define W32KFAIL_UserSoundSentry 0                            /* win11 */
#define W32KFAIL_UserSwitchDesktop 0                          /* win11 */
#define W32KFAIL_UserTestForInteractiveUser 1                 /* win11 */
#define W32KFAIL_UserTrackPopupMenuEx 0                       /* win11 */
#define W32KFAIL_UserUnloadKeyboardLayout 0                   /* win11 */
#define W32KFAIL_UserUnlockWindowStation 0                    /* win11 */
#define W32KFAIL_UserUnregisterHotKey 0                       /* win11 */
#define W32KFAIL_UserUnregisterUserApiHook 0                  /* win11 */
#define W32KFAIL_UserUpdateInputContext 0                     /* win11 */
#define W32KFAIL_UserUpdateInstance 1                         /* win11 */
#define W32KFAIL_UserUpdateLayeredWindow 0                    /* win11 */
#define W32KFAIL_UserUpdatePerUserSystemParameters 0          /* win11 */
#define W32KFAIL_UserUserHandleGrantAccess 0                  /* win11 */
#define W32KFAIL_UserValidateHandleSecure 0                   /* win11 */
#define W32KFAIL_UserWaitForInputIdle -1                      /* win11 */
#define W32KFAIL_UserWaitForMsgAndEvent 0                     /* family default */
#define W32KFAIL_UserSetClassLongPtr 0                        /* win11 */
#define W32KFAIL_UserSetWindowLongPtr 0                       /* win11 */
#define W32KFAIL_UserWin32PoolAllocationStats 0               /* family default */
#define W32KFAIL_UserYieldTask 0                              /* family default */
#define W32KFAIL_DxEngGetRedirectionBitmap 1                  /* family default */
#define W32KFAIL_GdiDdDDICreateDCFromMemory 1                 /* win11 */
#define W32KFAIL_GdiDdDDIDestroyDCFromMemory 1                /* win11 */
#define W32KFAIL_GdiGetFontFamilyInfo 1                       /* family default */
#define W32KFAIL_GdiOffsetViewportOrgEx 1                     /* family default */
#define W32KFAIL_GdiOffsetWindowOrgEx 1                       /* family default */
#define W32KFAIL_GdiSetViewportOrgEx 1                        /* family default */
#define W32KFAIL_GdiSetWindowOrgEx 1                          /* family default */
#define W32KFAIL_UserDbgWin32HeapFail 0                       /* family default */
#define W32KFAIL_UserDbgWin32HeapStat 0                       /* family default */
#define W32KFAIL_UserGetMonitorInfo 0                         /* family default */
#define W32KFAIL_UserMonitorFromPoint 0                       /* family default */
#define W32KFAIL_UserMonitorFromRect 0                        /* family default */
#define W32KFAIL_UserMonitorFromWindow 0                      /* family default */
#define W32KFAIL_UserSetDbgTag 0                              /* family default */
#define W32KFAIL_UserSetDbgTagCount 0                         /* family default */
#define W32KFAIL_UserSetRipFlags 0                            /* family default */
#define W32KFAIL_UserSetScrollBarInfo 0                       /* family default */
#define W32KFAIL_GdiDdDDICheckExclusiveOwnership 0            /* win11 */
#define W32KFAIL_GdiDdDDICreateAllocation 1                   /* win11 */
#define W32KFAIL_GdiDdDDICheckMonitorPowerState 1             /* win11 */
#define W32KFAIL_GdiDdDDICheckOcclusion 1                     /* win11 */
#define W32KFAIL_GdiDdDDICloseAdapter 1                       /* win11 */
#define W32KFAIL_GdiDdDDICreateContext 1                      /* win11 */
#define W32KFAIL_GdiDdDDICreateDevice 1                       /* win11 */
#define W32KFAIL_GdiDdDDICreateOverlay 1                      /* win11 */
#define W32KFAIL_GdiDdDDICreateSynchronizationObject 1        /* win11 */
#define W32KFAIL_GdiDdDDIWaitForVerticalBlankEvent 1          /* win11 */
#define W32KFAIL_GdiDdDDIWaitForIdle 1                        /* win11 */
#define W32KFAIL_GdiDdDDIUpdateOverlay 1                      /* win11 */
#define W32KFAIL_GdiDdDDIUnlock 1                             /* win11 */
#define W32KFAIL_GdiDdDDIDestroyAllocation 1                  /* win11 */
#define W32KFAIL_GdiDdDDIDestroyContext 1                     /* win11 */
#define W32KFAIL_GdiDdDDIDestroyDevice 1                      /* win11 */
#define W32KFAIL_GdiDdDDIDestroyOverlay 1                     /* win11 */
#define W32KFAIL_GdiDdDDIDestroySynchronizationObject 1       /* win11 */
#define W32KFAIL_GdiDdDDIEscape 1                             /* win11 */
#define W32KFAIL_GdiDdDDIFlipOverlay 1                        /* win11 */
#define W32KFAIL_GdiDdDDIGetContextSchedulingPriority 1       /* win11 */
#define W32KFAIL_GdiDdDDIGetDeviceState 1                     /* win11 */
#define W32KFAIL_GdiDdDDIGetDisplayModeList 1                 /* win11 */
#define W32KFAIL_GdiDdDDIGetMultisampleMethodList 1           /* win11 */
#define W32KFAIL_GdiDdDDIGetPresentHistory 1                  /* win11 */
#define W32KFAIL_GdiDdDDIGetProcessSchedulingPriorityClass 1  /* win11 */
#define W32KFAIL_GdiDdDDIGetRuntimeData 1                     /* win11 */
#define W32KFAIL_GdiDdDDIGetScanLine 1                        /* win11 */
#define W32KFAIL_GdiDdDDIGetSharedPrimaryHandle 1             /* win11 */
#define W32KFAIL_GdiDdDDIInvalidateActiveVidPn 1              /* win11 */
#define W32KFAIL_GdiDdDDILock 1                               /* win11 */
#define W32KFAIL_GdiDdDDIOpenAdapterFromDeviceName 1          /* win11 */
#define W32KFAIL_GdiDdDDIOpenAdapterFromGdiDisplayName 1      /* family default */
#define W32KFAIL_GdiDdDDIOpenAdapterFromHdc 1                 /* win11 */
#define W32KFAIL_GdiDdDDIOpenResource 1                       /* win11 */
#define W32KFAIL_GdiDdDDIPollDisplayChildren 1                /* win11 */
#define W32KFAIL_GdiDdDDIPresent 1                            /* win11 */
#define W32KFAIL_GdiDdDDIQueryAdapterInfo 1                   /* win11 */
#define W32KFAIL_GdiDdDDIQueryAllocationResidency 1           /* win11 */
#define W32KFAIL_GdiDdDDIQueryResourceInfo 1                  /* win11 */
#define W32KFAIL_GdiDdDDIQueryStatistics 1                    /* win11 */
#define W32KFAIL_GdiDdDDIReleaseProcessVidPnSourceOwners 1    /* win11 */
#define W32KFAIL_GdiDdDDIRender 1                             /* win11 */
#define W32KFAIL_GdiDdDDISetAllocationPriority 1              /* win11 */
#define W32KFAIL_GdiDdDDISetContextSchedulingPriority 1       /* win11 */
#define W32KFAIL_GdiDdDDISetDisplayMode 1                     /* win11 */
#define W32KFAIL_GdiDdDDISetDisplayPrivateDriverFormat 1      /* family default */
#define W32KFAIL_GdiDdDDISetGammaRamp 1                       /* win11 */
#define W32KFAIL_GdiDdDDISetProcessSchedulingPriorityClass 1  /* win11 */
#define W32KFAIL_GdiDdDDISetQueuedLimit 1                     /* win11 */
#define W32KFAIL_GdiDdDDISetVidPnSourceOwner 1                /* win11 */
#define W32KFAIL_GdiDdDDISharedPrimaryLockNotification 1      /* win11 */
#define W32KFAIL_GdiDdDDISharedPrimaryUnLockNotification 1    /* win11 */
#define W32KFAIL_GdiDdDDISignalSynchronizationObject 1        /* win11 */
#define W32KFAIL_GdiDdDDIWaitForSynchronizationObject 1       /* win11 */
#define W32KFAIL_GdiGetFontFileData 1                         /* win11 */
#define W32KFAIL_GdiGetFontFileInfo 1                         /* win11 */
#define W32KFAIL_GdiGetFontRealizationInfo 1                  /* family default */
