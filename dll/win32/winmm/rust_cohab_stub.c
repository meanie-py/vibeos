/* winmm is Rust (sdk/lib/rust/winmm-rust); a CMake target needs one TU. */
typedef int winmm_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char winmm_export_anchor_0 __asm__("_CloseDriver@12");
extern char winmm_export_anchor_1 __asm__("_DefDriverProc@20");
extern char winmm_export_anchor_2 __asm__("_DriverCallback@28");
extern char winmm_export_anchor_3 __asm__("_GetDriverFlags@4");
extern char winmm_export_anchor_4 __asm__("_GetDriverModuleHandle@4");
extern char winmm_export_anchor_5 __asm__("_OpenDriver@12");
extern char winmm_export_anchor_6 __asm__("_OpenDriverA@12");
extern char winmm_export_anchor_7 __asm__("_PlaySoundA@12");
extern char winmm_export_anchor_8 __asm__("_PlaySoundW@12");
extern char winmm_export_anchor_9 __asm__("_SendDriverMessage@16");
extern char winmm_export_anchor_10 __asm__("_auxGetDevCapsA@12");
extern char winmm_export_anchor_11 __asm__("_auxGetDevCapsW@12");
extern char winmm_export_anchor_12 __asm__("_auxGetNumDevs@0");
extern char winmm_export_anchor_13 __asm__("_auxGetVolume@8");
extern char winmm_export_anchor_14 __asm__("_auxOutMessage@16");
extern char winmm_export_anchor_15 __asm__("_auxSetVolume@8");
extern char winmm_export_anchor_16 __asm__("_joyConfigChanged@4");
extern char winmm_export_anchor_17 __asm__("_joyGetDevCapsA@12");
extern char winmm_export_anchor_18 __asm__("_joyGetDevCapsW@12");
extern char winmm_export_anchor_19 __asm__("_joyGetNumDevs@0");
extern char winmm_export_anchor_20 __asm__("_joyGetPos@8");
extern char winmm_export_anchor_21 __asm__("_joyGetPosEx@8");
extern char winmm_export_anchor_22 __asm__("_joyGetThreshold@8");
extern char winmm_export_anchor_23 __asm__("_joyReleaseCapture@4");
extern char winmm_export_anchor_24 __asm__("_joySetCapture@16");
extern char winmm_export_anchor_25 __asm__("_joySetThreshold@8");
extern char winmm_export_anchor_26 __asm__("_mciDriverNotify@12");
extern char winmm_export_anchor_27 __asm__("_mciDriverYield@4");
extern char winmm_export_anchor_28 __asm__("_mciExecute@4");
extern char winmm_export_anchor_29 __asm__("_mciFreeCommandResource@4");
extern char winmm_export_anchor_30 __asm__("_mciGetCreatorTask@4");
extern char winmm_export_anchor_31 __asm__("_mciGetDeviceIDA@4");
extern char winmm_export_anchor_32 __asm__("_mciGetDeviceIDFromElementIDA@8");
extern char winmm_export_anchor_33 __asm__("_mciGetDeviceIDFromElementIDW@8");
extern char winmm_export_anchor_34 __asm__("_mciGetDeviceIDW@4");
extern char winmm_export_anchor_35 __asm__("_mciGetDriverData@4");
extern char winmm_export_anchor_36 __asm__("_mciGetErrorStringA@12");
extern char winmm_export_anchor_37 __asm__("_mciGetErrorStringW@12");
extern char winmm_export_anchor_38 __asm__("_mciGetYieldProc@8");
extern char winmm_export_anchor_39 __asm__("_mciLoadCommandResource@12");
extern char winmm_export_anchor_40 __asm__("_mciSendCommandA@16");
extern char winmm_export_anchor_41 __asm__("_mciSendCommandW@16");
extern char winmm_export_anchor_42 __asm__("_mciSendStringA@16");
extern char winmm_export_anchor_43 __asm__("_mciSendStringW@16");
extern char winmm_export_anchor_44 __asm__("_mciSetDriverData@8");
extern char winmm_export_anchor_45 __asm__("_mciSetYieldProc@12");
extern char winmm_export_anchor_46 __asm__("_midiConnect@12");
extern char winmm_export_anchor_47 __asm__("_midiDisconnect@12");
extern char winmm_export_anchor_48 __asm__("_midiInAddBuffer@12");
extern char winmm_export_anchor_49 __asm__("_midiInClose@4");
extern char winmm_export_anchor_50 __asm__("_midiInGetDevCapsA@12");
extern char winmm_export_anchor_51 __asm__("_midiInGetDevCapsW@12");
extern char winmm_export_anchor_52 __asm__("_midiInGetID@8");
extern char winmm_export_anchor_53 __asm__("_midiInGetNumDevs@0");
extern char winmm_export_anchor_54 __asm__("_midiInMessage@16");
extern char winmm_export_anchor_55 __asm__("_midiInOpen@20");
extern char winmm_export_anchor_56 __asm__("_midiInPrepareHeader@12");
extern char winmm_export_anchor_57 __asm__("_midiInReset@4");
extern char winmm_export_anchor_58 __asm__("_midiInStart@4");
extern char winmm_export_anchor_59 __asm__("_midiInStop@4");
extern char winmm_export_anchor_60 __asm__("_midiInUnprepareHeader@12");
extern char winmm_export_anchor_61 __asm__("_midiOutCacheDrumPatches@16");
extern char winmm_export_anchor_62 __asm__("_midiOutCachePatches@16");
extern char winmm_export_anchor_63 __asm__("_midiOutClose@4");
extern char winmm_export_anchor_64 __asm__("_midiOutGetDevCapsA@12");
extern char winmm_export_anchor_65 __asm__("_midiOutGetDevCapsW@12");
extern char winmm_export_anchor_66 __asm__("_midiOutGetErrorTextA@12");
extern char winmm_export_anchor_67 __asm__("_midiOutGetErrorTextW@12");
extern char winmm_export_anchor_68 __asm__("_midiOutGetID@8");
extern char winmm_export_anchor_69 __asm__("_midiOutGetNumDevs@0");
extern char winmm_export_anchor_70 __asm__("_midiOutGetVolume@8");
extern char winmm_export_anchor_71 __asm__("_midiOutLongMsg@12");
extern char winmm_export_anchor_72 __asm__("_midiOutMessage@16");
extern char winmm_export_anchor_73 __asm__("_midiOutOpen@20");
extern char winmm_export_anchor_74 __asm__("_midiOutPrepareHeader@12");
extern char winmm_export_anchor_75 __asm__("_midiOutReset@4");
extern char winmm_export_anchor_76 __asm__("_midiOutSetVolume@8");
extern char winmm_export_anchor_77 __asm__("_midiOutShortMsg@8");
extern char winmm_export_anchor_78 __asm__("_midiOutUnprepareHeader@12");
extern char winmm_export_anchor_79 __asm__("_midiStreamClose@4");
extern char winmm_export_anchor_80 __asm__("_midiStreamOpen@24");
extern char winmm_export_anchor_81 __asm__("_midiStreamOut@12");
extern char winmm_export_anchor_82 __asm__("_midiStreamPause@4");
extern char winmm_export_anchor_83 __asm__("_midiStreamPosition@12");
extern char winmm_export_anchor_84 __asm__("_midiStreamProperty@12");
extern char winmm_export_anchor_85 __asm__("_midiStreamRestart@4");
extern char winmm_export_anchor_86 __asm__("_midiStreamStop@4");
extern char winmm_export_anchor_87 __asm__("_mixerClose@4");
extern char winmm_export_anchor_88 __asm__("_mixerGetControlDetailsA@12");
extern char winmm_export_anchor_89 __asm__("_mixerGetControlDetailsW@12");
extern char winmm_export_anchor_90 __asm__("_mixerGetDevCapsA@12");
extern char winmm_export_anchor_91 __asm__("_mixerGetDevCapsW@12");
extern char winmm_export_anchor_92 __asm__("_mixerGetID@12");
extern char winmm_export_anchor_93 __asm__("_mixerGetLineControlsA@12");
extern char winmm_export_anchor_94 __asm__("_mixerGetLineControlsW@12");
extern char winmm_export_anchor_95 __asm__("_mixerGetLineInfoA@12");
extern char winmm_export_anchor_96 __asm__("_mixerGetLineInfoW@12");
extern char winmm_export_anchor_97 __asm__("_mixerGetNumDevs@0");
extern char winmm_export_anchor_98 __asm__("_mixerMessage@16");
extern char winmm_export_anchor_99 __asm__("_mixerOpen@20");
extern char winmm_export_anchor_100 __asm__("_mixerSetControlDetails@12");
extern char winmm_export_anchor_101 __asm__("_mmGetCurrentTask@0");
extern char winmm_export_anchor_102 __asm__("_mmTaskBlock@4");
extern char winmm_export_anchor_103 __asm__("_mmTaskCreate@12");
extern char winmm_export_anchor_104 __asm__("_mmTaskSignal@4");
extern char winmm_export_anchor_105 __asm__("_mmTaskYield@0");
extern char winmm_export_anchor_106 __asm__("_mmioAdvance@12");
extern char winmm_export_anchor_107 __asm__("_mmioAscend@12");
extern char winmm_export_anchor_108 __asm__("_mmioClose@8");
extern char winmm_export_anchor_109 __asm__("_mmioCreateChunk@12");
extern char winmm_export_anchor_110 __asm__("_mmioDescend@16");
extern char winmm_export_anchor_111 __asm__("_mmioFlush@8");
extern char winmm_export_anchor_112 __asm__("_mmioGetInfo@12");
extern char winmm_export_anchor_113 __asm__("_mmioInstallIOProcA@12");
extern char winmm_export_anchor_114 __asm__("_mmioInstallIOProcW@12");
extern char winmm_export_anchor_115 __asm__("_mmioOpenA@12");
extern char winmm_export_anchor_116 __asm__("_mmioOpenW@12");
extern char winmm_export_anchor_117 __asm__("_mmioRead@12");
extern char winmm_export_anchor_118 __asm__("_mmioRenameA@16");
extern char winmm_export_anchor_119 __asm__("_mmioRenameW@16");
extern char winmm_export_anchor_120 __asm__("_mmioSeek@12");
extern char winmm_export_anchor_121 __asm__("_mmioSendMessage@16");
extern char winmm_export_anchor_122 __asm__("_mmioSetBuffer@16");
extern char winmm_export_anchor_123 __asm__("_mmioSetInfo@12");
extern char winmm_export_anchor_124 __asm__("_mmioStringToFOURCCA@8");
extern char winmm_export_anchor_125 __asm__("_mmioStringToFOURCCW@8");
extern char winmm_export_anchor_126 __asm__("_mmioWrite@12");
extern char winmm_export_anchor_127 __asm__("_mmsystemGetVersion@0");
extern char winmm_export_anchor_128 __asm__("_sndPlaySoundA@8");
extern char winmm_export_anchor_129 __asm__("_sndPlaySoundW@8");
extern char winmm_export_anchor_130 __asm__("_timeBeginPeriod@4");
extern char winmm_export_anchor_131 __asm__("_timeEndPeriod@4");
extern char winmm_export_anchor_132 __asm__("_timeGetDevCaps@8");
extern char winmm_export_anchor_133 __asm__("_timeGetSystemTime@8");
extern char winmm_export_anchor_134 __asm__("_timeGetTime@0");
extern char winmm_export_anchor_135 __asm__("_timeKillEvent@4");
extern char winmm_export_anchor_136 __asm__("_timeSetEvent@20");
extern char winmm_export_anchor_137 __asm__("_waveInAddBuffer@12");
extern char winmm_export_anchor_138 __asm__("_waveInClose@4");
extern char winmm_export_anchor_139 __asm__("_waveInGetDevCapsA@12");
extern char winmm_export_anchor_140 __asm__("_waveInGetDevCapsW@12");
extern char winmm_export_anchor_141 __asm__("_waveInGetID@8");
extern char winmm_export_anchor_142 __asm__("_waveInGetNumDevs@0");
extern char winmm_export_anchor_143 __asm__("_waveInGetPosition@12");
extern char winmm_export_anchor_144 __asm__("_waveInMessage@16");
extern char winmm_export_anchor_145 __asm__("_waveInOpen@24");
extern char winmm_export_anchor_146 __asm__("_waveInPrepareHeader@12");
extern char winmm_export_anchor_147 __asm__("_waveInReset@4");
extern char winmm_export_anchor_148 __asm__("_waveInStart@4");
extern char winmm_export_anchor_149 __asm__("_waveInStop@4");
extern char winmm_export_anchor_150 __asm__("_waveInUnprepareHeader@12");
extern char winmm_export_anchor_151 __asm__("_waveOutBreakLoop@4");
extern char winmm_export_anchor_152 __asm__("_waveOutClose@4");
extern char winmm_export_anchor_153 __asm__("_waveOutGetDevCapsA@12");
extern char winmm_export_anchor_154 __asm__("_waveOutGetDevCapsW@12");
extern char winmm_export_anchor_155 __asm__("_waveOutGetErrorTextA@12");
extern char winmm_export_anchor_156 __asm__("_waveOutGetErrorTextW@12");
extern char winmm_export_anchor_157 __asm__("_waveOutGetID@8");
extern char winmm_export_anchor_158 __asm__("_waveOutGetNumDevs@0");
extern char winmm_export_anchor_159 __asm__("_waveOutGetPitch@8");
extern char winmm_export_anchor_160 __asm__("_waveOutGetPlaybackRate@8");
extern char winmm_export_anchor_161 __asm__("_waveOutGetPosition@12");
extern char winmm_export_anchor_162 __asm__("_waveOutGetVolume@8");
extern char winmm_export_anchor_163 __asm__("_waveOutMessage@16");
extern char winmm_export_anchor_164 __asm__("_waveOutOpen@24");
extern char winmm_export_anchor_165 __asm__("_waveOutPause@4");
extern char winmm_export_anchor_166 __asm__("_waveOutPrepareHeader@12");
extern char winmm_export_anchor_167 __asm__("_waveOutReset@4");
extern char winmm_export_anchor_168 __asm__("_waveOutRestart@4");
extern char winmm_export_anchor_169 __asm__("_waveOutSetPitch@8");
extern char winmm_export_anchor_170 __asm__("_waveOutSetPlaybackRate@8");
extern char winmm_export_anchor_171 __asm__("_waveOutSetVolume@8");
extern char winmm_export_anchor_172 __asm__("_waveOutUnprepareHeader@12");
extern char winmm_export_anchor_173 __asm__("_waveOutWrite@12");
__attribute__((used)) static const void *const winmm_export_anchors[] = {
    &winmm_export_anchor_0,
    &winmm_export_anchor_1,
    &winmm_export_anchor_2,
    &winmm_export_anchor_3,
    &winmm_export_anchor_4,
    &winmm_export_anchor_5,
    &winmm_export_anchor_6,
    &winmm_export_anchor_7,
    &winmm_export_anchor_8,
    &winmm_export_anchor_9,
    &winmm_export_anchor_10,
    &winmm_export_anchor_11,
    &winmm_export_anchor_12,
    &winmm_export_anchor_13,
    &winmm_export_anchor_14,
    &winmm_export_anchor_15,
    &winmm_export_anchor_16,
    &winmm_export_anchor_17,
    &winmm_export_anchor_18,
    &winmm_export_anchor_19,
    &winmm_export_anchor_20,
    &winmm_export_anchor_21,
    &winmm_export_anchor_22,
    &winmm_export_anchor_23,
    &winmm_export_anchor_24,
    &winmm_export_anchor_25,
    &winmm_export_anchor_26,
    &winmm_export_anchor_27,
    &winmm_export_anchor_28,
    &winmm_export_anchor_29,
    &winmm_export_anchor_30,
    &winmm_export_anchor_31,
    &winmm_export_anchor_32,
    &winmm_export_anchor_33,
    &winmm_export_anchor_34,
    &winmm_export_anchor_35,
    &winmm_export_anchor_36,
    &winmm_export_anchor_37,
    &winmm_export_anchor_38,
    &winmm_export_anchor_39,
    &winmm_export_anchor_40,
    &winmm_export_anchor_41,
    &winmm_export_anchor_42,
    &winmm_export_anchor_43,
    &winmm_export_anchor_44,
    &winmm_export_anchor_45,
    &winmm_export_anchor_46,
    &winmm_export_anchor_47,
    &winmm_export_anchor_48,
    &winmm_export_anchor_49,
    &winmm_export_anchor_50,
    &winmm_export_anchor_51,
    &winmm_export_anchor_52,
    &winmm_export_anchor_53,
    &winmm_export_anchor_54,
    &winmm_export_anchor_55,
    &winmm_export_anchor_56,
    &winmm_export_anchor_57,
    &winmm_export_anchor_58,
    &winmm_export_anchor_59,
    &winmm_export_anchor_60,
    &winmm_export_anchor_61,
    &winmm_export_anchor_62,
    &winmm_export_anchor_63,
    &winmm_export_anchor_64,
    &winmm_export_anchor_65,
    &winmm_export_anchor_66,
    &winmm_export_anchor_67,
    &winmm_export_anchor_68,
    &winmm_export_anchor_69,
    &winmm_export_anchor_70,
    &winmm_export_anchor_71,
    &winmm_export_anchor_72,
    &winmm_export_anchor_73,
    &winmm_export_anchor_74,
    &winmm_export_anchor_75,
    &winmm_export_anchor_76,
    &winmm_export_anchor_77,
    &winmm_export_anchor_78,
    &winmm_export_anchor_79,
    &winmm_export_anchor_80,
    &winmm_export_anchor_81,
    &winmm_export_anchor_82,
    &winmm_export_anchor_83,
    &winmm_export_anchor_84,
    &winmm_export_anchor_85,
    &winmm_export_anchor_86,
    &winmm_export_anchor_87,
    &winmm_export_anchor_88,
    &winmm_export_anchor_89,
    &winmm_export_anchor_90,
    &winmm_export_anchor_91,
    &winmm_export_anchor_92,
    &winmm_export_anchor_93,
    &winmm_export_anchor_94,
    &winmm_export_anchor_95,
    &winmm_export_anchor_96,
    &winmm_export_anchor_97,
    &winmm_export_anchor_98,
    &winmm_export_anchor_99,
    &winmm_export_anchor_100,
    &winmm_export_anchor_101,
    &winmm_export_anchor_102,
    &winmm_export_anchor_103,
    &winmm_export_anchor_104,
    &winmm_export_anchor_105,
    &winmm_export_anchor_106,
    &winmm_export_anchor_107,
    &winmm_export_anchor_108,
    &winmm_export_anchor_109,
    &winmm_export_anchor_110,
    &winmm_export_anchor_111,
    &winmm_export_anchor_112,
    &winmm_export_anchor_113,
    &winmm_export_anchor_114,
    &winmm_export_anchor_115,
    &winmm_export_anchor_116,
    &winmm_export_anchor_117,
    &winmm_export_anchor_118,
    &winmm_export_anchor_119,
    &winmm_export_anchor_120,
    &winmm_export_anchor_121,
    &winmm_export_anchor_122,
    &winmm_export_anchor_123,
    &winmm_export_anchor_124,
    &winmm_export_anchor_125,
    &winmm_export_anchor_126,
    &winmm_export_anchor_127,
    &winmm_export_anchor_128,
    &winmm_export_anchor_129,
    &winmm_export_anchor_130,
    &winmm_export_anchor_131,
    &winmm_export_anchor_132,
    &winmm_export_anchor_133,
    &winmm_export_anchor_134,
    &winmm_export_anchor_135,
    &winmm_export_anchor_136,
    &winmm_export_anchor_137,
    &winmm_export_anchor_138,
    &winmm_export_anchor_139,
    &winmm_export_anchor_140,
    &winmm_export_anchor_141,
    &winmm_export_anchor_142,
    &winmm_export_anchor_143,
    &winmm_export_anchor_144,
    &winmm_export_anchor_145,
    &winmm_export_anchor_146,
    &winmm_export_anchor_147,
    &winmm_export_anchor_148,
    &winmm_export_anchor_149,
    &winmm_export_anchor_150,
    &winmm_export_anchor_151,
    &winmm_export_anchor_152,
    &winmm_export_anchor_153,
    &winmm_export_anchor_154,
    &winmm_export_anchor_155,
    &winmm_export_anchor_156,
    &winmm_export_anchor_157,
    &winmm_export_anchor_158,
    &winmm_export_anchor_159,
    &winmm_export_anchor_160,
    &winmm_export_anchor_161,
    &winmm_export_anchor_162,
    &winmm_export_anchor_163,
    &winmm_export_anchor_164,
    &winmm_export_anchor_165,
    &winmm_export_anchor_166,
    &winmm_export_anchor_167,
    &winmm_export_anchor_168,
    &winmm_export_anchor_169,
    &winmm_export_anchor_170,
    &winmm_export_anchor_171,
    &winmm_export_anchor_172,
    &winmm_export_anchor_173,
    0,
};
#elif defined(__x86_64__)
extern char winmm_export_anchor_0 __asm__("CloseDriver");
extern char winmm_export_anchor_1 __asm__("DefDriverProc");
extern char winmm_export_anchor_2 __asm__("DriverCallback");
extern char winmm_export_anchor_3 __asm__("GetDriverFlags");
extern char winmm_export_anchor_4 __asm__("GetDriverModuleHandle");
extern char winmm_export_anchor_5 __asm__("OpenDriver");
extern char winmm_export_anchor_6 __asm__("OpenDriverA");
extern char winmm_export_anchor_7 __asm__("PlaySoundA");
extern char winmm_export_anchor_8 __asm__("PlaySoundW");
extern char winmm_export_anchor_9 __asm__("SendDriverMessage");
extern char winmm_export_anchor_10 __asm__("auxGetDevCapsA");
extern char winmm_export_anchor_11 __asm__("auxGetDevCapsW");
extern char winmm_export_anchor_12 __asm__("auxGetNumDevs");
extern char winmm_export_anchor_13 __asm__("auxGetVolume");
extern char winmm_export_anchor_14 __asm__("auxOutMessage");
extern char winmm_export_anchor_15 __asm__("auxSetVolume");
extern char winmm_export_anchor_16 __asm__("joyConfigChanged");
extern char winmm_export_anchor_17 __asm__("joyGetDevCapsA");
extern char winmm_export_anchor_18 __asm__("joyGetDevCapsW");
extern char winmm_export_anchor_19 __asm__("joyGetNumDevs");
extern char winmm_export_anchor_20 __asm__("joyGetPos");
extern char winmm_export_anchor_21 __asm__("joyGetPosEx");
extern char winmm_export_anchor_22 __asm__("joyGetThreshold");
extern char winmm_export_anchor_23 __asm__("joyReleaseCapture");
extern char winmm_export_anchor_24 __asm__("joySetCapture");
extern char winmm_export_anchor_25 __asm__("joySetThreshold");
extern char winmm_export_anchor_26 __asm__("mciDriverNotify");
extern char winmm_export_anchor_27 __asm__("mciDriverYield");
extern char winmm_export_anchor_28 __asm__("mciExecute");
extern char winmm_export_anchor_29 __asm__("mciFreeCommandResource");
extern char winmm_export_anchor_30 __asm__("mciGetCreatorTask");
extern char winmm_export_anchor_31 __asm__("mciGetDeviceIDA");
extern char winmm_export_anchor_32 __asm__("mciGetDeviceIDFromElementIDA");
extern char winmm_export_anchor_33 __asm__("mciGetDeviceIDFromElementIDW");
extern char winmm_export_anchor_34 __asm__("mciGetDeviceIDW");
extern char winmm_export_anchor_35 __asm__("mciGetDriverData");
extern char winmm_export_anchor_36 __asm__("mciGetErrorStringA");
extern char winmm_export_anchor_37 __asm__("mciGetErrorStringW");
extern char winmm_export_anchor_38 __asm__("mciGetYieldProc");
extern char winmm_export_anchor_39 __asm__("mciLoadCommandResource");
extern char winmm_export_anchor_40 __asm__("mciSendCommandA");
extern char winmm_export_anchor_41 __asm__("mciSendCommandW");
extern char winmm_export_anchor_42 __asm__("mciSendStringA");
extern char winmm_export_anchor_43 __asm__("mciSendStringW");
extern char winmm_export_anchor_44 __asm__("mciSetDriverData");
extern char winmm_export_anchor_45 __asm__("mciSetYieldProc");
extern char winmm_export_anchor_46 __asm__("midiConnect");
extern char winmm_export_anchor_47 __asm__("midiDisconnect");
extern char winmm_export_anchor_48 __asm__("midiInAddBuffer");
extern char winmm_export_anchor_49 __asm__("midiInClose");
extern char winmm_export_anchor_50 __asm__("midiInGetDevCapsA");
extern char winmm_export_anchor_51 __asm__("midiInGetDevCapsW");
extern char winmm_export_anchor_52 __asm__("midiInGetID");
extern char winmm_export_anchor_53 __asm__("midiInGetNumDevs");
extern char winmm_export_anchor_54 __asm__("midiInMessage");
extern char winmm_export_anchor_55 __asm__("midiInOpen");
extern char winmm_export_anchor_56 __asm__("midiInPrepareHeader");
extern char winmm_export_anchor_57 __asm__("midiInReset");
extern char winmm_export_anchor_58 __asm__("midiInStart");
extern char winmm_export_anchor_59 __asm__("midiInStop");
extern char winmm_export_anchor_60 __asm__("midiInUnprepareHeader");
extern char winmm_export_anchor_61 __asm__("midiOutCacheDrumPatches");
extern char winmm_export_anchor_62 __asm__("midiOutCachePatches");
extern char winmm_export_anchor_63 __asm__("midiOutClose");
extern char winmm_export_anchor_64 __asm__("midiOutGetDevCapsA");
extern char winmm_export_anchor_65 __asm__("midiOutGetDevCapsW");
extern char winmm_export_anchor_66 __asm__("midiOutGetErrorTextA");
extern char winmm_export_anchor_67 __asm__("midiOutGetErrorTextW");
extern char winmm_export_anchor_68 __asm__("midiOutGetID");
extern char winmm_export_anchor_69 __asm__("midiOutGetNumDevs");
extern char winmm_export_anchor_70 __asm__("midiOutGetVolume");
extern char winmm_export_anchor_71 __asm__("midiOutLongMsg");
extern char winmm_export_anchor_72 __asm__("midiOutMessage");
extern char winmm_export_anchor_73 __asm__("midiOutOpen");
extern char winmm_export_anchor_74 __asm__("midiOutPrepareHeader");
extern char winmm_export_anchor_75 __asm__("midiOutReset");
extern char winmm_export_anchor_76 __asm__("midiOutSetVolume");
extern char winmm_export_anchor_77 __asm__("midiOutShortMsg");
extern char winmm_export_anchor_78 __asm__("midiOutUnprepareHeader");
extern char winmm_export_anchor_79 __asm__("midiStreamClose");
extern char winmm_export_anchor_80 __asm__("midiStreamOpen");
extern char winmm_export_anchor_81 __asm__("midiStreamOut");
extern char winmm_export_anchor_82 __asm__("midiStreamPause");
extern char winmm_export_anchor_83 __asm__("midiStreamPosition");
extern char winmm_export_anchor_84 __asm__("midiStreamProperty");
extern char winmm_export_anchor_85 __asm__("midiStreamRestart");
extern char winmm_export_anchor_86 __asm__("midiStreamStop");
extern char winmm_export_anchor_87 __asm__("mixerClose");
extern char winmm_export_anchor_88 __asm__("mixerGetControlDetailsA");
extern char winmm_export_anchor_89 __asm__("mixerGetControlDetailsW");
extern char winmm_export_anchor_90 __asm__("mixerGetDevCapsA");
extern char winmm_export_anchor_91 __asm__("mixerGetDevCapsW");
extern char winmm_export_anchor_92 __asm__("mixerGetID");
extern char winmm_export_anchor_93 __asm__("mixerGetLineControlsA");
extern char winmm_export_anchor_94 __asm__("mixerGetLineControlsW");
extern char winmm_export_anchor_95 __asm__("mixerGetLineInfoA");
extern char winmm_export_anchor_96 __asm__("mixerGetLineInfoW");
extern char winmm_export_anchor_97 __asm__("mixerGetNumDevs");
extern char winmm_export_anchor_98 __asm__("mixerMessage");
extern char winmm_export_anchor_99 __asm__("mixerOpen");
extern char winmm_export_anchor_100 __asm__("mixerSetControlDetails");
extern char winmm_export_anchor_101 __asm__("mmGetCurrentTask");
extern char winmm_export_anchor_102 __asm__("mmTaskBlock");
extern char winmm_export_anchor_103 __asm__("mmTaskCreate");
extern char winmm_export_anchor_104 __asm__("mmTaskSignal");
extern char winmm_export_anchor_105 __asm__("mmTaskYield");
extern char winmm_export_anchor_106 __asm__("mmioAdvance");
extern char winmm_export_anchor_107 __asm__("mmioAscend");
extern char winmm_export_anchor_108 __asm__("mmioClose");
extern char winmm_export_anchor_109 __asm__("mmioCreateChunk");
extern char winmm_export_anchor_110 __asm__("mmioDescend");
extern char winmm_export_anchor_111 __asm__("mmioFlush");
extern char winmm_export_anchor_112 __asm__("mmioGetInfo");
extern char winmm_export_anchor_113 __asm__("mmioInstallIOProcA");
extern char winmm_export_anchor_114 __asm__("mmioInstallIOProcW");
extern char winmm_export_anchor_115 __asm__("mmioOpenA");
extern char winmm_export_anchor_116 __asm__("mmioOpenW");
extern char winmm_export_anchor_117 __asm__("mmioRead");
extern char winmm_export_anchor_118 __asm__("mmioRenameA");
extern char winmm_export_anchor_119 __asm__("mmioRenameW");
extern char winmm_export_anchor_120 __asm__("mmioSeek");
extern char winmm_export_anchor_121 __asm__("mmioSendMessage");
extern char winmm_export_anchor_122 __asm__("mmioSetBuffer");
extern char winmm_export_anchor_123 __asm__("mmioSetInfo");
extern char winmm_export_anchor_124 __asm__("mmioStringToFOURCCA");
extern char winmm_export_anchor_125 __asm__("mmioStringToFOURCCW");
extern char winmm_export_anchor_126 __asm__("mmioWrite");
extern char winmm_export_anchor_127 __asm__("mmsystemGetVersion");
extern char winmm_export_anchor_128 __asm__("sndPlaySoundA");
extern char winmm_export_anchor_129 __asm__("sndPlaySoundW");
extern char winmm_export_anchor_130 __asm__("timeBeginPeriod");
extern char winmm_export_anchor_131 __asm__("timeEndPeriod");
extern char winmm_export_anchor_132 __asm__("timeGetDevCaps");
extern char winmm_export_anchor_133 __asm__("timeGetSystemTime");
extern char winmm_export_anchor_134 __asm__("timeGetTime");
extern char winmm_export_anchor_135 __asm__("timeKillEvent");
extern char winmm_export_anchor_136 __asm__("timeSetEvent");
extern char winmm_export_anchor_137 __asm__("waveInAddBuffer");
extern char winmm_export_anchor_138 __asm__("waveInClose");
extern char winmm_export_anchor_139 __asm__("waveInGetDevCapsA");
extern char winmm_export_anchor_140 __asm__("waveInGetDevCapsW");
extern char winmm_export_anchor_141 __asm__("waveInGetID");
extern char winmm_export_anchor_142 __asm__("waveInGetNumDevs");
extern char winmm_export_anchor_143 __asm__("waveInGetPosition");
extern char winmm_export_anchor_144 __asm__("waveInMessage");
extern char winmm_export_anchor_145 __asm__("waveInOpen");
extern char winmm_export_anchor_146 __asm__("waveInPrepareHeader");
extern char winmm_export_anchor_147 __asm__("waveInReset");
extern char winmm_export_anchor_148 __asm__("waveInStart");
extern char winmm_export_anchor_149 __asm__("waveInStop");
extern char winmm_export_anchor_150 __asm__("waveInUnprepareHeader");
extern char winmm_export_anchor_151 __asm__("waveOutBreakLoop");
extern char winmm_export_anchor_152 __asm__("waveOutClose");
extern char winmm_export_anchor_153 __asm__("waveOutGetDevCapsA");
extern char winmm_export_anchor_154 __asm__("waveOutGetDevCapsW");
extern char winmm_export_anchor_155 __asm__("waveOutGetErrorTextA");
extern char winmm_export_anchor_156 __asm__("waveOutGetErrorTextW");
extern char winmm_export_anchor_157 __asm__("waveOutGetID");
extern char winmm_export_anchor_158 __asm__("waveOutGetNumDevs");
extern char winmm_export_anchor_159 __asm__("waveOutGetPitch");
extern char winmm_export_anchor_160 __asm__("waveOutGetPlaybackRate");
extern char winmm_export_anchor_161 __asm__("waveOutGetPosition");
extern char winmm_export_anchor_162 __asm__("waveOutGetVolume");
extern char winmm_export_anchor_163 __asm__("waveOutMessage");
extern char winmm_export_anchor_164 __asm__("waveOutOpen");
extern char winmm_export_anchor_165 __asm__("waveOutPause");
extern char winmm_export_anchor_166 __asm__("waveOutPrepareHeader");
extern char winmm_export_anchor_167 __asm__("waveOutReset");
extern char winmm_export_anchor_168 __asm__("waveOutRestart");
extern char winmm_export_anchor_169 __asm__("waveOutSetPitch");
extern char winmm_export_anchor_170 __asm__("waveOutSetPlaybackRate");
extern char winmm_export_anchor_171 __asm__("waveOutSetVolume");
extern char winmm_export_anchor_172 __asm__("waveOutUnprepareHeader");
extern char winmm_export_anchor_173 __asm__("waveOutWrite");
__attribute__((used)) static const void *const winmm_export_anchors[] = {
    &winmm_export_anchor_0,
    &winmm_export_anchor_1,
    &winmm_export_anchor_2,
    &winmm_export_anchor_3,
    &winmm_export_anchor_4,
    &winmm_export_anchor_5,
    &winmm_export_anchor_6,
    &winmm_export_anchor_7,
    &winmm_export_anchor_8,
    &winmm_export_anchor_9,
    &winmm_export_anchor_10,
    &winmm_export_anchor_11,
    &winmm_export_anchor_12,
    &winmm_export_anchor_13,
    &winmm_export_anchor_14,
    &winmm_export_anchor_15,
    &winmm_export_anchor_16,
    &winmm_export_anchor_17,
    &winmm_export_anchor_18,
    &winmm_export_anchor_19,
    &winmm_export_anchor_20,
    &winmm_export_anchor_21,
    &winmm_export_anchor_22,
    &winmm_export_anchor_23,
    &winmm_export_anchor_24,
    &winmm_export_anchor_25,
    &winmm_export_anchor_26,
    &winmm_export_anchor_27,
    &winmm_export_anchor_28,
    &winmm_export_anchor_29,
    &winmm_export_anchor_30,
    &winmm_export_anchor_31,
    &winmm_export_anchor_32,
    &winmm_export_anchor_33,
    &winmm_export_anchor_34,
    &winmm_export_anchor_35,
    &winmm_export_anchor_36,
    &winmm_export_anchor_37,
    &winmm_export_anchor_38,
    &winmm_export_anchor_39,
    &winmm_export_anchor_40,
    &winmm_export_anchor_41,
    &winmm_export_anchor_42,
    &winmm_export_anchor_43,
    &winmm_export_anchor_44,
    &winmm_export_anchor_45,
    &winmm_export_anchor_46,
    &winmm_export_anchor_47,
    &winmm_export_anchor_48,
    &winmm_export_anchor_49,
    &winmm_export_anchor_50,
    &winmm_export_anchor_51,
    &winmm_export_anchor_52,
    &winmm_export_anchor_53,
    &winmm_export_anchor_54,
    &winmm_export_anchor_55,
    &winmm_export_anchor_56,
    &winmm_export_anchor_57,
    &winmm_export_anchor_58,
    &winmm_export_anchor_59,
    &winmm_export_anchor_60,
    &winmm_export_anchor_61,
    &winmm_export_anchor_62,
    &winmm_export_anchor_63,
    &winmm_export_anchor_64,
    &winmm_export_anchor_65,
    &winmm_export_anchor_66,
    &winmm_export_anchor_67,
    &winmm_export_anchor_68,
    &winmm_export_anchor_69,
    &winmm_export_anchor_70,
    &winmm_export_anchor_71,
    &winmm_export_anchor_72,
    &winmm_export_anchor_73,
    &winmm_export_anchor_74,
    &winmm_export_anchor_75,
    &winmm_export_anchor_76,
    &winmm_export_anchor_77,
    &winmm_export_anchor_78,
    &winmm_export_anchor_79,
    &winmm_export_anchor_80,
    &winmm_export_anchor_81,
    &winmm_export_anchor_82,
    &winmm_export_anchor_83,
    &winmm_export_anchor_84,
    &winmm_export_anchor_85,
    &winmm_export_anchor_86,
    &winmm_export_anchor_87,
    &winmm_export_anchor_88,
    &winmm_export_anchor_89,
    &winmm_export_anchor_90,
    &winmm_export_anchor_91,
    &winmm_export_anchor_92,
    &winmm_export_anchor_93,
    &winmm_export_anchor_94,
    &winmm_export_anchor_95,
    &winmm_export_anchor_96,
    &winmm_export_anchor_97,
    &winmm_export_anchor_98,
    &winmm_export_anchor_99,
    &winmm_export_anchor_100,
    &winmm_export_anchor_101,
    &winmm_export_anchor_102,
    &winmm_export_anchor_103,
    &winmm_export_anchor_104,
    &winmm_export_anchor_105,
    &winmm_export_anchor_106,
    &winmm_export_anchor_107,
    &winmm_export_anchor_108,
    &winmm_export_anchor_109,
    &winmm_export_anchor_110,
    &winmm_export_anchor_111,
    &winmm_export_anchor_112,
    &winmm_export_anchor_113,
    &winmm_export_anchor_114,
    &winmm_export_anchor_115,
    &winmm_export_anchor_116,
    &winmm_export_anchor_117,
    &winmm_export_anchor_118,
    &winmm_export_anchor_119,
    &winmm_export_anchor_120,
    &winmm_export_anchor_121,
    &winmm_export_anchor_122,
    &winmm_export_anchor_123,
    &winmm_export_anchor_124,
    &winmm_export_anchor_125,
    &winmm_export_anchor_126,
    &winmm_export_anchor_127,
    &winmm_export_anchor_128,
    &winmm_export_anchor_129,
    &winmm_export_anchor_130,
    &winmm_export_anchor_131,
    &winmm_export_anchor_132,
    &winmm_export_anchor_133,
    &winmm_export_anchor_134,
    &winmm_export_anchor_135,
    &winmm_export_anchor_136,
    &winmm_export_anchor_137,
    &winmm_export_anchor_138,
    &winmm_export_anchor_139,
    &winmm_export_anchor_140,
    &winmm_export_anchor_141,
    &winmm_export_anchor_142,
    &winmm_export_anchor_143,
    &winmm_export_anchor_144,
    &winmm_export_anchor_145,
    &winmm_export_anchor_146,
    &winmm_export_anchor_147,
    &winmm_export_anchor_148,
    &winmm_export_anchor_149,
    &winmm_export_anchor_150,
    &winmm_export_anchor_151,
    &winmm_export_anchor_152,
    &winmm_export_anchor_153,
    &winmm_export_anchor_154,
    &winmm_export_anchor_155,
    &winmm_export_anchor_156,
    &winmm_export_anchor_157,
    &winmm_export_anchor_158,
    &winmm_export_anchor_159,
    &winmm_export_anchor_160,
    &winmm_export_anchor_161,
    &winmm_export_anchor_162,
    &winmm_export_anchor_163,
    &winmm_export_anchor_164,
    &winmm_export_anchor_165,
    &winmm_export_anchor_166,
    &winmm_export_anchor_167,
    &winmm_export_anchor_168,
    &winmm_export_anchor_169,
    &winmm_export_anchor_170,
    &winmm_export_anchor_171,
    &winmm_export_anchor_172,
    &winmm_export_anchor_173,
    0,
};
#elif defined(__aarch64__)
extern char winmm_export_anchor_0 __asm__("CloseDriver");
extern char winmm_export_anchor_1 __asm__("DefDriverProc");
extern char winmm_export_anchor_2 __asm__("DriverCallback");
extern char winmm_export_anchor_3 __asm__("GetDriverFlags");
extern char winmm_export_anchor_4 __asm__("GetDriverModuleHandle");
extern char winmm_export_anchor_5 __asm__("OpenDriver");
extern char winmm_export_anchor_6 __asm__("OpenDriverA");
extern char winmm_export_anchor_7 __asm__("PlaySoundA");
extern char winmm_export_anchor_8 __asm__("PlaySoundW");
extern char winmm_export_anchor_9 __asm__("SendDriverMessage");
extern char winmm_export_anchor_10 __asm__("auxGetDevCapsA");
extern char winmm_export_anchor_11 __asm__("auxGetDevCapsW");
extern char winmm_export_anchor_12 __asm__("auxGetNumDevs");
extern char winmm_export_anchor_13 __asm__("auxGetVolume");
extern char winmm_export_anchor_14 __asm__("auxOutMessage");
extern char winmm_export_anchor_15 __asm__("auxSetVolume");
extern char winmm_export_anchor_16 __asm__("joyConfigChanged");
extern char winmm_export_anchor_17 __asm__("joyGetDevCapsA");
extern char winmm_export_anchor_18 __asm__("joyGetDevCapsW");
extern char winmm_export_anchor_19 __asm__("joyGetNumDevs");
extern char winmm_export_anchor_20 __asm__("joyGetPos");
extern char winmm_export_anchor_21 __asm__("joyGetPosEx");
extern char winmm_export_anchor_22 __asm__("joyGetThreshold");
extern char winmm_export_anchor_23 __asm__("joyReleaseCapture");
extern char winmm_export_anchor_24 __asm__("joySetCapture");
extern char winmm_export_anchor_25 __asm__("joySetThreshold");
extern char winmm_export_anchor_26 __asm__("mciDriverNotify");
extern char winmm_export_anchor_27 __asm__("mciDriverYield");
extern char winmm_export_anchor_28 __asm__("mciExecute");
extern char winmm_export_anchor_29 __asm__("mciFreeCommandResource");
extern char winmm_export_anchor_30 __asm__("mciGetCreatorTask");
extern char winmm_export_anchor_31 __asm__("mciGetDeviceIDA");
extern char winmm_export_anchor_32 __asm__("mciGetDeviceIDFromElementIDA");
extern char winmm_export_anchor_33 __asm__("mciGetDeviceIDFromElementIDW");
extern char winmm_export_anchor_34 __asm__("mciGetDeviceIDW");
extern char winmm_export_anchor_35 __asm__("mciGetDriverData");
extern char winmm_export_anchor_36 __asm__("mciGetErrorStringA");
extern char winmm_export_anchor_37 __asm__("mciGetErrorStringW");
extern char winmm_export_anchor_38 __asm__("mciGetYieldProc");
extern char winmm_export_anchor_39 __asm__("mciLoadCommandResource");
extern char winmm_export_anchor_40 __asm__("mciSendCommandA");
extern char winmm_export_anchor_41 __asm__("mciSendCommandW");
extern char winmm_export_anchor_42 __asm__("mciSendStringA");
extern char winmm_export_anchor_43 __asm__("mciSendStringW");
extern char winmm_export_anchor_44 __asm__("mciSetDriverData");
extern char winmm_export_anchor_45 __asm__("mciSetYieldProc");
extern char winmm_export_anchor_46 __asm__("midiConnect");
extern char winmm_export_anchor_47 __asm__("midiDisconnect");
extern char winmm_export_anchor_48 __asm__("midiInAddBuffer");
extern char winmm_export_anchor_49 __asm__("midiInClose");
extern char winmm_export_anchor_50 __asm__("midiInGetDevCapsA");
extern char winmm_export_anchor_51 __asm__("midiInGetDevCapsW");
extern char winmm_export_anchor_52 __asm__("midiInGetID");
extern char winmm_export_anchor_53 __asm__("midiInGetNumDevs");
extern char winmm_export_anchor_54 __asm__("midiInMessage");
extern char winmm_export_anchor_55 __asm__("midiInOpen");
extern char winmm_export_anchor_56 __asm__("midiInPrepareHeader");
extern char winmm_export_anchor_57 __asm__("midiInReset");
extern char winmm_export_anchor_58 __asm__("midiInStart");
extern char winmm_export_anchor_59 __asm__("midiInStop");
extern char winmm_export_anchor_60 __asm__("midiInUnprepareHeader");
extern char winmm_export_anchor_61 __asm__("midiOutCacheDrumPatches");
extern char winmm_export_anchor_62 __asm__("midiOutCachePatches");
extern char winmm_export_anchor_63 __asm__("midiOutClose");
extern char winmm_export_anchor_64 __asm__("midiOutGetDevCapsA");
extern char winmm_export_anchor_65 __asm__("midiOutGetDevCapsW");
extern char winmm_export_anchor_66 __asm__("midiOutGetErrorTextA");
extern char winmm_export_anchor_67 __asm__("midiOutGetErrorTextW");
extern char winmm_export_anchor_68 __asm__("midiOutGetID");
extern char winmm_export_anchor_69 __asm__("midiOutGetNumDevs");
extern char winmm_export_anchor_70 __asm__("midiOutGetVolume");
extern char winmm_export_anchor_71 __asm__("midiOutLongMsg");
extern char winmm_export_anchor_72 __asm__("midiOutMessage");
extern char winmm_export_anchor_73 __asm__("midiOutOpen");
extern char winmm_export_anchor_74 __asm__("midiOutPrepareHeader");
extern char winmm_export_anchor_75 __asm__("midiOutReset");
extern char winmm_export_anchor_76 __asm__("midiOutSetVolume");
extern char winmm_export_anchor_77 __asm__("midiOutShortMsg");
extern char winmm_export_anchor_78 __asm__("midiOutUnprepareHeader");
extern char winmm_export_anchor_79 __asm__("midiStreamClose");
extern char winmm_export_anchor_80 __asm__("midiStreamOpen");
extern char winmm_export_anchor_81 __asm__("midiStreamOut");
extern char winmm_export_anchor_82 __asm__("midiStreamPause");
extern char winmm_export_anchor_83 __asm__("midiStreamPosition");
extern char winmm_export_anchor_84 __asm__("midiStreamProperty");
extern char winmm_export_anchor_85 __asm__("midiStreamRestart");
extern char winmm_export_anchor_86 __asm__("midiStreamStop");
extern char winmm_export_anchor_87 __asm__("mixerClose");
extern char winmm_export_anchor_88 __asm__("mixerGetControlDetailsA");
extern char winmm_export_anchor_89 __asm__("mixerGetControlDetailsW");
extern char winmm_export_anchor_90 __asm__("mixerGetDevCapsA");
extern char winmm_export_anchor_91 __asm__("mixerGetDevCapsW");
extern char winmm_export_anchor_92 __asm__("mixerGetID");
extern char winmm_export_anchor_93 __asm__("mixerGetLineControlsA");
extern char winmm_export_anchor_94 __asm__("mixerGetLineControlsW");
extern char winmm_export_anchor_95 __asm__("mixerGetLineInfoA");
extern char winmm_export_anchor_96 __asm__("mixerGetLineInfoW");
extern char winmm_export_anchor_97 __asm__("mixerGetNumDevs");
extern char winmm_export_anchor_98 __asm__("mixerMessage");
extern char winmm_export_anchor_99 __asm__("mixerOpen");
extern char winmm_export_anchor_100 __asm__("mixerSetControlDetails");
extern char winmm_export_anchor_101 __asm__("mmGetCurrentTask");
extern char winmm_export_anchor_102 __asm__("mmTaskBlock");
extern char winmm_export_anchor_103 __asm__("mmTaskCreate");
extern char winmm_export_anchor_104 __asm__("mmTaskSignal");
extern char winmm_export_anchor_105 __asm__("mmTaskYield");
extern char winmm_export_anchor_106 __asm__("mmioAdvance");
extern char winmm_export_anchor_107 __asm__("mmioAscend");
extern char winmm_export_anchor_108 __asm__("mmioClose");
extern char winmm_export_anchor_109 __asm__("mmioCreateChunk");
extern char winmm_export_anchor_110 __asm__("mmioDescend");
extern char winmm_export_anchor_111 __asm__("mmioFlush");
extern char winmm_export_anchor_112 __asm__("mmioGetInfo");
extern char winmm_export_anchor_113 __asm__("mmioInstallIOProcA");
extern char winmm_export_anchor_114 __asm__("mmioInstallIOProcW");
extern char winmm_export_anchor_115 __asm__("mmioOpenA");
extern char winmm_export_anchor_116 __asm__("mmioOpenW");
extern char winmm_export_anchor_117 __asm__("mmioRead");
extern char winmm_export_anchor_118 __asm__("mmioRenameA");
extern char winmm_export_anchor_119 __asm__("mmioRenameW");
extern char winmm_export_anchor_120 __asm__("mmioSeek");
extern char winmm_export_anchor_121 __asm__("mmioSendMessage");
extern char winmm_export_anchor_122 __asm__("mmioSetBuffer");
extern char winmm_export_anchor_123 __asm__("mmioSetInfo");
extern char winmm_export_anchor_124 __asm__("mmioStringToFOURCCA");
extern char winmm_export_anchor_125 __asm__("mmioStringToFOURCCW");
extern char winmm_export_anchor_126 __asm__("mmioWrite");
extern char winmm_export_anchor_127 __asm__("mmsystemGetVersion");
extern char winmm_export_anchor_128 __asm__("sndPlaySoundA");
extern char winmm_export_anchor_129 __asm__("sndPlaySoundW");
extern char winmm_export_anchor_130 __asm__("timeBeginPeriod");
extern char winmm_export_anchor_131 __asm__("timeEndPeriod");
extern char winmm_export_anchor_132 __asm__("timeGetDevCaps");
extern char winmm_export_anchor_133 __asm__("timeGetSystemTime");
extern char winmm_export_anchor_134 __asm__("timeGetTime");
extern char winmm_export_anchor_135 __asm__("timeKillEvent");
extern char winmm_export_anchor_136 __asm__("timeSetEvent");
extern char winmm_export_anchor_137 __asm__("waveInAddBuffer");
extern char winmm_export_anchor_138 __asm__("waveInClose");
extern char winmm_export_anchor_139 __asm__("waveInGetDevCapsA");
extern char winmm_export_anchor_140 __asm__("waveInGetDevCapsW");
extern char winmm_export_anchor_141 __asm__("waveInGetID");
extern char winmm_export_anchor_142 __asm__("waveInGetNumDevs");
extern char winmm_export_anchor_143 __asm__("waveInGetPosition");
extern char winmm_export_anchor_144 __asm__("waveInMessage");
extern char winmm_export_anchor_145 __asm__("waveInOpen");
extern char winmm_export_anchor_146 __asm__("waveInPrepareHeader");
extern char winmm_export_anchor_147 __asm__("waveInReset");
extern char winmm_export_anchor_148 __asm__("waveInStart");
extern char winmm_export_anchor_149 __asm__("waveInStop");
extern char winmm_export_anchor_150 __asm__("waveInUnprepareHeader");
extern char winmm_export_anchor_151 __asm__("waveOutBreakLoop");
extern char winmm_export_anchor_152 __asm__("waveOutClose");
extern char winmm_export_anchor_153 __asm__("waveOutGetDevCapsA");
extern char winmm_export_anchor_154 __asm__("waveOutGetDevCapsW");
extern char winmm_export_anchor_155 __asm__("waveOutGetErrorTextA");
extern char winmm_export_anchor_156 __asm__("waveOutGetErrorTextW");
extern char winmm_export_anchor_157 __asm__("waveOutGetID");
extern char winmm_export_anchor_158 __asm__("waveOutGetNumDevs");
extern char winmm_export_anchor_159 __asm__("waveOutGetPitch");
extern char winmm_export_anchor_160 __asm__("waveOutGetPlaybackRate");
extern char winmm_export_anchor_161 __asm__("waveOutGetPosition");
extern char winmm_export_anchor_162 __asm__("waveOutGetVolume");
extern char winmm_export_anchor_163 __asm__("waveOutMessage");
extern char winmm_export_anchor_164 __asm__("waveOutOpen");
extern char winmm_export_anchor_165 __asm__("waveOutPause");
extern char winmm_export_anchor_166 __asm__("waveOutPrepareHeader");
extern char winmm_export_anchor_167 __asm__("waveOutReset");
extern char winmm_export_anchor_168 __asm__("waveOutRestart");
extern char winmm_export_anchor_169 __asm__("waveOutSetPitch");
extern char winmm_export_anchor_170 __asm__("waveOutSetPlaybackRate");
extern char winmm_export_anchor_171 __asm__("waveOutSetVolume");
extern char winmm_export_anchor_172 __asm__("waveOutUnprepareHeader");
extern char winmm_export_anchor_173 __asm__("waveOutWrite");
__attribute__((used)) static const void *const winmm_export_anchors[] = {
    &winmm_export_anchor_0,
    &winmm_export_anchor_1,
    &winmm_export_anchor_2,
    &winmm_export_anchor_3,
    &winmm_export_anchor_4,
    &winmm_export_anchor_5,
    &winmm_export_anchor_6,
    &winmm_export_anchor_7,
    &winmm_export_anchor_8,
    &winmm_export_anchor_9,
    &winmm_export_anchor_10,
    &winmm_export_anchor_11,
    &winmm_export_anchor_12,
    &winmm_export_anchor_13,
    &winmm_export_anchor_14,
    &winmm_export_anchor_15,
    &winmm_export_anchor_16,
    &winmm_export_anchor_17,
    &winmm_export_anchor_18,
    &winmm_export_anchor_19,
    &winmm_export_anchor_20,
    &winmm_export_anchor_21,
    &winmm_export_anchor_22,
    &winmm_export_anchor_23,
    &winmm_export_anchor_24,
    &winmm_export_anchor_25,
    &winmm_export_anchor_26,
    &winmm_export_anchor_27,
    &winmm_export_anchor_28,
    &winmm_export_anchor_29,
    &winmm_export_anchor_30,
    &winmm_export_anchor_31,
    &winmm_export_anchor_32,
    &winmm_export_anchor_33,
    &winmm_export_anchor_34,
    &winmm_export_anchor_35,
    &winmm_export_anchor_36,
    &winmm_export_anchor_37,
    &winmm_export_anchor_38,
    &winmm_export_anchor_39,
    &winmm_export_anchor_40,
    &winmm_export_anchor_41,
    &winmm_export_anchor_42,
    &winmm_export_anchor_43,
    &winmm_export_anchor_44,
    &winmm_export_anchor_45,
    &winmm_export_anchor_46,
    &winmm_export_anchor_47,
    &winmm_export_anchor_48,
    &winmm_export_anchor_49,
    &winmm_export_anchor_50,
    &winmm_export_anchor_51,
    &winmm_export_anchor_52,
    &winmm_export_anchor_53,
    &winmm_export_anchor_54,
    &winmm_export_anchor_55,
    &winmm_export_anchor_56,
    &winmm_export_anchor_57,
    &winmm_export_anchor_58,
    &winmm_export_anchor_59,
    &winmm_export_anchor_60,
    &winmm_export_anchor_61,
    &winmm_export_anchor_62,
    &winmm_export_anchor_63,
    &winmm_export_anchor_64,
    &winmm_export_anchor_65,
    &winmm_export_anchor_66,
    &winmm_export_anchor_67,
    &winmm_export_anchor_68,
    &winmm_export_anchor_69,
    &winmm_export_anchor_70,
    &winmm_export_anchor_71,
    &winmm_export_anchor_72,
    &winmm_export_anchor_73,
    &winmm_export_anchor_74,
    &winmm_export_anchor_75,
    &winmm_export_anchor_76,
    &winmm_export_anchor_77,
    &winmm_export_anchor_78,
    &winmm_export_anchor_79,
    &winmm_export_anchor_80,
    &winmm_export_anchor_81,
    &winmm_export_anchor_82,
    &winmm_export_anchor_83,
    &winmm_export_anchor_84,
    &winmm_export_anchor_85,
    &winmm_export_anchor_86,
    &winmm_export_anchor_87,
    &winmm_export_anchor_88,
    &winmm_export_anchor_89,
    &winmm_export_anchor_90,
    &winmm_export_anchor_91,
    &winmm_export_anchor_92,
    &winmm_export_anchor_93,
    &winmm_export_anchor_94,
    &winmm_export_anchor_95,
    &winmm_export_anchor_96,
    &winmm_export_anchor_97,
    &winmm_export_anchor_98,
    &winmm_export_anchor_99,
    &winmm_export_anchor_100,
    &winmm_export_anchor_101,
    &winmm_export_anchor_102,
    &winmm_export_anchor_103,
    &winmm_export_anchor_104,
    &winmm_export_anchor_105,
    &winmm_export_anchor_106,
    &winmm_export_anchor_107,
    &winmm_export_anchor_108,
    &winmm_export_anchor_109,
    &winmm_export_anchor_110,
    &winmm_export_anchor_111,
    &winmm_export_anchor_112,
    &winmm_export_anchor_113,
    &winmm_export_anchor_114,
    &winmm_export_anchor_115,
    &winmm_export_anchor_116,
    &winmm_export_anchor_117,
    &winmm_export_anchor_118,
    &winmm_export_anchor_119,
    &winmm_export_anchor_120,
    &winmm_export_anchor_121,
    &winmm_export_anchor_122,
    &winmm_export_anchor_123,
    &winmm_export_anchor_124,
    &winmm_export_anchor_125,
    &winmm_export_anchor_126,
    &winmm_export_anchor_127,
    &winmm_export_anchor_128,
    &winmm_export_anchor_129,
    &winmm_export_anchor_130,
    &winmm_export_anchor_131,
    &winmm_export_anchor_132,
    &winmm_export_anchor_133,
    &winmm_export_anchor_134,
    &winmm_export_anchor_135,
    &winmm_export_anchor_136,
    &winmm_export_anchor_137,
    &winmm_export_anchor_138,
    &winmm_export_anchor_139,
    &winmm_export_anchor_140,
    &winmm_export_anchor_141,
    &winmm_export_anchor_142,
    &winmm_export_anchor_143,
    &winmm_export_anchor_144,
    &winmm_export_anchor_145,
    &winmm_export_anchor_146,
    &winmm_export_anchor_147,
    &winmm_export_anchor_148,
    &winmm_export_anchor_149,
    &winmm_export_anchor_150,
    &winmm_export_anchor_151,
    &winmm_export_anchor_152,
    &winmm_export_anchor_153,
    &winmm_export_anchor_154,
    &winmm_export_anchor_155,
    &winmm_export_anchor_156,
    &winmm_export_anchor_157,
    &winmm_export_anchor_158,
    &winmm_export_anchor_159,
    &winmm_export_anchor_160,
    &winmm_export_anchor_161,
    &winmm_export_anchor_162,
    &winmm_export_anchor_163,
    &winmm_export_anchor_164,
    &winmm_export_anchor_165,
    &winmm_export_anchor_166,
    &winmm_export_anchor_167,
    &winmm_export_anchor_168,
    &winmm_export_anchor_169,
    &winmm_export_anchor_170,
    &winmm_export_anchor_171,
    &winmm_export_anchor_172,
    &winmm_export_anchor_173,
    0,
};
#endif
