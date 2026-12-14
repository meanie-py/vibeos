/* rtworkq is Rust (sdk/lib/rust/rtworkq-rust); a CMake target needs one TU. */
typedef int rtworkq_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char rtworkq_export_anchor_0 __asm__("_RtwqAddPeriodicCallback@12");
extern char rtworkq_export_anchor_1 __asm__("_RtwqAllocateSerialWorkQueue@8");
extern char rtworkq_export_anchor_2 __asm__("_RtwqAllocateWorkQueue@8");
extern char rtworkq_export_anchor_3 __asm__("_RtwqBeginRegisterWorkQueueWithMMCSS@24");
extern char rtworkq_export_anchor_4 __asm__("_RtwqBeginUnregisterWorkQueueWithMMCSS@12");
extern char rtworkq_export_anchor_5 __asm__("_RtwqCancelDeadline@4");
extern char rtworkq_export_anchor_6 __asm__("_RtwqCancelWorkItem@8");
extern char rtworkq_export_anchor_7 __asm__("_RtwqCreateAsyncResult@16");
extern char rtworkq_export_anchor_8 __asm__("_RtwqEndRegisterWorkQueueWithMMCSS@8");
extern char rtworkq_export_anchor_9 __asm__("_RtwqEndUnregisterWorkQueueWithMMCSS@4");
extern char rtworkq_export_anchor_10 __asm__("_RtwqGetWorkQueueMMCSSClass@12");
extern char rtworkq_export_anchor_11 __asm__("_RtwqGetWorkQueueMMCSSPriority@8");
extern char rtworkq_export_anchor_12 __asm__("_RtwqGetWorkQueueMMCSSTaskId@8");
extern char rtworkq_export_anchor_13 __asm__("_RtwqInvokeCallback@4");
extern char rtworkq_export_anchor_14 __asm__("_RtwqJoinWorkQueue@12");
extern char rtworkq_export_anchor_15 __asm__("_RtwqLockPlatform@0");
extern char rtworkq_export_anchor_16 __asm__("_RtwqLockSharedWorkQueue@16");
extern char rtworkq_export_anchor_17 __asm__("_RtwqLockWorkQueue@4");
extern char rtworkq_export_anchor_18 __asm__("_RtwqPutWaitingWorkItem@16");
extern char rtworkq_export_anchor_19 __asm__("_RtwqPutWorkItem@12");
extern char rtworkq_export_anchor_20 __asm__("_RtwqRegisterPlatformEvents@4");
extern char rtworkq_export_anchor_21 __asm__("_RtwqRegisterPlatformWithMMCSS@12");
extern char rtworkq_export_anchor_22 __asm__("_RtwqRemovePeriodicCallback@4");
extern char rtworkq_export_anchor_23 __asm__("_RtwqScheduleWorkItem@16");
extern char rtworkq_export_anchor_24 __asm__("_RtwqSetDeadline2@24");
extern char rtworkq_export_anchor_25 __asm__("_RtwqSetDeadline@16");
extern char rtworkq_export_anchor_26 __asm__("_RtwqSetLongRunning@8");
extern char rtworkq_export_anchor_27 __asm__("_RtwqShutdown@0");
extern char rtworkq_export_anchor_28 __asm__("_RtwqStartup@0");
extern char rtworkq_export_anchor_29 __asm__("_RtwqUnjoinWorkQueue@8");
extern char rtworkq_export_anchor_30 __asm__("_RtwqUnlockPlatform@0");
extern char rtworkq_export_anchor_31 __asm__("_RtwqUnlockWorkQueue@4");
extern char rtworkq_export_anchor_32 __asm__("_RtwqUnregisterPlatformEvents@4");
extern char rtworkq_export_anchor_33 __asm__("_RtwqUnregisterPlatformFromMMCSS@0");
__attribute__((used)) static const void *const rtworkq_export_anchors[] = {
    &rtworkq_export_anchor_0,
    &rtworkq_export_anchor_1,
    &rtworkq_export_anchor_2,
    &rtworkq_export_anchor_3,
    &rtworkq_export_anchor_4,
    &rtworkq_export_anchor_5,
    &rtworkq_export_anchor_6,
    &rtworkq_export_anchor_7,
    &rtworkq_export_anchor_8,
    &rtworkq_export_anchor_9,
    &rtworkq_export_anchor_10,
    &rtworkq_export_anchor_11,
    &rtworkq_export_anchor_12,
    &rtworkq_export_anchor_13,
    &rtworkq_export_anchor_14,
    &rtworkq_export_anchor_15,
    &rtworkq_export_anchor_16,
    &rtworkq_export_anchor_17,
    &rtworkq_export_anchor_18,
    &rtworkq_export_anchor_19,
    &rtworkq_export_anchor_20,
    &rtworkq_export_anchor_21,
    &rtworkq_export_anchor_22,
    &rtworkq_export_anchor_23,
    &rtworkq_export_anchor_24,
    &rtworkq_export_anchor_25,
    &rtworkq_export_anchor_26,
    &rtworkq_export_anchor_27,
    &rtworkq_export_anchor_28,
    &rtworkq_export_anchor_29,
    &rtworkq_export_anchor_30,
    &rtworkq_export_anchor_31,
    &rtworkq_export_anchor_32,
    &rtworkq_export_anchor_33,
    0,
};
#elif defined(__x86_64__)
extern char rtworkq_export_anchor_0 __asm__("RtwqAddPeriodicCallback");
extern char rtworkq_export_anchor_1 __asm__("RtwqAllocateSerialWorkQueue");
extern char rtworkq_export_anchor_2 __asm__("RtwqAllocateWorkQueue");
extern char rtworkq_export_anchor_3 __asm__("RtwqBeginRegisterWorkQueueWithMMCSS");
extern char rtworkq_export_anchor_4 __asm__("RtwqBeginUnregisterWorkQueueWithMMCSS");
extern char rtworkq_export_anchor_5 __asm__("RtwqCancelDeadline");
extern char rtworkq_export_anchor_6 __asm__("RtwqCancelWorkItem");
extern char rtworkq_export_anchor_7 __asm__("RtwqCreateAsyncResult");
extern char rtworkq_export_anchor_8 __asm__("RtwqEndRegisterWorkQueueWithMMCSS");
extern char rtworkq_export_anchor_9 __asm__("RtwqEndUnregisterWorkQueueWithMMCSS");
extern char rtworkq_export_anchor_10 __asm__("RtwqGetWorkQueueMMCSSClass");
extern char rtworkq_export_anchor_11 __asm__("RtwqGetWorkQueueMMCSSPriority");
extern char rtworkq_export_anchor_12 __asm__("RtwqGetWorkQueueMMCSSTaskId");
extern char rtworkq_export_anchor_13 __asm__("RtwqInvokeCallback");
extern char rtworkq_export_anchor_14 __asm__("RtwqJoinWorkQueue");
extern char rtworkq_export_anchor_15 __asm__("RtwqLockPlatform");
extern char rtworkq_export_anchor_16 __asm__("RtwqLockSharedWorkQueue");
extern char rtworkq_export_anchor_17 __asm__("RtwqLockWorkQueue");
extern char rtworkq_export_anchor_18 __asm__("RtwqPutWaitingWorkItem");
extern char rtworkq_export_anchor_19 __asm__("RtwqPutWorkItem");
extern char rtworkq_export_anchor_20 __asm__("RtwqRegisterPlatformEvents");
extern char rtworkq_export_anchor_21 __asm__("RtwqRegisterPlatformWithMMCSS");
extern char rtworkq_export_anchor_22 __asm__("RtwqRemovePeriodicCallback");
extern char rtworkq_export_anchor_23 __asm__("RtwqScheduleWorkItem");
extern char rtworkq_export_anchor_24 __asm__("RtwqSetDeadline");
extern char rtworkq_export_anchor_25 __asm__("RtwqSetDeadline2");
extern char rtworkq_export_anchor_26 __asm__("RtwqSetLongRunning");
extern char rtworkq_export_anchor_27 __asm__("RtwqShutdown");
extern char rtworkq_export_anchor_28 __asm__("RtwqStartup");
extern char rtworkq_export_anchor_29 __asm__("RtwqUnjoinWorkQueue");
extern char rtworkq_export_anchor_30 __asm__("RtwqUnlockPlatform");
extern char rtworkq_export_anchor_31 __asm__("RtwqUnlockWorkQueue");
extern char rtworkq_export_anchor_32 __asm__("RtwqUnregisterPlatformEvents");
extern char rtworkq_export_anchor_33 __asm__("RtwqUnregisterPlatformFromMMCSS");
__attribute__((used)) static const void *const rtworkq_export_anchors[] = {
    &rtworkq_export_anchor_0,
    &rtworkq_export_anchor_1,
    &rtworkq_export_anchor_2,
    &rtworkq_export_anchor_3,
    &rtworkq_export_anchor_4,
    &rtworkq_export_anchor_5,
    &rtworkq_export_anchor_6,
    &rtworkq_export_anchor_7,
    &rtworkq_export_anchor_8,
    &rtworkq_export_anchor_9,
    &rtworkq_export_anchor_10,
    &rtworkq_export_anchor_11,
    &rtworkq_export_anchor_12,
    &rtworkq_export_anchor_13,
    &rtworkq_export_anchor_14,
    &rtworkq_export_anchor_15,
    &rtworkq_export_anchor_16,
    &rtworkq_export_anchor_17,
    &rtworkq_export_anchor_18,
    &rtworkq_export_anchor_19,
    &rtworkq_export_anchor_20,
    &rtworkq_export_anchor_21,
    &rtworkq_export_anchor_22,
    &rtworkq_export_anchor_23,
    &rtworkq_export_anchor_24,
    &rtworkq_export_anchor_25,
    &rtworkq_export_anchor_26,
    &rtworkq_export_anchor_27,
    &rtworkq_export_anchor_28,
    &rtworkq_export_anchor_29,
    &rtworkq_export_anchor_30,
    &rtworkq_export_anchor_31,
    &rtworkq_export_anchor_32,
    &rtworkq_export_anchor_33,
    0,
};
#elif defined(__aarch64__)
extern char rtworkq_export_anchor_0 __asm__("RtwqAddPeriodicCallback");
extern char rtworkq_export_anchor_1 __asm__("RtwqAllocateSerialWorkQueue");
extern char rtworkq_export_anchor_2 __asm__("RtwqAllocateWorkQueue");
extern char rtworkq_export_anchor_3 __asm__("RtwqBeginRegisterWorkQueueWithMMCSS");
extern char rtworkq_export_anchor_4 __asm__("RtwqBeginUnregisterWorkQueueWithMMCSS");
extern char rtworkq_export_anchor_5 __asm__("RtwqCancelDeadline");
extern char rtworkq_export_anchor_6 __asm__("RtwqCancelWorkItem");
extern char rtworkq_export_anchor_7 __asm__("RtwqCreateAsyncResult");
extern char rtworkq_export_anchor_8 __asm__("RtwqEndRegisterWorkQueueWithMMCSS");
extern char rtworkq_export_anchor_9 __asm__("RtwqEndUnregisterWorkQueueWithMMCSS");
extern char rtworkq_export_anchor_10 __asm__("RtwqGetWorkQueueMMCSSClass");
extern char rtworkq_export_anchor_11 __asm__("RtwqGetWorkQueueMMCSSPriority");
extern char rtworkq_export_anchor_12 __asm__("RtwqGetWorkQueueMMCSSTaskId");
extern char rtworkq_export_anchor_13 __asm__("RtwqInvokeCallback");
extern char rtworkq_export_anchor_14 __asm__("RtwqJoinWorkQueue");
extern char rtworkq_export_anchor_15 __asm__("RtwqLockPlatform");
extern char rtworkq_export_anchor_16 __asm__("RtwqLockSharedWorkQueue");
extern char rtworkq_export_anchor_17 __asm__("RtwqLockWorkQueue");
extern char rtworkq_export_anchor_18 __asm__("RtwqPutWaitingWorkItem");
extern char rtworkq_export_anchor_19 __asm__("RtwqPutWorkItem");
extern char rtworkq_export_anchor_20 __asm__("RtwqRegisterPlatformEvents");
extern char rtworkq_export_anchor_21 __asm__("RtwqRegisterPlatformWithMMCSS");
extern char rtworkq_export_anchor_22 __asm__("RtwqRemovePeriodicCallback");
extern char rtworkq_export_anchor_23 __asm__("RtwqScheduleWorkItem");
extern char rtworkq_export_anchor_24 __asm__("RtwqSetDeadline");
extern char rtworkq_export_anchor_25 __asm__("RtwqSetDeadline2");
extern char rtworkq_export_anchor_26 __asm__("RtwqSetLongRunning");
extern char rtworkq_export_anchor_27 __asm__("RtwqShutdown");
extern char rtworkq_export_anchor_28 __asm__("RtwqStartup");
extern char rtworkq_export_anchor_29 __asm__("RtwqUnjoinWorkQueue");
extern char rtworkq_export_anchor_30 __asm__("RtwqUnlockPlatform");
extern char rtworkq_export_anchor_31 __asm__("RtwqUnlockWorkQueue");
extern char rtworkq_export_anchor_32 __asm__("RtwqUnregisterPlatformEvents");
extern char rtworkq_export_anchor_33 __asm__("RtwqUnregisterPlatformFromMMCSS");
__attribute__((used)) static const void *const rtworkq_export_anchors[] = {
    &rtworkq_export_anchor_0,
    &rtworkq_export_anchor_1,
    &rtworkq_export_anchor_2,
    &rtworkq_export_anchor_3,
    &rtworkq_export_anchor_4,
    &rtworkq_export_anchor_5,
    &rtworkq_export_anchor_6,
    &rtworkq_export_anchor_7,
    &rtworkq_export_anchor_8,
    &rtworkq_export_anchor_9,
    &rtworkq_export_anchor_10,
    &rtworkq_export_anchor_11,
    &rtworkq_export_anchor_12,
    &rtworkq_export_anchor_13,
    &rtworkq_export_anchor_14,
    &rtworkq_export_anchor_15,
    &rtworkq_export_anchor_16,
    &rtworkq_export_anchor_17,
    &rtworkq_export_anchor_18,
    &rtworkq_export_anchor_19,
    &rtworkq_export_anchor_20,
    &rtworkq_export_anchor_21,
    &rtworkq_export_anchor_22,
    &rtworkq_export_anchor_23,
    &rtworkq_export_anchor_24,
    &rtworkq_export_anchor_25,
    &rtworkq_export_anchor_26,
    &rtworkq_export_anchor_27,
    &rtworkq_export_anchor_28,
    &rtworkq_export_anchor_29,
    &rtworkq_export_anchor_30,
    &rtworkq_export_anchor_31,
    &rtworkq_export_anchor_32,
    &rtworkq_export_anchor_33,
    0,
};
#endif
