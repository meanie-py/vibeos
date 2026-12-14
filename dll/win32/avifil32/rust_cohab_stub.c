/* avifil32 is Rust (sdk/lib/rust/avifil32-rust); a CMake target needs one TU. */
typedef int avifil32_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char avifil32_export_anchor_0 __asm__("_AVIBuildFilterA@12");
extern char avifil32_export_anchor_1 __asm__("_AVIBuildFilterW@12");
extern char avifil32_export_anchor_2 __asm__("_AVIClearClipboard@0");
extern char avifil32_export_anchor_3 __asm__("_AVIFileAddRef@4");
extern char avifil32_export_anchor_4 __asm__("_AVIFileCreateStreamA@12");
extern char avifil32_export_anchor_5 __asm__("_AVIFileCreateStreamW@12");
extern char avifil32_export_anchor_6 __asm__("_AVIFileEndRecord@4");
extern char avifil32_export_anchor_7 __asm__("_AVIFileExit@0");
extern char avifil32_export_anchor_8 __asm__("_AVIFileGetStream@16");
extern char avifil32_export_anchor_9 __asm__("_AVIFileInfoA@12");
extern char avifil32_export_anchor_10 __asm__("_AVIFileInfoW@12");
extern char avifil32_export_anchor_11 __asm__("_AVIFileInit@0");
extern char avifil32_export_anchor_12 __asm__("_AVIFileOpenA@16");
extern char avifil32_export_anchor_13 __asm__("_AVIFileOpenW@16");
extern char avifil32_export_anchor_14 __asm__("_AVIFileReadData@16");
extern char avifil32_export_anchor_15 __asm__("_AVIFileRelease@4");
extern char avifil32_export_anchor_16 __asm__("_AVIFileWriteData@16");
extern char avifil32_export_anchor_17 __asm__("_AVIGetFromClipboard@4");
extern char avifil32_export_anchor_18 __asm__("_AVIMakeCompressedStream@16");
extern char avifil32_export_anchor_19 __asm__("_AVIMakeFileFromStreams@12");
extern char avifil32_export_anchor_20 __asm__("_AVIMakeStreamFromClipboard@12");
extern char avifil32_export_anchor_21 __asm__("_AVIPutFileOnClipboard@4");
extern char avifil32_export_anchor_22 __asm__("_AVISaveA");
extern char avifil32_export_anchor_23 __asm__("_AVISaveOptions@20");
extern char avifil32_export_anchor_24 __asm__("_AVISaveOptionsFree@8");
extern char avifil32_export_anchor_25 __asm__("_AVISaveVA@24");
extern char avifil32_export_anchor_26 __asm__("_AVISaveVW@24");
extern char avifil32_export_anchor_27 __asm__("_AVISaveW");
extern char avifil32_export_anchor_28 __asm__("_AVIStreamAddRef@4");
extern char avifil32_export_anchor_29 __asm__("_AVIStreamBeginStreaming@16");
extern char avifil32_export_anchor_30 __asm__("_AVIStreamCreate@16");
extern char avifil32_export_anchor_31 __asm__("_AVIStreamEndStreaming@4");
extern char avifil32_export_anchor_32 __asm__("_AVIStreamFindSample@12");
extern char avifil32_export_anchor_33 __asm__("_AVIStreamGetFrame@8");
extern char avifil32_export_anchor_34 __asm__("_AVIStreamGetFrameClose@4");
extern char avifil32_export_anchor_35 __asm__("_AVIStreamGetFrameOpen@8");
extern char avifil32_export_anchor_36 __asm__("_AVIStreamInfoA@12");
extern char avifil32_export_anchor_37 __asm__("_AVIStreamInfoW@12");
extern char avifil32_export_anchor_38 __asm__("_AVIStreamLength@4");
extern char avifil32_export_anchor_39 __asm__("_AVIStreamOpenFromFileA@24");
extern char avifil32_export_anchor_40 __asm__("_AVIStreamOpenFromFileW@24");
extern char avifil32_export_anchor_41 __asm__("_AVIStreamRead@28");
extern char avifil32_export_anchor_42 __asm__("_AVIStreamReadData@16");
extern char avifil32_export_anchor_43 __asm__("_AVIStreamReadFormat@16");
extern char avifil32_export_anchor_44 __asm__("_AVIStreamRelease@4");
extern char avifil32_export_anchor_45 __asm__("_AVIStreamSampleToTime@8");
extern char avifil32_export_anchor_46 __asm__("_AVIStreamSetFormat@16");
extern char avifil32_export_anchor_47 __asm__("_AVIStreamStart@4");
extern char avifil32_export_anchor_48 __asm__("_AVIStreamTimeToSample@8");
extern char avifil32_export_anchor_49 __asm__("_AVIStreamWrite@32");
extern char avifil32_export_anchor_50 __asm__("_AVIStreamWriteData@16");
extern char avifil32_export_anchor_51 __asm__("_CreateEditableStream@8");
extern char avifil32_export_anchor_52 __asm__("_DllCanUnloadNow@0");
extern char avifil32_export_anchor_53 __asm__("_DllGetClassObject@12");
extern char avifil32_export_anchor_54 __asm__("_DllRegisterServer@0");
extern char avifil32_export_anchor_55 __asm__("_DllUnregisterServer@0");
extern char avifil32_export_anchor_56 __asm__("_EditStreamClone@8");
extern char avifil32_export_anchor_57 __asm__("_EditStreamCopy@16");
extern char avifil32_export_anchor_58 __asm__("_EditStreamCut@16");
extern char avifil32_export_anchor_59 __asm__("_EditStreamPaste@24");
extern char avifil32_export_anchor_60 __asm__("_EditStreamSetInfoA@12");
extern char avifil32_export_anchor_61 __asm__("_EditStreamSetInfoW@12");
extern char avifil32_export_anchor_62 __asm__("_EditStreamSetNameA@8");
extern char avifil32_export_anchor_63 __asm__("_EditStreamSetNameW@8");
__attribute__((used)) static const void *const avifil32_export_anchors[] = {
    &avifil32_export_anchor_0,
    &avifil32_export_anchor_1,
    &avifil32_export_anchor_2,
    &avifil32_export_anchor_3,
    &avifil32_export_anchor_4,
    &avifil32_export_anchor_5,
    &avifil32_export_anchor_6,
    &avifil32_export_anchor_7,
    &avifil32_export_anchor_8,
    &avifil32_export_anchor_9,
    &avifil32_export_anchor_10,
    &avifil32_export_anchor_11,
    &avifil32_export_anchor_12,
    &avifil32_export_anchor_13,
    &avifil32_export_anchor_14,
    &avifil32_export_anchor_15,
    &avifil32_export_anchor_16,
    &avifil32_export_anchor_17,
    &avifil32_export_anchor_18,
    &avifil32_export_anchor_19,
    &avifil32_export_anchor_20,
    &avifil32_export_anchor_21,
    &avifil32_export_anchor_22,
    &avifil32_export_anchor_23,
    &avifil32_export_anchor_24,
    &avifil32_export_anchor_25,
    &avifil32_export_anchor_26,
    &avifil32_export_anchor_27,
    &avifil32_export_anchor_28,
    &avifil32_export_anchor_29,
    &avifil32_export_anchor_30,
    &avifil32_export_anchor_31,
    &avifil32_export_anchor_32,
    &avifil32_export_anchor_33,
    &avifil32_export_anchor_34,
    &avifil32_export_anchor_35,
    &avifil32_export_anchor_36,
    &avifil32_export_anchor_37,
    &avifil32_export_anchor_38,
    &avifil32_export_anchor_39,
    &avifil32_export_anchor_40,
    &avifil32_export_anchor_41,
    &avifil32_export_anchor_42,
    &avifil32_export_anchor_43,
    &avifil32_export_anchor_44,
    &avifil32_export_anchor_45,
    &avifil32_export_anchor_46,
    &avifil32_export_anchor_47,
    &avifil32_export_anchor_48,
    &avifil32_export_anchor_49,
    &avifil32_export_anchor_50,
    &avifil32_export_anchor_51,
    &avifil32_export_anchor_52,
    &avifil32_export_anchor_53,
    &avifil32_export_anchor_54,
    &avifil32_export_anchor_55,
    &avifil32_export_anchor_56,
    &avifil32_export_anchor_57,
    &avifil32_export_anchor_58,
    &avifil32_export_anchor_59,
    &avifil32_export_anchor_60,
    &avifil32_export_anchor_61,
    &avifil32_export_anchor_62,
    &avifil32_export_anchor_63,
    0,
};
#elif defined(__x86_64__)
extern char avifil32_export_anchor_0 __asm__("AVIBuildFilterA");
extern char avifil32_export_anchor_1 __asm__("AVIBuildFilterW");
extern char avifil32_export_anchor_2 __asm__("AVIClearClipboard");
extern char avifil32_export_anchor_3 __asm__("AVIFileAddRef");
extern char avifil32_export_anchor_4 __asm__("AVIFileCreateStreamA");
extern char avifil32_export_anchor_5 __asm__("AVIFileCreateStreamW");
extern char avifil32_export_anchor_6 __asm__("AVIFileEndRecord");
extern char avifil32_export_anchor_7 __asm__("AVIFileExit");
extern char avifil32_export_anchor_8 __asm__("AVIFileGetStream");
extern char avifil32_export_anchor_9 __asm__("AVIFileInfoA");
extern char avifil32_export_anchor_10 __asm__("AVIFileInfoW");
extern char avifil32_export_anchor_11 __asm__("AVIFileInit");
extern char avifil32_export_anchor_12 __asm__("AVIFileOpenA");
extern char avifil32_export_anchor_13 __asm__("AVIFileOpenW");
extern char avifil32_export_anchor_14 __asm__("AVIFileReadData");
extern char avifil32_export_anchor_15 __asm__("AVIFileRelease");
extern char avifil32_export_anchor_16 __asm__("AVIFileWriteData");
extern char avifil32_export_anchor_17 __asm__("AVIGetFromClipboard");
extern char avifil32_export_anchor_18 __asm__("AVIMakeCompressedStream");
extern char avifil32_export_anchor_19 __asm__("AVIMakeFileFromStreams");
extern char avifil32_export_anchor_20 __asm__("AVIMakeStreamFromClipboard");
extern char avifil32_export_anchor_21 __asm__("AVIPutFileOnClipboard");
extern char avifil32_export_anchor_22 __asm__("AVISaveA");
extern char avifil32_export_anchor_23 __asm__("AVISaveOptions");
extern char avifil32_export_anchor_24 __asm__("AVISaveOptionsFree");
extern char avifil32_export_anchor_25 __asm__("AVISaveVA");
extern char avifil32_export_anchor_26 __asm__("AVISaveVW");
extern char avifil32_export_anchor_27 __asm__("AVISaveW");
extern char avifil32_export_anchor_28 __asm__("AVIStreamAddRef");
extern char avifil32_export_anchor_29 __asm__("AVIStreamBeginStreaming");
extern char avifil32_export_anchor_30 __asm__("AVIStreamCreate");
extern char avifil32_export_anchor_31 __asm__("AVIStreamEndStreaming");
extern char avifil32_export_anchor_32 __asm__("AVIStreamFindSample");
extern char avifil32_export_anchor_33 __asm__("AVIStreamGetFrame");
extern char avifil32_export_anchor_34 __asm__("AVIStreamGetFrameClose");
extern char avifil32_export_anchor_35 __asm__("AVIStreamGetFrameOpen");
extern char avifil32_export_anchor_36 __asm__("AVIStreamInfoA");
extern char avifil32_export_anchor_37 __asm__("AVIStreamInfoW");
extern char avifil32_export_anchor_38 __asm__("AVIStreamLength");
extern char avifil32_export_anchor_39 __asm__("AVIStreamOpenFromFileA");
extern char avifil32_export_anchor_40 __asm__("AVIStreamOpenFromFileW");
extern char avifil32_export_anchor_41 __asm__("AVIStreamRead");
extern char avifil32_export_anchor_42 __asm__("AVIStreamReadData");
extern char avifil32_export_anchor_43 __asm__("AVIStreamReadFormat");
extern char avifil32_export_anchor_44 __asm__("AVIStreamRelease");
extern char avifil32_export_anchor_45 __asm__("AVIStreamSampleToTime");
extern char avifil32_export_anchor_46 __asm__("AVIStreamSetFormat");
extern char avifil32_export_anchor_47 __asm__("AVIStreamStart");
extern char avifil32_export_anchor_48 __asm__("AVIStreamTimeToSample");
extern char avifil32_export_anchor_49 __asm__("AVIStreamWrite");
extern char avifil32_export_anchor_50 __asm__("AVIStreamWriteData");
extern char avifil32_export_anchor_51 __asm__("CreateEditableStream");
extern char avifil32_export_anchor_52 __asm__("DllCanUnloadNow");
extern char avifil32_export_anchor_53 __asm__("DllGetClassObject");
extern char avifil32_export_anchor_54 __asm__("DllRegisterServer");
extern char avifil32_export_anchor_55 __asm__("DllUnregisterServer");
extern char avifil32_export_anchor_56 __asm__("EditStreamClone");
extern char avifil32_export_anchor_57 __asm__("EditStreamCopy");
extern char avifil32_export_anchor_58 __asm__("EditStreamCut");
extern char avifil32_export_anchor_59 __asm__("EditStreamPaste");
extern char avifil32_export_anchor_60 __asm__("EditStreamSetInfoA");
extern char avifil32_export_anchor_61 __asm__("EditStreamSetInfoW");
extern char avifil32_export_anchor_62 __asm__("EditStreamSetNameA");
extern char avifil32_export_anchor_63 __asm__("EditStreamSetNameW");
__attribute__((used)) static const void *const avifil32_export_anchors[] = {
    &avifil32_export_anchor_0,
    &avifil32_export_anchor_1,
    &avifil32_export_anchor_2,
    &avifil32_export_anchor_3,
    &avifil32_export_anchor_4,
    &avifil32_export_anchor_5,
    &avifil32_export_anchor_6,
    &avifil32_export_anchor_7,
    &avifil32_export_anchor_8,
    &avifil32_export_anchor_9,
    &avifil32_export_anchor_10,
    &avifil32_export_anchor_11,
    &avifil32_export_anchor_12,
    &avifil32_export_anchor_13,
    &avifil32_export_anchor_14,
    &avifil32_export_anchor_15,
    &avifil32_export_anchor_16,
    &avifil32_export_anchor_17,
    &avifil32_export_anchor_18,
    &avifil32_export_anchor_19,
    &avifil32_export_anchor_20,
    &avifil32_export_anchor_21,
    &avifil32_export_anchor_22,
    &avifil32_export_anchor_23,
    &avifil32_export_anchor_24,
    &avifil32_export_anchor_25,
    &avifil32_export_anchor_26,
    &avifil32_export_anchor_27,
    &avifil32_export_anchor_28,
    &avifil32_export_anchor_29,
    &avifil32_export_anchor_30,
    &avifil32_export_anchor_31,
    &avifil32_export_anchor_32,
    &avifil32_export_anchor_33,
    &avifil32_export_anchor_34,
    &avifil32_export_anchor_35,
    &avifil32_export_anchor_36,
    &avifil32_export_anchor_37,
    &avifil32_export_anchor_38,
    &avifil32_export_anchor_39,
    &avifil32_export_anchor_40,
    &avifil32_export_anchor_41,
    &avifil32_export_anchor_42,
    &avifil32_export_anchor_43,
    &avifil32_export_anchor_44,
    &avifil32_export_anchor_45,
    &avifil32_export_anchor_46,
    &avifil32_export_anchor_47,
    &avifil32_export_anchor_48,
    &avifil32_export_anchor_49,
    &avifil32_export_anchor_50,
    &avifil32_export_anchor_51,
    &avifil32_export_anchor_52,
    &avifil32_export_anchor_53,
    &avifil32_export_anchor_54,
    &avifil32_export_anchor_55,
    &avifil32_export_anchor_56,
    &avifil32_export_anchor_57,
    &avifil32_export_anchor_58,
    &avifil32_export_anchor_59,
    &avifil32_export_anchor_60,
    &avifil32_export_anchor_61,
    &avifil32_export_anchor_62,
    &avifil32_export_anchor_63,
    0,
};
#elif defined(__aarch64__)
extern char avifil32_export_anchor_0 __asm__("AVIBuildFilterA");
extern char avifil32_export_anchor_1 __asm__("AVIBuildFilterW");
extern char avifil32_export_anchor_2 __asm__("AVIClearClipboard");
extern char avifil32_export_anchor_3 __asm__("AVIFileAddRef");
extern char avifil32_export_anchor_4 __asm__("AVIFileCreateStreamA");
extern char avifil32_export_anchor_5 __asm__("AVIFileCreateStreamW");
extern char avifil32_export_anchor_6 __asm__("AVIFileEndRecord");
extern char avifil32_export_anchor_7 __asm__("AVIFileExit");
extern char avifil32_export_anchor_8 __asm__("AVIFileGetStream");
extern char avifil32_export_anchor_9 __asm__("AVIFileInfoA");
extern char avifil32_export_anchor_10 __asm__("AVIFileInfoW");
extern char avifil32_export_anchor_11 __asm__("AVIFileInit");
extern char avifil32_export_anchor_12 __asm__("AVIFileOpenA");
extern char avifil32_export_anchor_13 __asm__("AVIFileOpenW");
extern char avifil32_export_anchor_14 __asm__("AVIFileReadData");
extern char avifil32_export_anchor_15 __asm__("AVIFileRelease");
extern char avifil32_export_anchor_16 __asm__("AVIFileWriteData");
extern char avifil32_export_anchor_17 __asm__("AVIGetFromClipboard");
extern char avifil32_export_anchor_18 __asm__("AVIMakeCompressedStream");
extern char avifil32_export_anchor_19 __asm__("AVIMakeFileFromStreams");
extern char avifil32_export_anchor_20 __asm__("AVIMakeStreamFromClipboard");
extern char avifil32_export_anchor_21 __asm__("AVIPutFileOnClipboard");
extern char avifil32_export_anchor_22 __asm__("AVISaveA");
extern char avifil32_export_anchor_23 __asm__("AVISaveOptions");
extern char avifil32_export_anchor_24 __asm__("AVISaveOptionsFree");
extern char avifil32_export_anchor_25 __asm__("AVISaveVA");
extern char avifil32_export_anchor_26 __asm__("AVISaveVW");
extern char avifil32_export_anchor_27 __asm__("AVISaveW");
extern char avifil32_export_anchor_28 __asm__("AVIStreamAddRef");
extern char avifil32_export_anchor_29 __asm__("AVIStreamBeginStreaming");
extern char avifil32_export_anchor_30 __asm__("AVIStreamCreate");
extern char avifil32_export_anchor_31 __asm__("AVIStreamEndStreaming");
extern char avifil32_export_anchor_32 __asm__("AVIStreamFindSample");
extern char avifil32_export_anchor_33 __asm__("AVIStreamGetFrame");
extern char avifil32_export_anchor_34 __asm__("AVIStreamGetFrameClose");
extern char avifil32_export_anchor_35 __asm__("AVIStreamGetFrameOpen");
extern char avifil32_export_anchor_36 __asm__("AVIStreamInfoA");
extern char avifil32_export_anchor_37 __asm__("AVIStreamInfoW");
extern char avifil32_export_anchor_38 __asm__("AVIStreamLength");
extern char avifil32_export_anchor_39 __asm__("AVIStreamOpenFromFileA");
extern char avifil32_export_anchor_40 __asm__("AVIStreamOpenFromFileW");
extern char avifil32_export_anchor_41 __asm__("AVIStreamRead");
extern char avifil32_export_anchor_42 __asm__("AVIStreamReadData");
extern char avifil32_export_anchor_43 __asm__("AVIStreamReadFormat");
extern char avifil32_export_anchor_44 __asm__("AVIStreamRelease");
extern char avifil32_export_anchor_45 __asm__("AVIStreamSampleToTime");
extern char avifil32_export_anchor_46 __asm__("AVIStreamSetFormat");
extern char avifil32_export_anchor_47 __asm__("AVIStreamStart");
extern char avifil32_export_anchor_48 __asm__("AVIStreamTimeToSample");
extern char avifil32_export_anchor_49 __asm__("AVIStreamWrite");
extern char avifil32_export_anchor_50 __asm__("AVIStreamWriteData");
extern char avifil32_export_anchor_51 __asm__("CreateEditableStream");
extern char avifil32_export_anchor_52 __asm__("DllCanUnloadNow");
extern char avifil32_export_anchor_53 __asm__("DllGetClassObject");
extern char avifil32_export_anchor_54 __asm__("DllRegisterServer");
extern char avifil32_export_anchor_55 __asm__("DllUnregisterServer");
extern char avifil32_export_anchor_56 __asm__("EditStreamClone");
extern char avifil32_export_anchor_57 __asm__("EditStreamCopy");
extern char avifil32_export_anchor_58 __asm__("EditStreamCut");
extern char avifil32_export_anchor_59 __asm__("EditStreamPaste");
extern char avifil32_export_anchor_60 __asm__("EditStreamSetInfoA");
extern char avifil32_export_anchor_61 __asm__("EditStreamSetInfoW");
extern char avifil32_export_anchor_62 __asm__("EditStreamSetNameA");
extern char avifil32_export_anchor_63 __asm__("EditStreamSetNameW");
__attribute__((used)) static const void *const avifil32_export_anchors[] = {
    &avifil32_export_anchor_0,
    &avifil32_export_anchor_1,
    &avifil32_export_anchor_2,
    &avifil32_export_anchor_3,
    &avifil32_export_anchor_4,
    &avifil32_export_anchor_5,
    &avifil32_export_anchor_6,
    &avifil32_export_anchor_7,
    &avifil32_export_anchor_8,
    &avifil32_export_anchor_9,
    &avifil32_export_anchor_10,
    &avifil32_export_anchor_11,
    &avifil32_export_anchor_12,
    &avifil32_export_anchor_13,
    &avifil32_export_anchor_14,
    &avifil32_export_anchor_15,
    &avifil32_export_anchor_16,
    &avifil32_export_anchor_17,
    &avifil32_export_anchor_18,
    &avifil32_export_anchor_19,
    &avifil32_export_anchor_20,
    &avifil32_export_anchor_21,
    &avifil32_export_anchor_22,
    &avifil32_export_anchor_23,
    &avifil32_export_anchor_24,
    &avifil32_export_anchor_25,
    &avifil32_export_anchor_26,
    &avifil32_export_anchor_27,
    &avifil32_export_anchor_28,
    &avifil32_export_anchor_29,
    &avifil32_export_anchor_30,
    &avifil32_export_anchor_31,
    &avifil32_export_anchor_32,
    &avifil32_export_anchor_33,
    &avifil32_export_anchor_34,
    &avifil32_export_anchor_35,
    &avifil32_export_anchor_36,
    &avifil32_export_anchor_37,
    &avifil32_export_anchor_38,
    &avifil32_export_anchor_39,
    &avifil32_export_anchor_40,
    &avifil32_export_anchor_41,
    &avifil32_export_anchor_42,
    &avifil32_export_anchor_43,
    &avifil32_export_anchor_44,
    &avifil32_export_anchor_45,
    &avifil32_export_anchor_46,
    &avifil32_export_anchor_47,
    &avifil32_export_anchor_48,
    &avifil32_export_anchor_49,
    &avifil32_export_anchor_50,
    &avifil32_export_anchor_51,
    &avifil32_export_anchor_52,
    &avifil32_export_anchor_53,
    &avifil32_export_anchor_54,
    &avifil32_export_anchor_55,
    &avifil32_export_anchor_56,
    &avifil32_export_anchor_57,
    &avifil32_export_anchor_58,
    &avifil32_export_anchor_59,
    &avifil32_export_anchor_60,
    &avifil32_export_anchor_61,
    &avifil32_export_anchor_62,
    &avifil32_export_anchor_63,
    0,
};
#endif
