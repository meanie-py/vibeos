//! A fresh RunToken is an unsafe assertion about the current execution context.
//! Review the ABI boundary AND its level. Helpers must take their caller's token.
//! This is a source check, with no name resolution or macro expansion.
use crate::{syntax::preorder, Corpus, Rule, SourceFile};
use std::collections::HashSet;
use tree_sitter::Node;

pub struct TokenEntries;

impl Rule for TokenEntries {
    fn name(&self) -> &'static str {
        "scan_token_entries"
    }

    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let mut out = Vec::new();
        for f in c.rust_files() {
            scan(f, &mut out)?;
        }
        out.sort();
        Ok(out)
    }
    fn one_rust_file(&self) -> bool {
        true
    }
}

const CORE: &str = "ntkrnl-sys/src/token.rs";

// File, symbol and ABI are all required. The bool distinguishes exported
// entry points from callbacks installed by address. Keep both lists closed.
fn reviewed(path: &str, name: &str, abi: &str) -> Option<(&'static str, bool)> {
    let level = match (path, name, abi) {
        // Pageable native keyed-event operations retain the event while waiting.
        ("ex-rust/src/keyedevt.rs", "NtWaitForKeyedEvent" | "NtReleaseKeyedEvent", "system")
        | ("ps-rust/src/query.rs", "NtSetInformationThread", "system")
        | ("ps-rust/src/security.rs", "PspSetPrimaryToken", "system")
        | ("ps-rust/src/thread.rs", "PsCreateSystemThread" | "NtCreateThread", "system") => "BelowDispatch",
        // NtQuerySystemInformation dispatch table slots 5 and 57.
        ("ex-rust/src/sysinfo.rs", "QSI_SystemProcessInformation", "C") => return Some(("BelowDispatch", false)),
        // Filesystem database changes, volume enumeration and object security
        // dispatch all require waitable thread context.
        ("iomgr-rust/src/volume.rs", "IoEnumerateRegisteredFiltersList" | "IoRegisterFileSystem"
            | "IoUnregisterFileSystem" | "IoRegisterFsRegistrationChange"
            | "IoUnregisterFsRegistrationChange", "system")
        | ("iomgr-rust/src/file.rs", "IopGetSetSecurityObject", "system")
        | ("fltmgr-rust/src/Volume.rs", "FltEnumerateVolumes", "system") => "BelowDispatch",
        // Token mutation after handle lookup at native system-service entries.
        ("se-rust/src/tokenadj.rs", "NtAdjustPrivilegesToken" | "NtAdjustGroupsToken", "system")
        | ("se-rust/src/tokencls.rs", "NtSetInformationToken", "system") => "BelowDispatch",
        // WDF loader registration and the loader's C module ABI, reached
        // from pageable version binding, unbinding and registration.
        ("wdfldr-rust/src/wdfldr/wdfldr.rs", "WdfRegisterLibrary" | "WdfRegisterClassLibrary", "system")
        | ("wdfldr-rust/src/wdfldr/library.rs", "LibraryFindOrLoad" | "LibraryReference"
            | "LibraryDereference" | "LibraryLinkInClient", "C") => "BelowDispatch",
        // Handle and process management entries use resident push locks in thread
        // context. The security routines retain the PspLock* field and mode.
        ("ex-rust/src/handle.rs", "ExCreateHandleTable" | "ExRemoveHandleTable", "system")
        | ("ps-rust/src/process.rs", "PsGetNextProcessThread" | "PsSetProcessWin32Process", "system")
        | ("ps-rust/src/query.rs", "NtSetInformationProcess" | "NtQueryInformationThread", "system")
        | ("ps-rust/src/kill.rs", "PspDeleteThread", "system")
        | ("ps-rust/src/security.rs", "PsReferencePrimaryToken" | "PsRevertThreadToSelf"
            | "PsImpersonateClient" | "PsReferenceImpersonationToken"
            | "PsDisableImpersonation" | "PsRestoreImpersonation", "system")
        | ("config-rust/src/cmapi.rs", "CmDeleteKey", "system")
        | ("ob-rust/src/obsdcach.rs", "ObDereferenceSecurityDescriptor", "system") => "BelowDispatch",
        // NtQuerySystemInformation table slots 16 and 64, after buffer locking.
        ("ex-rust/src/sysinfo.rs", "QSI_SystemHandleInformation" | "QSI_SystemExtendedHandleInformation", "C") => return Some(("BelowDispatch", false)),
        // Pageable named-pipe filesystem dispatch registered in npfs/main.rs.
        ("npfs-rust/src/create.rs", "NpFsdCreate", "system")
        | ("npfs-rust/src/fileinfo.rs", "NpFsdSetInformation" | "NpFsdQueryInformation", "system")
        | ("npfs-rust/src/flushbuf.rs", "NpFsdFlushBuffers", "system")
        | ("npfs-rust/src/read.rs", "NpFsdRead", "system")
        | ("npfs-rust/src/seinfo.rs", "NpFsdQuerySecurityInfo" | "NpFsdSetSecurityInfo", "system")
        | ("npfs-rust/src/volinfo.rs", "NpFsdQueryVolumeInformation", "system")
        | ("npfs-rust/src/write.rs", "NpFsdWrite", "system") => return Some(("BelowDispatch", false)),
        (
            "mountmgr-rust/src/mountmgr.rs",
            "MountMgrSendSyncDeviceIoCtl" | "MountMgrMountedDeviceRemoval",
            "C",
        ) => "BelowDispatch",
        // Synchronous PnP, shutdown and I/O joins. None of the new
        // event waits allow a timeout, an alert or user-mode stack swap.
        ("acpi-rust/src/buspdo.rs", "Bus_GetDeviceCapabilities", "C")
        | ("atapi-rust/src/atapi/atapi.rs", "AtaPnpQueryInterface" | "AtaPnpRepeatRequest", "C")
        | ("cc-rust/src/lazywrite.rs", "CcWaitForCurrentLazyWriterActivity", "system")
        | ("cc-rust/src/view.rs", "CcRosInitializeFileCache", "C")
        | (
            "cdrom-rust/src/zpodd.rs",
            "DeviceQueryD3ColdInterface"
            | "DeviceSendEnableIdlePowerIoctl"
            | "DeviceZPODDGetPowerupReason",
            "C",
        )
        | ("disk-rust/src/diskwmi.rs", "DiskPerformSmartCommand", "C")
        | ("disk-rust/src/diskwmi.rs", "DiskSendFailurePredictIoctl", "system")
        | ("disk-rust/src/geometry.rs", "DiskGetPortGeometry", "system")
        | ("disk-rust/src/geometry.rs", "DiskIsNT4Geometry", "C")
        | (
            "fs_rec-rust/src/blockdev.rs",
            "FsRecGetDeviceSectors" | "FsRecGetDeviceSectorSize" | "FsRecReadBlock",
            "system",
        )
        | ("fsrtl-rust/src/fastio.rs", "FsRtlGetFileSize", "system")
        | ("iomgr-rust/src/driver.rs", "IopReinitializeBootDrivers", "system")
        | ("iomgr-rust/src/ramdisk.rs", "IopStartRamdisk", "system")
        | ("iomgr-rust/src/remlock.rs", "IoReleaseRemoveLockAndWaitEx", "system")
        | ("ks-rust/src/irp.rs", "KsQueryInformationFile" | "KsSetInformationFile", "system")
        | ("pcix-rust/src/usage.rs", "PciSendDeviceUsageToParent", "system")
        | ("pnpmgr-rust/src/pnpirp.rs", "IopSynchronousCall", "C")
        | ("pnpmgr-rust/src/pnpreport.rs", "IoReportTargetDeviceChange", "system")
        | ("usbaudio-rust/src/usbaudio.rs", "SubmitUrbSync", "C")
        | ("usbccgp-rust/src/function.rs", "USBCCGP_QueryInterface", "C")
        | ("usbccgp-rust/src/misc.rs", "USBCCGP_SyncUrbRequest", "C")
        | ("usbstor-rust/src/misc.rs", "USBSTOR_GetBusInterface", "system")
        | ("usbstor-rust/src/misc.rs", "USBSTOR_SyncUrbRequest", "C") => "BelowDispatch",
        // KS device, filter and pin KMUTEX waits in thread context.
        (
            "ks-rust/src/bag.rs",
            "KsAddItemToObjectBag"
            | "KsRemoveItemFromObjectBag"
            | "KsCopyObjectBagItems"
            | "KsFreeObjectBag"
            | "_KsEdit",
            "system",
        )
        | (
            "ks-rust/src/filter.rs",
            "IKsProcessingObject_fnReset"
            | "IKsFilter_fnAddProcessPin"
            | "IKsFilter_fnRemoveProcessPin"
            | "IKsFilter_DispatchCreatePin",
            "system",
        )
        | (
            "ks-rust/src/pin.rs",
            "IKsPin_PinStatePropertyHandler"
            | "IKsPin_PinAllocatorFramingPropertyHandler"
            | "IKsPin_PinDataFormatPropertyHandler",
            "system",
        ) => "BelowDispatch",
        // Nonpaged driver list operations and ClassPnP cache snapshots.
        ("classpnp-rust/src/class.rs", "ServiceTransferRequest", "C")
        | ("classpnp-rust/src/class_part_b.rs", "ClassInterpretSenseInfo", "system")
        | ("classpnp-rust/src/class_part_c.rs", "ClasspBlockLimitsDataSnapshot", "C")
        | ("classpnp-rust/src/class_part_d.rs", "ClasspRefreshFunctionSupportInfo", "C")
        | ("classpnp-rust/src/clntirp.rs", "DequeueDeferredClientIrp", "C")
        | ("classpnp-rust/src/utils.rs", "ClassDeviceHwFirmwareGetInfoProcess", "C")
        | ("classpnp-rust/src/xferpkt.rs", "NewTransferPacket", "C")
        | (
            "usbport-rust/src/endpoint.rs",
            "USBPORT_EndpointHasQueuedTransfers"
            | "USBPORT_NukeAllEndpoints"
            | "USBPORT_DeleteEndpoint"
            | "USBPORT_ClosePipe",
            "system",
        )
        | (
            "usbport-rust/src/queue.rs",
            // The two QueuePending entries run at the submitter's IRQL, with no usbport lock held,
            // except that PendingTransferIrp calls PendingUrbToEndpoint under
            // FlushPendingTransferSpinLock (the documented order).
            "USBPORT_QueueActiveUrbToEndpoint"
            | "USBPORT_QueuePendingUrbToEndpoint"
            | "USBPORT_QueuePendingTransferIrp"
            | "USBPORT_AbortEndpoint",
            "system",
        )
        | (
            "usbport-rust/src/usbport.rs",
            "USBPORT_FindUSB2Controller" | "USBPORT_FlushDoneTransfers",
            "system",
        ) => "AtMostDispatch",
        // KeInitializeDpc installs the event producer. Only the receiver waits.
        ("acpi-rust/src/bus.rs", "acpi_bus_generate_event_dpc", "system") => "Dispatch",
        (
            "acpi-rust/src/bus.rs",
            "acpi_bus_receive_event" | "acpi_bus_register_driver" | "acpi_bus_unregister_driver",
            "C",
        )
        | ("acpi-rust/src/pnp.rs", "Bus_InitializePdo", "C")
        | ("classpnp-rust/src/power.rs", "ClasspEnableIdlePower", "C")
        | (
            "fltmgr-rust/src/Messaging.rs",
            "FltCreateCommunicationPort" | "FltpServerPortClose",
            "system",
        )
        | ("fltmgr-rust/src/Messaging.rs", "FltpMsgCreate" | "FltpDisconnectPort", "C")
        | (
            "config-rust/src/cmalloc.rs",
            "CmpFreeKeyControlBlock"
            | "CmpAllocateKeyControlBlock"
            | "CmpAllocateDelayItem"
            | "CmpFreeDelayItem",
            "system",
        )
        | (
            "config-rust/src/cmdelay.rs",
            "CmpDelayDerefKeyControlBlock" | "CmpAddToDelayedClose" | "CmpRemoveFromDelayedClose",
            "system",
        )
        | ("config-rust/src/cmhook.rs", "CmRegisterCallback", "system") => "BelowDispatch",
        ("iomgr-rust/src/irp.rs", "IoForwardIrpSynchronously", "system") => "BelowDispatch",
        // Ordinary driver spin locks. Cancel paths enter these scopes only
        // after releasing the I/O manager's cancel lock.
        (
            "classpnp-rust/src/clntirp.rs",
            "EnqueueDeferredClientIrp" | "ClasspDequeueIdleRequest",
            "C",
        ) => "AtMostDispatch",
        ("classpnp-rust/src/debug.rs", "DbgLogSendPacket" | "DbgLogReturnPacket", "C") => {
            "AtMostDispatch"
        }
        (
            "classpnp-rust/src/dictlib.rs",
            "GetDictionaryEntry" | "AllocateDictionaryEntry" | "FreeDictionaryEntry",
            "C",
        ) => "AtMostDispatch",
        (
            "classpnp-rust/src/utils.rs",
            "ClasspPerfIncrementErrorCount" | "ClasspPerfIncrementSuccessfulIo",
            "C",
        ) => "AtMostDispatch",
        ("classpnp-rust/src/xferpkt.rs", "DestroyTransferPacket", "C") => "AtMostDispatch",
        (
            "usbstor-rust/src/error.rs",
            "USBSTOR_ResetDeviceWorkItemRoutine" | "USBSTOR_QueueResetDevice",
            "system",
        ) => "AtMostDispatch",
        // partmgr's list of partitions, under a plain spin lock: reads and writes come at DISPATCH_LEVEL or
        // below, and so do their completions. The others run in a thread.
        (
            "partmgr-rust/src/partmgr.rs",
            "PartMgrUpdatePartitionDevices"
            | "FdoIoctlDiskUpdateProperties"
            | "FdoHandleSurpriseRemoval",
            "C",
        ) => "AtMostDispatch",
        ("partmgr-rust/src/partmgr.rs", "PartMgrReadWrite", "system")
        | ("partmgr-rust/src/verify.rs", "disk_done", "system") => {
            return Some(("AtMostDispatch", false))
        }
        (
            "usbstor-rust/src/queue.rs",
            "USBSTOR_RemoveIrp" | "USBSTOR_QueueTerminateRequest" | "USBSTOR_QueueRelease",
            "C",
        ) => "AtMostDispatch",
        ("usbstor-rust/src/queue.rs", "USBSTOR_StartIo", "system") => "AtMostDispatch",
        (
            "usbport-rust/src/device.rs",
            "USBPORT_RemoveDeviceHandle" | "USBPORT_ValidateDeviceHandle",
            "system",
        ) => "AtMostDispatch",
        ("usbport-rust/src/iface.rs", "USBHI_RootHubInitNotification", "system") => {
            "AtMostDispatch"
        }
        ("usbport-rust/src/urb.rs", "USBPORT_HandleGetCurrentFrame", "system") => "AtMostDispatch",
        (
            "usbport-rust/src/usbport.rs",
            "USBPORT_RemoveUSBxFdo" | "USBPORT_SignalWorkerThread" | "USBPORT_FindMiniPort",
            "system",
        ) => "AtMostDispatch",
        (
            "usbport-rust/src/power.rs",
            "USBPORT_CompletePdoWaitWake"
            | "USBPORT_CancelPendingWakeIrp"
            | "USBPORT_DoIdleNotificationCallback",
            "system",
        ) => "AtMostDispatch",
        ("ex-rust/src/handle.rs", "ExCreateHandle", "system") => "BelowDispatch",
        (
            "ex-rust/src/locale.rs",
            "NtQueryDefaultLocale" | "NtQueryInstallUILanguage" | "NtQueryDefaultUILanguage",
            "system",
        ) => "BelowDispatch",
        (
            "ex-rust/src/resource.rs",
            "ExDeleteResourceLite" | "ExInitializeResourceLite",
            "system",
        ) => "AtMostDispatch",
        ("ex-rust/src/rundown.rs", "ExfWaitForRundownProtectionRelease", "C" | "fastcall") => {
            "BelowDispatch"
        }
        (
            "ex-rust/src/sysinfo.rs",
            "ExGetCurrentProcessorCpuUsage" | "ExGetCurrentProcessorCounts",
            "system",
        ) => "AnyIrql",
        (
            "ex-rust/src/uuid.rs",
            "NtAllocateLocallyUniqueId" | "ExUuidCreate" | "NtAllocateUuids" | "NtSetUuidSeed",
            "system",
        ) => "BelowDispatch",
        // Fast and guarded mutex entry contracts require a thread at
        // PASSIVE/APC. Self-synchronized reset bypasses acquisition.
        (
            "fsrtl-rust/src/filtrctx.rs",
            "FsRtlLookupPerFileObjectContext"
            | "FsRtlLookupPerStreamContextInternal"
            | "FsRtlInsertPerFileObjectContext"
            | "FsRtlInsertPerStreamContext"
            | "FsRtlRemovePerFileObjectContext"
            | "FsRtlRemovePerStreamContext"
            | "FsRtlTeardownPerStreamContexts",
            "system",
        )
        | (
            "fsrtl-rust/src/largemcb.rs",
            "FsRtlAddLargeMcbEntry"
            | "FsRtlGetNextLargeMcbEntry"
            | "FsRtlLookupLargeMcbEntry"
            | "FsRtlLookupLastLargeMcbEntryAndIndex"
            | "FsRtlLookupLastLargeMcbEntry"
            | "FsRtlNumberOfRunsInLargeMcb"
            | "FsRtlRemoveLargeMcbEntry"
            | "FsRtlResetLargeMcb"
            | "FsRtlSplitLargeMcb"
            | "FsRtlTruncateLargeMcb",
            "system",
        ) => "BelowDispatch",
        (
            "fsrtl-rust/src/unc.rs",
            "FsRtlDeregisterUncProvider" | "FsRtlRegisterUncProvider",
            "system",
        ) => "Passive",
        (
            "iomgr-rust/src/cancel_ex.rs",
            "NtCancelIoFileEx" | "NtCancelSynchronousIoFile",
            "system",
        ) => "Passive",
        // Native Io link and event routines open and close kernel handles.
        // Only the exported entries introduce a passive execution token.
        (
            "iomgr-rust/src/symlink.rs",
            "IoCreateSymbolicLink" | "IoCreateUnprotectedSymbolicLink" | "IoDeleteSymbolicLink",
            "system",
        )
        | (
            "iomgr-rust/src/ioevent.rs",
            "IoCreateNotificationEvent" | "IoCreateSynchronizationEvent",
            "system",
        ) => "Passive",
        ("iomgr-rust/src/device.rs", "IoDeleteDevice", "system") => "AtMostDispatch",
        ("iomgr-rust/src/driver.rs", "IopLoadDriver", "C") => "Passive",
        ("iomgr-rust/src/driver.rs", "NtLoadDriver" | "NtUnloadDriver", "system") => "Passive",
        (
            "iomgr-rust/src/iotimer.rs",
            "IopTimerDispatch"
            | "IopRemoveTimerFromTimerList"
            | "IoInitializeTimer"
            | "IoStartTimer"
            | "IoStopTimer",
            "system",
        ) => "AtMostDispatch",
        (
            "iomgr-rust/src/irq.rs",
            "IopSynchronizePassiveInterrupt" | "IoConnectInterruptEx" | "IoDisconnectInterruptEx",
            "system",
        ) => "Passive",
        // Only in the KeGetCurrentIrql() >= DISPATCH_LEVEL branch.
        ("iomgr-rust/src/util.rs", "IoGetStackLimits", "system") => "Interrupt",
        (
            "ntoskrnl-rust/src/mm/section.rs",
            "MmMakeDataSectionResident" | "MmCheckDirtySegment" | "MmNotPresentFaultSectionView",
            "system",
        ) => "BelowDispatch",
        ("ntoskrnl-rust/src/pnpmgr/pnpprop.rs", "PiPropReleaseDevice", "C") => "BelowDispatch",
        (
            "ntoskrnl-rust/src/pnpmgr/pnpprop.rs",
            "IoSetDevicePropertyData"
            | "IoGetDevicePropertyData"
            | "IoSetDeviceInterfacePropertyData"
            | "IoGetDeviceInterfacePropertyData",
            "system",
        ) => "BelowDispatch",
        (
            "ob-rust/src/devicemap.rs",
            "ObSetDeviceMap"
            | "ObSetDirectoryDeviceMap"
            | "ObpReferenceDeviceMap"
            | "ObDereferenceDeviceMap"
            | "ObInheritDeviceMap"
            | "ObQueryDeviceMapInformation",
            "system",
        )
        | ("ob-rust/src/devicemap.rs", "ObfDereferenceDeviceMap", "C" | "fastcall")
        | ("ob-rust/src/inherit_list.rs", "ObVibeStageInheritList", "system")
        | ("ob-rust/src/obdir.rs", "ObpGetShadowDirectory", "system")
        | ("ob-rust/src/obhandle.rs", "ObInitProcess", "system")
        | (
            "ob-rust/src/oblink.rs",
            "ObpDeleteSymbolicLinkName" | "ObpCreateSymbolicLinkName",
            "system",
        ) => "BelowDispatch",
        (
            "se-rust/src/srm.rs",
            "SeRmInitPhase0"
            | "SepRmInsertLogonSessionIntoToken"
            | "SepRmRemoveLogonSessionFromToken"
            | "SeGetLogonIdDeviceMap"
            | "SeMarkLogonSessionForTerminationNotification"
            | "SeRegisterLogonSessionTerminatedRoutine"
            | "SeUnregisterLogonSessionTerminatedRoutine",
            "system",
        )
        | (
            "se-rust/src/srm.rs",
            "SepRmReferenceLogonSession" | "SepRmDereferenceLogonSession",
            "C",
        ) => "BelowDispatch",
        // PsCreateSystemThread starts the command loop in SeRmInitPhase1.
        ("se-rust/src/srm.rs", "SepRmCommandServerThread", "system") => {
            return Some(("Passive", false))
        }
        ("po-rust/src/events.rs", "PopAddRemoveSysCapsCallback", "system")
        | (
            "po-rust/src/power.rs",
            "PopQuerySystemPowerStateTraverse" | "PopSetSystemPowerStateTraverse",
            "C",
        )
        | ("po-rust/src/power.rs", "PopSetSystemPowerState", "system") => "Passive",
        ("ps-rust/src/job.rs", "PspDeleteJob" | "NtCreateJobObject", "system") => "BelowDispatch",

        // System-information table, MM segment visitor and handle-table enumerator.
        ("ex-rust/src/sysinfo.rs", "QSI_SystemModuleInformation", "C")
        | ("ntoskrnl-rust/src/mm/section.rs", "FreeSegmentPage", "C")
        | ("ob-rust/src/obhandle.rs", "ObpDuplicateHandleCallback", "system") => {
            return Some(("BelowDispatch", false))
        }
        // APC kernel routine, DPCs, work item trampolines and system thread.
        ("iomgr-rust/src/cancel_ex.rs", "cancel_apc_kernel", "system") => {
            return Some(("Apc", false))
        }
        ("iomgr-rust/src/error.rs", "IopLogDpcRoutine", "system")
        | ("iomgr-rust/src/irq.rs", "IopPassiveDpc", "system")
        | ("npfs-rust/src/waitsup.rs", "NpTimerDispatch", "system") => {
            return Some(("Dispatch", false))
        }
        ("iomgr-rust/src/error.rs", "IopLogWorker", "system")
        | ("iomgr-rust/src/irq.rs", "IopPassiveWorker", "system")
        | ("ntkrnl-sys/src/dispatcher.rs", "deliver", "system") => return Some(("Passive", false)),
        // Driver dispatch table and the I/O manager's cancel callback.
        ("npfs-rust/src/cleanup.rs", "NpFsdCleanup", "system")
        | ("npfs-rust/src/create.rs", "NpFsdCreateNamedPipe", "system")
        | ("npfs-rust/src/fsctrl.rs", "NpFsdFileSystemControl", "system")
        | ("npfs-rust/src/waitsup.rs", "NpCancelWaitQueueIrp", "system") => {
            return Some(("AtMostDispatch", false))
        }
        _ => return None,
    };
    Some((level, true))
}

fn exported(function: Node, text: &str) -> bool {
    let mut prev = function.prev_named_sibling();
    while let Some(n) = prev {
        match n.kind() {
            "attribute_item" if &text[n.byte_range()] == "#[no_mangle]" => return true,
            "attribute_item" | "line_comment" | "block_comment" => prev = n.prev_named_sibling(),
            _ => break,
        }
    }
    false
}

fn check(path: &str, text: &str, id: Node, seen: &mut HashSet<usize>) -> Result<(), String> {
    let symbol = text[id.byte_range()].trim_start_matches("r#");
    let parent = id.parent().unwrap();
    if path == CORE
        && parent.kind() == "function_item"
        && parent.child_by_field_name("name") == Some(id)
    {
        return Ok(());
    }
    let mut ancestors = std::iter::successors(id.parent(), |n| n.parent());
    let mut call = None;
    let function = loop {
        let Some(n) = ancestors.next() else {
            return Err("outside a function".into());
        };
        match n.kind() {
            "use_as_clause" => return Err("constructor alias".into()),
            "use_declaration"
                if symbol == "with_token" && text[n.byte_range()].starts_with("use ") =>
            {
                return Ok(())
            }
            "call_expression" if call.is_none() => call = Some(n),
            // The grammar can recover from valid casts before comparisons
            // elsewhere in the file (e.g. ExpGetAcpiTable). Fail closed
            // on a damaged entry or constructor, not an unrelated function.
            "ERROR" => return Err("cannot parse the token site".into()),
            "function_item" if n.has_error() => return Err("cannot parse the entry".into()),
            "function_item" => break n,
            "closure_expression" | "async_block" | "loop_expression" | "while_expression"
            | "for_expression" | "token_tree" | "macro_definition" => {
                return Err(format!("inside {}", n.kind()))
            }
            _ => {}
        }
    };
    let callee = call
        .and_then(|c| c.child_by_field_name("function"))
        .ok_or("expected a direct call")?;
    let name = function
        .child_by_field_name("name")
        .ok_or("unnamed function")?;
    let name = &text[name.byte_range()];
    let outer = function.parent().ok_or("missing parent")?;
    if !seen.insert(function.start_byte()) {
        return Err(format!("second token in {name}"));
    }
    if symbol == "conjure" && path == CORE && &text[callee.byte_range()] == "RunToken::conjure" {
        // Entry and the two rebranding operations, both consuming or
        // exclusively borrowing a token at the same waitable level.
        let step = name == "step"
            && outer.parent().is_some_and(|imp| {
                imp.kind() == "impl_item"
                    && imp
                        .child_by_field_name("type")
                        .is_some_and(|ty| &text[ty.byte_range()] == "WaitSequence<'_, L>")
            });
        if step || (outer.kind() == "source_file" && matches!(name, "wait_for" | "with_token")) {
            return Ok(());
        }
    }
    if symbol != "with_token" || outer.kind() != "source_file" {
        return Err(format!(
            "unreviewed constructor or nested function in {name}"
        ));
    }
    let mut cursor = function.walk();
    let mods = function
        .children(&mut cursor)
        .find(|n| n.kind() == "function_modifiers")
        .ok_or_else(|| format!("{name} is a helper"))?;
    let abi = text[mods.byte_range()]
        .strip_prefix("unsafe extern \"")
        .and_then(|m| m.strip_suffix('"'))
        .ok_or_else(|| format!("{name} must be an unsafe ABI entry"))?;
    let (expected, needs_export) =
        reviewed(path, name, abi).ok_or_else(|| format!("unreviewed {abi} entry {name}"))?;
    if needs_export && !exported(function, text) {
        return Err(format!("{name} is missing #[no_mangle]"));
    }
    let direct = callee.kind() == "generic_function"
        && callee.child_by_field_name("function").is_some_and(|f| {
            f.end_byte() == id.end_byte() && matches!(f.kind(), "identifier" | "scoped_identifier")
        });
    if !direct {
        return Err(format!(
            "{name} requires a direct with_token::<{expected}, _> call"
        ));
    }
    let level = callee
        .child_by_field_name("type_arguments")
        .and_then(|args| args.named_child(0))
        .ok_or("missing IRQL class")?;
    let actual = &text[level.byte_range()];
    if actual.strip_prefix("ntkrnl_sys::token::").unwrap_or(actual) != expected {
        return Err(format!("{name} requires {expected}, found {actual}"));
    }
    Ok(())
}

fn scan(f: &SourceFile, out: &mut Vec<String>) -> Result<(), String> {
    let path = f.path.to_string_lossy();
    let Some(path) = path.strip_prefix("sdk/lib/rust/") else {
        return Ok(());
    };
    if matches!(
        path,
        "kernel-safety/src/models.rs"
            | "kernel-safety/tests/misuse.rs"
            | "kernel-safety-loom/src/irp_model.rs"
            | "fsrtl-mcb-test/kernel/src/lib.rs"
    ) || !["with_token", "conjure", "remint_at_ffi_entry"]
        .iter()
        .any(|s| f.text.contains(s))
    {
        return Ok(());
    }
    let tree = f.rust_tree()?;
    let mut seen = HashSet::new();
    for id in preorder(tree.root_node()).filter(|n| n.kind() == "identifier") {
        if matches!(
            f.text[id.byte_range()].trim_start_matches("r#"),
            "with_token" | "conjure" | "remint_at_ffi_entry"
        ) {
            if let Err(why) = check(path, &f.text, id, &mut seen) {
                out.push(format!(
                    "{}:{}: {why}. Pass the entry's RunToken to helpers",
                    f.path.display(),
                    id.start_position().row + 1
                ));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const DRIVER: &str = "iomgr-rust/src/driver.rs";
    const CALL: &str = "with_token::<Passive, _>(run);";

    fn findings(path: &str, source: &str) -> Vec<String> {
        let f = SourceFile::new(format!("sdk/lib/rust/{path}").into(), source.into());
        let mut out = Vec::new();
        scan(&f, &mut out).unwrap();
        out
    }

    fn entry(body: &str) -> String {
        format!(r#"#[no_mangle] pub unsafe extern "system" fn NtLoadDriver() {{ {body} }}"#)
    }

    #[test]
    fn handle_entries_are_exactly_passive() {
        let links = "iomgr-rust/src/symlink.rs";
        let events = "iomgr-rust/src/ioevent.rs";
        for (file, name) in [
            (links, "IoCreateSymbolicLink"),
            (links, "IoCreateUnprotectedSymbolicLink"),
            (links, "IoDeleteSymbolicLink"),
            (events, "IoCreateNotificationEvent"),
            (events, "IoCreateSynchronizationEvent"),
        ] {
            let src = entry(CALL).replace("NtLoadDriver", name);
            assert!(findings(file, &src).is_empty());
            assert_eq!(
                findings(file, &src.replace("Passive", "BelowDispatch")).len(),
                1
            );
            assert_eq!(findings(file, &src.replace("Passive", "Dispatch")).len(), 1);
        }
        assert_eq!(
            findings(
                events,
                &entry(CALL).replace("NtLoadDriver", "IopCreateEvent")
            )
            .len(),
            1
        );
    }

    #[test]
    fn reviewed_entries_and_forwarding() {
        let src = format!(
            r#"
            use ntkrnl_sys::{{token::{{with_token, Passive}}}};
            fn run(t: RunToken<'_, Passive>) {{ inner(t); }}
            // with_token::<Fake,_>(...)
            const DOC: &str = "remint_at_ffi_entry conjure";
            {}"#,
            entry(CALL)
        );
        assert!(findings(DRIVER, &src).is_empty());
        let other = format!("fn other() {{ let a = ; }} {src}");
        assert!(findings(DRIVER, &other).is_empty());
        let callback = r#"unsafe extern "system" fn IopPassiveDpc() {
            ntkrnl_sys::token::with_token::<ntkrnl_sys::token::Dispatch, _>(|t| run(t));
        }"#;
        assert!(findings("iomgr-rust/src/irq.rs", callback).is_empty());
    }

    #[test]
    fn file_symbol_export_abi_and_level_are_all_required() {
        let src = entry(CALL);
        assert_eq!(findings("other/src/driver.rs", &src).len(), 1);
        for bad in [
            src.replace("NtLoadDriver", "NtInvented"),
            src.replace("#[no_mangle]", ""),
            src.replace("system", "C"),
            src.replace("unsafe ", ""),
            src.replace("Passive", "BelowDispatch"),
            src.replace("Passive", "_"),
            format!("impl Driver {{ {src} }}"),
            format!("fn outer() {{ {src} }}"),
            format!("unsafe fn helper() {{ {CALL} }}"),
        ] {
            assert_eq!(findings(DRIVER, &bad).len(), 1, "{bad}");
        }
    }

    #[test]
    fn aliases_escapes_and_indirect_calls() {
        for bad in [
            "use ntkrnl_sys::token::with_token as mint;",
            "pub use ntkrnl_sys::token::{with_token};",
            "fn helper() { with_token::<",
            "fn helper() { r#with_token::<Passive, _>(run); }",
            "fn helper() { token::remint_at_ffi_entry::<Passive>(); }",
            "macro_rules! fresh { () => { with_token::<Passive, _>(run) } }",
            &entry("let a = ; with_token::<Passive, _>(run);"),
            &entry("let f = with_token::<Passive, _>;"),
            &entry("take(with_token::<Passive, _>);"),
            &entry("wrapper!(with_token::<Passive, _>(run));"),
            &entry("let f = || with_token::<Passive, _>(run);"),
            &entry("loop { with_token::<Passive, _>(run); }"),
            &entry(&CALL.repeat(2)),
        ] {
            assert_eq!(findings(DRIVER, bad).len(), 1, "{bad}");
        }
    }

    #[test]
    fn private_rebranding_is_confined() {
        let wait = "unsafe fn wait_for() { k(RunToken::conjure()) }";
        let step = "impl<L> WaitSequence<'_, L> { unsafe fn step() { k(RunToken::conjure()) } }";
        assert!(findings(CORE, wait).is_empty());
        assert!(findings(CORE, step).is_empty());
        assert_eq!(findings(DRIVER, wait).len(), 1);
        assert_eq!(
            findings(CORE, &step.replace("WaitSequence", "Other")).len(),
            1
        );
        assert_eq!(findings(CORE, &wait.replace("wait_for", "helper")).len(), 1);
    }
}
