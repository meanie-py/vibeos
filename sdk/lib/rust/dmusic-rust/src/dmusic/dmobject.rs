use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// #define COBJMACROS: no Rust counterpart (C object-macro switch only).
// WINE_DEFAULT_DEBUG_CHANNEL(dmobj) / WINE_DECLARE_DEBUG_CHANNEL(dmfile):
// debug-channel registration macros, no declaration emitted here.

pub const CHUNK_HDR_SIZE: usize = core::mem::size_of::<FOURCC>() + core::mem::size_of::<DWORD>();
#[no_mangle]
pub unsafe extern "C" fn debugstr_dmguid(id: *const GUID) -> *const ::core::ffi::c_char {
    let mut i: c_uint;
    let guids = [
        (&raw const CLSID_AudioVBScript, b"CLSID_AudioVBScript\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusic, b"CLSID_DirectMusic\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicAudioPathConfig, b"CLSID_DirectMusicAudioPathConfig\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicAuditionTrack, b"CLSID_DirectMusicAuditionTrack\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicBand, b"CLSID_DirectMusicBand\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicBandTrack, b"CLSID_DirectMusicBandTrack\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicChordMapTrack, b"CLSID_DirectMusicChordMapTrack\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicChordMap, b"CLSID_DirectMusicChordMap\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicChordTrack, b"CLSID_DirectMusicChordTrack\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicCollection, b"CLSID_DirectMusicCollection\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicCommandTrack, b"CLSID_DirectMusicCommandTrack\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicComposer, b"CLSID_DirectMusicComposer\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicContainer, b"CLSID_DirectMusicContainer\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicGraph, b"CLSID_DirectMusicGraph\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicLoader, b"CLSID_DirectMusicLoader\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicLyricsTrack, b"CLSID_DirectMusicLyricsTrack\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicMarkerTrack, b"CLSID_DirectMusicMarkerTrack\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicMelodyFormulationTrack, b"CLSID_DirectMusicMelodyFormulationTrack\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicMotifTrack, b"CLSID_DirectMusicMotifTrack\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicMuteTrack, b"CLSID_DirectMusicMuteTrack\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicParamControlTrack, b"CLSID_DirectMusicParamControlTrack\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicPatternTrack, b"CLSID_DirectMusicPatternTrack\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicPerformance, b"CLSID_DirectMusicPerformance\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicScript, b"CLSID_DirectMusicScript\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicScriptAutoImpSegment, b"CLSID_DirectMusicScriptAutoImpSegment\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicScriptAutoImpPerformance, b"CLSID_DirectMusicScriptAutoImpPerformance\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicScriptAutoImpSegmentState, b"CLSID_DirectMusicScriptAutoImpSegmentState\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicScriptAutoImpAudioPathConfig, b"CLSID_DirectMusicScriptAutoImpAudioPathConfig\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicScriptAutoImpAudioPath, b"CLSID_DirectMusicScriptAutoImpAudioPath\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicScriptAutoImpSong, b"CLSID_DirectMusicScriptAutoImpSong\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicScriptSourceCodeLoader, b"CLSID_DirectMusicScriptSourceCodeLoader\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicScriptTrack, b"CLSID_DirectMusicScriptTrack\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicSection, b"CLSID_DirectMusicSection\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicSegment, b"CLSID_DirectMusicSegment\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicSegmentState, b"CLSID_DirectMusicSegmentState\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicSegmentTriggerTrack, b"CLSID_DirectMusicSegmentTriggerTrack\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicSegTriggerTrack, b"CLSID_DirectMusicSegTriggerTrack\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicSeqTrack, b"CLSID_DirectMusicSeqTrack\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicSignPostTrack, b"CLSID_DirectMusicSignPostTrack\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicSong, b"CLSID_DirectMusicSong\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicStyle, b"CLSID_DirectMusicStyle\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicStyleTrack, b"CLSID_DirectMusicStyleTrack\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicSynth, b"CLSID_DirectMusicSynth\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicSynthSink, b"CLSID_DirectMusicSynthSink\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicSysExTrack, b"CLSID_DirectMusicSysExTrack\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicTemplate, b"CLSID_DirectMusicTemplate\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicTempoTrack, b"CLSID_DirectMusicTempoTrack\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicTimeSigTrack, b"CLSID_DirectMusicTimeSigTrack\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectMusicWaveTrack, b"CLSID_DirectMusicWaveTrack\0" as *const u8 as *const c_char),
        (&raw const CLSID_DirectSoundWave, b"CLSID_DirectSoundWave\0" as *const u8 as *const c_char),
        (&raw const IID_IDirectMusic, b"IID_IDirectMusic\0" as *const u8 as *const c_char),
        (&raw const IID_IDirectMusic2, b"IID_IDirectMusic2\0" as *const u8 as *const c_char),
        (&raw const IID_IDirectMusic8, b"IID_IDirectMusic8\0" as *const u8 as *const c_char),
        (&raw const IID_IDirectMusicAudioPath, b"IID_IDirectMusicAudioPath\0" as *const u8 as *const c_char),
        (&raw const IID_IDirectMusicBand, b"IID_IDirectMusicBand\0" as *const u8 as *const c_char),
        (&raw const IID_IDirectMusicBuffer, b"IID_IDirectMusicBuffer\0" as *const u8 as *const c_char),
        (&raw const IID_IDirectMusicChordMap, b"IID_IDirectMusicChordMap\0" as *const u8 as *const c_char),
        (&raw const IID_IDirectMusicCollection, b"IID_IDirectMusicCollection\0" as *const u8 as *const c_char),
        (&raw const IID_IDirectMusicComposer, b"IID_IDirectMusicComposer\0" as *const u8 as *const c_char),
        (&raw const IID_IDirectMusicContainer, b"IID_IDirectMusicContainer\0" as *const u8 as *const c_char),
        (&raw const IID_IDirectMusicDownload, b"IID_IDirectMusicDownload\0" as *const u8 as *const c_char),
        (&raw const IID_IDirectMusicDownloadedInstrument, b"IID_IDirectMusicDownloadedInstrument\0" as *const u8 as *const c_char),
        (&raw const IID_IDirectMusicGetLoader, b"IID_IDirectMusicGetLoader\0" as *const u8 as *const c_char),
        (&raw const IID_IDirectMusicGraph, b"IID_IDirectMusicGraph\0" as *const u8 as *const c_char),
        (&raw const IID_IDirectMusicInstrument, b"IID_IDirectMusicInstrument\0" as *const u8 as *const c_char),
        (&raw const IID_IDirectMusicLoader, b"IID_IDirectMusicLoader\0" as *const u8 as *const c_char),
        (&raw const IID_IDirectMusicLoader8, b"IID_IDirectMusicLoader8\0" as *const u8 as *const c_char),
        (&raw const IID_IDirectMusicObject, b"IID_IDirectMusicObject\0" as *const u8 as *const c_char),
        (&raw const IID_IDirectMusicPatternTrack, b"IID_IDirectMusicPatternTrack\0" as *const u8 as *const c_char),
        (&raw const IID_IDirectMusicPerformance, b"IID_IDirectMusicPerformance\0" as *const u8 as *const c_char),
        (&raw const IID_IDirectMusicPerformance2, b"IID_IDirectMusicPerformance2\0" as *const u8 as *const c_char),
        (&raw const IID_IDirectMusicPerformance8, b"IID_IDirectMusicPerformance8\0" as *const u8 as *const c_char),
        (&raw const IID_IDirectMusicPort, b"IID_IDirectMusicPort\0" as *const u8 as *const c_char),
        (&raw const IID_IDirectMusicPortDownload, b"IID_IDirectMusicPortDownload\0" as *const u8 as *const c_char),
        (&raw const IID_IDirectMusicScript, b"IID_IDirectMusicScript\0" as *const u8 as *const c_char),
        (&raw const IID_IDirectMusicSegment, b"IID_IDirectMusicSegment\0" as *const u8 as *const c_char),
        (&raw const IID_IDirectMusicSegment2, b"IID_IDirectMusicSegment2\0" as *const u8 as *const c_char),
        (&raw const IID_IDirectMusicSegment8, b"IID_IDirectMusicSegment8\0" as *const u8 as *const c_char),
        (&raw const IID_IDirectMusicSegmentState, b"IID_IDirectMusicSegmentState\0" as *const u8 as *const c_char),
        (&raw const IID_IDirectMusicSegmentState8, b"IID_IDirectMusicSegmentState8\0" as *const u8 as *const c_char),
        (&raw const IID_IDirectMusicStyle, b"IID_IDirectMusicStyle\0" as *const u8 as *const c_char),
        (&raw const IID_IDirectMusicStyle8, b"IID_IDirectMusicStyle8\0" as *const u8 as *const c_char),
        (&raw const IID_IDirectMusicSynth, b"IID_IDirectMusicSynth\0" as *const u8 as *const c_char),
        (&raw const IID_IDirectMusicSynth8, b"IID_IDirectMusicSynth8\0" as *const u8 as *const c_char),
        (&raw const IID_IDirectMusicSynthSink, b"IID_IDirectMusicSynthSink\0" as *const u8 as *const c_char),
        (&raw const IID_IDirectMusicThru, b"IID_IDirectMusicThru\0" as *const u8 as *const c_char),
        (&raw const IID_IDirectMusicTool, b"IID_IDirectMusicTool\0" as *const u8 as *const c_char),
        (&raw const IID_IDirectMusicTool8, b"IID_IDirectMusicTool8\0" as *const u8 as *const c_char),
        (&raw const IID_IDirectMusicTrack, b"IID_IDirectMusicTrack\0" as *const u8 as *const c_char),
        (&raw const IID_IDirectMusicTrack8, b"IID_IDirectMusicTrack8\0" as *const u8 as *const c_char),
        (&raw const IID_IUnknown, b"IID_IUnknown\0" as *const u8 as *const c_char),
        (&raw const IID_IPersistStream, b"IID_IPersistStream\0" as *const u8 as *const c_char),
        (&raw const IID_IStream, b"IID_IStream\0" as *const u8 as *const c_char),
        (&raw const IID_IClassFactory, b"IID_IClassFactory\0" as *const u8 as *const c_char),
        (&raw const GUID_DirectMusicAllTypes, b"GUID_DirectMusicAllTypes\0" as *const u8 as *const c_char),
        (&raw const GUID_NOTIFICATION_CHORD, b"GUID_NOTIFICATION_CHORD\0" as *const u8 as *const c_char),
        (&raw const GUID_NOTIFICATION_COMMAND, b"GUID_NOTIFICATION_COMMAND\0" as *const u8 as *const c_char),
        (&raw const GUID_NOTIFICATION_MEASUREANDBEAT, b"GUID_NOTIFICATION_MEASUREANDBEAT\0" as *const u8 as *const c_char),
        (&raw const GUID_NOTIFICATION_PERFORMANCE, b"GUID_NOTIFICATION_PERFORMANCE\0" as *const u8 as *const c_char),
        (&raw const GUID_NOTIFICATION_RECOMPOSE, b"GUID_NOTIFICATION_RECOMPOSE\0" as *const u8 as *const c_char),
        (&raw const GUID_NOTIFICATION_SEGMENT, b"GUID_NOTIFICATION_SEGMENT\0" as *const u8 as *const c_char),
        (&raw const GUID_BandParam, b"GUID_BandParam\0" as *const u8 as *const c_char),
        (&raw const GUID_ChordParam, b"GUID_ChordParam\0" as *const u8 as *const c_char),
        (&raw const GUID_CommandParam, b"GUID_CommandParam\0" as *const u8 as *const c_char),
        (&raw const GUID_CommandParam2, b"GUID_CommandParam2\0" as *const u8 as *const c_char),
        (&raw const GUID_CommandParamNext, b"GUID_CommandParamNext\0" as *const u8 as *const c_char),
        (&raw const GUID_IDirectMusicBand, b"GUID_IDirectMusicBand\0" as *const u8 as *const c_char),
        (&raw const GUID_IDirectMusicChordMap, b"GUID_IDirectMusicChordMap\0" as *const u8 as *const c_char),
        (&raw const GUID_IDirectMusicStyle, b"GUID_IDirectMusicStyle\0" as *const u8 as *const c_char),
        (&raw const GUID_MuteParam, b"GUID_MuteParam\0" as *const u8 as *const c_char),
        (&raw const GUID_Play_Marker, b"GUID_Play_Marker\0" as *const u8 as *const c_char),
        (&raw const GUID_RhythmParam, b"GUID_RhythmParam\0" as *const u8 as *const c_char),
        (&raw const GUID_TempoParam, b"GUID_TempoParam\0" as *const u8 as *const c_char),
        (&raw const GUID_TimeSignature, b"GUID_TimeSignature\0" as *const u8 as *const c_char),
        (&raw const GUID_Valid_Start_Time, b"GUID_Valid_Start_Time\0" as *const u8 as *const c_char),
        (&raw const GUID_Clear_All_Bands, b"GUID_Clear_All_Bands\0" as *const u8 as *const c_char),
        (&raw const GUID_ConnectToDLSCollection, b"GUID_ConnectToDLSCollection\0" as *const u8 as *const c_char),
        (&raw const GUID_Disable_Auto_Download, b"GUID_Disable_Auto_Download\0" as *const u8 as *const c_char),
        (&raw const GUID_DisableTempo, b"GUID_DisableTempo\0" as *const u8 as *const c_char),
        (&raw const GUID_DisableTimeSig, b"GUID_DisableTimeSig\0" as *const u8 as *const c_char),
        (&raw const GUID_Download, b"GUID_Download\0" as *const u8 as *const c_char),
        (&raw const GUID_DownloadToAudioPath, b"GUID_DownloadToAudioPath\0" as *const u8 as *const c_char),
        (&raw const GUID_Enable_Auto_Download, b"GUID_Enable_Auto_Download\0" as *const u8 as *const c_char),
        (&raw const GUID_EnableTempo, b"GUID_EnableTempo\0" as *const u8 as *const c_char),
        (&raw const GUID_EnableTimeSig, b"GUID_EnableTimeSig\0" as *const u8 as *const c_char),
        (&raw const GUID_IgnoreBankSelectForGM, b"GUID_IgnoreBankSelectForGM\0" as *const u8 as *const c_char),
        (&raw const GUID_SeedVariations, b"GUID_SeedVariations\0" as *const u8 as *const c_char),
        (&raw const GUID_StandardMIDIFile, b"GUID_StandardMIDIFile\0" as *const u8 as *const c_char),
        (&raw const GUID_Unload, b"GUID_Unload\0" as *const u8 as *const c_char),
        (&raw const GUID_UnloadFromAudioPath, b"GUID_UnloadFromAudioPath\0" as *const u8 as *const c_char),
        (&raw const GUID_Variations, b"GUID_Variations\0" as *const u8 as *const c_char),
        (&raw const GUID_PerfMasterTempo, b"GUID_PerfMasterTempo\0" as *const u8 as *const c_char),
        (&raw const GUID_PerfMasterVolume, b"GUID_PerfMasterVolume\0" as *const u8 as *const c_char),
        (&raw const GUID_PerfMasterGrooveLevel, b"GUID_PerfMasterGrooveLevel\0" as *const u8 as *const c_char),
        (&raw const GUID_PerfAutoDownload, b"GUID_PerfAutoDownload\0" as *const u8 as *const c_char),
        (&raw const GUID_DefaultGMCollection, b"GUID_DefaultGMCollection\0" as *const u8 as *const c_char),
        (&raw const GUID_Synth_Default, b"GUID_Synth_Default\0" as *const u8 as *const c_char),
        (&raw const GUID_Buffer_Reverb, b"GUID_Buffer_Reverb\0" as *const u8 as *const c_char),
        (&raw const GUID_Buffer_EnvReverb, b"GUID_Buffer_EnvReverb\0" as *const u8 as *const c_char),
        (&raw const GUID_Buffer_Stereo, b"GUID_Buffer_Stereo\0" as *const u8 as *const c_char),
        (&raw const GUID_Buffer_3D_Dry, b"GUID_Buffer_3D_Dry\0" as *const u8 as *const c_char),
        (&raw const GUID_Buffer_Mono, b"GUID_Buffer_Mono\0" as *const u8 as *const c_char),
        (&raw const GUID_DMUS_PROP_GM_Hardware, b"GUID_DMUS_PROP_GM_Hardware\0" as *const u8 as *const c_char),
        (&raw const GUID_DMUS_PROP_GS_Capable, b"GUID_DMUS_PROP_GS_Capable\0" as *const u8 as *const c_char),
        (&raw const GUID_DMUS_PROP_GS_Hardware, b"GUID_DMUS_PROP_GS_Hardware\0" as *const u8 as *const c_char),
        (&raw const GUID_DMUS_PROP_DLS1, b"GUID_DMUS_PROP_DLS1\0" as *const u8 as *const c_char),
        (&raw const GUID_DMUS_PROP_DLS2, b"GUID_DMUS_PROP_DLS2\0" as *const u8 as *const c_char),
        (&raw const GUID_DMUS_PROP_Effects, b"GUID_DMUS_PROP_Effects\0" as *const u8 as *const c_char),
        (&raw const GUID_DMUS_PROP_INSTRUMENT2, b"GUID_DMUS_PROP_INSTRUMENT2\0" as *const u8 as *const c_char),
        (&raw const GUID_DMUS_PROP_LegacyCaps, b"GUID_DMUS_PROP_LegacyCaps\0" as *const u8 as *const c_char),
        (&raw const GUID_DMUS_PROP_MemorySize, b"GUID_DMUS_PROP_MemorySize\0" as *const u8 as *const c_char),
        (&raw const GUID_DMUS_PROP_SampleMemorySize, b"GUID_DMUS_PROP_SampleMemorySize\0" as *const u8 as *const c_char),
        (&raw const GUID_DMUS_PROP_SamplePlaybackRate, b"GUID_DMUS_PROP_SamplePlaybackRate\0" as *const u8 as *const c_char),
        (&raw const GUID_DMUS_PROP_SetSynthSink, b"GUID_DMUS_PROP_SetSynthSink\0" as *const u8 as *const c_char),
        (&raw const GUID_DMUS_PROP_SinkUsesDSound, b"GUID_DMUS_PROP_SinkUsesDSound\0" as *const u8 as *const c_char),
        (&raw const GUID_DMUS_PROP_SynthSink_DSOUND, b"GUID_DMUS_PROP_SynthSink_DSOUND\0" as *const u8 as *const c_char),
        (&raw const GUID_DMUS_PROP_SynthSink_WAVE, b"GUID_DMUS_PROP_SynthSink_WAVE\0" as *const u8 as *const c_char),
        (&raw const GUID_DMUS_PROP_Volume, b"GUID_DMUS_PROP_Volume\0" as *const u8 as *const c_char),
        (&raw const GUID_DMUS_PROP_WavesReverb, b"GUID_DMUS_PROP_WavesReverb\0" as *const u8 as *const c_char),
        (&raw const GUID_DMUS_PROP_WriteLatency, b"GUID_DMUS_PROP_WriteLatency\0" as *const u8 as *const c_char),
        (&raw const GUID_DMUS_PROP_WritePeriod, b"GUID_DMUS_PROP_WritePeriod\0" as *const u8 as *const c_char),
        (&raw const GUID_DMUS_PROP_XG_Capable, b"GUID_DMUS_PROP_XG_Capable\0" as *const u8 as *const c_char),
        (&raw const GUID_DMUS_PROP_XG_Hardware, b"GUID_DMUS_PROP_XG_Hardware\0" as *const u8 as *const c_char),
    ];
    if id.is_null() {
        return b"(null)\0" as *const u8 as *const c_char;
    }
    i = 0;
    while (i as usize) < ARRAY_SIZE!(guids) as usize {
        if IsEqualGUID!(id, guids[i as usize].0) != false {
            return guids[i as usize].1;
        }
        i = i.wrapping_add(1);
    }
    return debugstr_guid(id);
}
#[no_mangle]
pub unsafe extern "C" fn dump_DMUS_OBJECTDESC(desc: *mut DMUS_OBJECTDESC) {
    if desc.is_null() || TRACE_ON!(__wine_dbch_dmfile) == 0 {
        return;
    }

    WINE_TRACE_!(__wine_dbch_dmfile,b"DMUS_OBJECTDESC (%p):\0".as_ptr() as *const i8, desc);
    WINE_TRACE_!(__wine_dbch_dmfile,b" - dwSize = %lu\n\0".as_ptr() as *const i8, (*desc).dwSize);

    WINE_TRACE_!(__wine_dbch_dmfile,
        b" - dwValidData = %#08lx ( \0".as_ptr() as *const i8,
        (*desc).dwValidData,
    );
    if ((*desc).dwValidData & DMUS_OBJ_OBJECT) != 0 {
        WINE_TRACE_!(__wine_dbch_dmfile,b"DMUS_OBJ_OBJECT \0".as_ptr() as *const i8);
    }
    if ((*desc).dwValidData & DMUS_OBJ_CLASS) != 0 {
        WINE_TRACE_!(__wine_dbch_dmfile,b"DMUS_OBJ_CLASS \0".as_ptr() as *const i8);
    }
    if ((*desc).dwValidData & DMUS_OBJ_NAME) != 0 {
        WINE_TRACE_!(__wine_dbch_dmfile,b"DMUS_OBJ_NAME \0".as_ptr() as *const i8);
    }
    if ((*desc).dwValidData & DMUS_OBJ_CATEGORY) != 0 {
        WINE_TRACE_!(__wine_dbch_dmfile,b"DMUS_OBJ_CATEGORY \0".as_ptr() as *const i8);
    }
    if ((*desc).dwValidData & DMUS_OBJ_FILENAME) != 0 {
        WINE_TRACE_!(__wine_dbch_dmfile,b"DMUS_OBJ_FILENAME \0".as_ptr() as *const i8);
    }
    if ((*desc).dwValidData & DMUS_OBJ_FULLPATH) != 0 {
        WINE_TRACE_!(__wine_dbch_dmfile,b"DMUS_OBJ_FULLPATH \0".as_ptr() as *const i8);
    }
    if ((*desc).dwValidData & DMUS_OBJ_URL) != 0 {
        WINE_TRACE_!(__wine_dbch_dmfile,b"DMUS_OBJ_URL \0".as_ptr() as *const i8);
    }
    if ((*desc).dwValidData & DMUS_OBJ_VERSION) != 0 {
        WINE_TRACE_!(__wine_dbch_dmfile,b"DMUS_OBJ_VERSION \0".as_ptr() as *const i8);
    }
    if ((*desc).dwValidData & DMUS_OBJ_DATE) != 0 {
        WINE_TRACE_!(__wine_dbch_dmfile,b"DMUS_OBJ_DATE \0".as_ptr() as *const i8);
    }
    if ((*desc).dwValidData & DMUS_OBJ_LOADED) != 0 {
        WINE_TRACE_!(__wine_dbch_dmfile,b"DMUS_OBJ_LOADED \0".as_ptr() as *const i8);
    }
    if ((*desc).dwValidData & DMUS_OBJ_MEMORY) != 0 {
        WINE_TRACE_!(__wine_dbch_dmfile,b"DMUS_OBJ_MEMORY \0".as_ptr() as *const i8);
    }
    if ((*desc).dwValidData & DMUS_OBJ_STREAM) != 0 {
        WINE_TRACE_!(__wine_dbch_dmfile,b"DMUS_OBJ_STREAM \0".as_ptr() as *const i8);
    }
    WINE_TRACE_!(__wine_dbch_dmfile,b")\n\0".as_ptr() as *const i8);

    if ((*desc).dwValidData & DMUS_OBJ_CLASS) != 0 {
        WINE_TRACE_!(__wine_dbch_dmfile,
            b" - guidClass = %s\n\0".as_ptr() as *const i8,
            debugstr_dmguid(core::ptr::addr_of_mut!((*desc).guidClass)),
        );
    }
    if ((*desc).dwValidData & DMUS_OBJ_OBJECT) != 0 {
        WINE_TRACE_!(__wine_dbch_dmfile,
            b" - guidObject = %s\n\0".as_ptr() as *const i8,
            debugstr_guid(core::ptr::addr_of_mut!((*desc).guidObject)),
        );
    }

    if ((*desc).dwValidData & DMUS_OBJ_DATE) != 0 {
        let mut time: SYSTEMTIME = core::mem::zeroed();
        FileTimeToSystemTime(
            core::ptr::addr_of_mut!((*desc).ftDate),
            core::ptr::addr_of_mut!(time),
        );
        WINE_TRACE_!(__wine_dbch_dmfile,
            b" - ftDate = '%04u-%02u-%02u %02u:%02u:%02u'\n\0".as_ptr() as *const i8,
            time.wYear as core::ffi::c_uint,
            time.wMonth as core::ffi::c_uint,
            time.wDay as core::ffi::c_uint,
            time.wHour as core::ffi::c_uint,
            time.wMinute as core::ffi::c_uint,
            time.wSecond as core::ffi::c_uint,
        );
    }
    if ((*desc).dwValidData & DMUS_OBJ_VERSION) != 0 {
        WINE_TRACE_!(__wine_dbch_dmfile,
            b" - vVersion = '%u,%u,%u,%u'\n\0".as_ptr() as *const i8,
            HIWORD!((*desc).vVersion.dwVersionMS) as core::ffi::c_uint,
            LOWORD!((*desc).vVersion.dwVersionMS) as core::ffi::c_uint,
            HIWORD!((*desc).vVersion.dwVersionLS) as core::ffi::c_uint,
            LOWORD!((*desc).vVersion.dwVersionLS) as core::ffi::c_uint,
        );
    }
    if ((*desc).dwValidData & DMUS_OBJ_NAME) != 0 {
        WINE_TRACE_!(__wine_dbch_dmfile,
            b" - wszName = %s\n\0".as_ptr() as *const i8,
            debugstr_w(core::ptr::addr_of_mut!((*desc).wszName) as *mut WCHAR),
        );
    }
    if ((*desc).dwValidData & DMUS_OBJ_CATEGORY) != 0 {
        WINE_TRACE_!(__wine_dbch_dmfile,
            b" - wszCategory = %s\n\0".as_ptr() as *const i8,
            debugstr_w(core::ptr::addr_of_mut!((*desc).wszCategory) as *mut WCHAR),
        );
    }
    if ((*desc).dwValidData & DMUS_OBJ_FILENAME) != 0 {
        WINE_TRACE_!(__wine_dbch_dmfile,
            b" - wszFileName = %s\n\0".as_ptr() as *const i8,
            debugstr_w(core::ptr::addr_of_mut!((*desc).wszFileName) as *mut WCHAR),
        );
    }
    if ((*desc).dwValidData & DMUS_OBJ_MEMORY) != 0 {
        WINE_TRACE_!(__wine_dbch_dmfile,
            b" - llMemLength = 0x%s - pbMemData = %p\n\0".as_ptr() as *const i8,
            wine_dbgstr_longlong((*desc).llMemLength as ULONGLONG),
            (*desc).pbMemData,
        );
    }
    if ((*desc).dwValidData & DMUS_OBJ_STREAM) != 0 {
        WINE_TRACE_!(__wine_dbch_dmfile,
            b" - pStream = %p\n\0".as_ptr() as *const i8,
            (*desc).pStream,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn debugstr_chunk(chunk: *const chunk_entry) -> *const ::core::ffi::c_char {
    let mut type_0: *const ::core::ffi::c_char = b"\0" as *const u8 as *const ::core::ffi::c_char;
    if chunk.is_null() {
        return b"(null)\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if (*chunk).id == FOURCC_RIFF || (*chunk).id == FOURCC_LIST {
        type_0 = wine_dbg_sprintf(
            b"type %s, \0" as *const u8 as *const ::core::ffi::c_char,
            debugstr_fourcc((*chunk).type_ as ::core::ffi::c_uint),
        );
    }
    return wine_dbg_sprintf(
        b"%s chunk, %ssize %lu\0" as *const u8 as *const ::core::ffi::c_char,
        debugstr_fourcc((*chunk).id as ::core::ffi::c_uint),
        type_0,
        (*chunk).size,
    );
}
#[no_mangle]
pub unsafe extern "C" fn stream_read(stream: *mut IStream, data: *mut ::core::ffi::c_void, size: ULONG) -> HRESULT {
    let mut read: ULONG = 0;
    let mut hr: HRESULT;
    hr = IStream_Read(stream, data, size, core::ptr::addr_of_mut!(read));
    if hr < 0 {
        WINE_TRACE_!(__wine_dbch_dmfile,b"IStream_Read failed: %#lx\n\0".as_ptr() as *const i8, hr);
    } else if read == 0 && read < size {
        /* All or nothing: Handle a partial read due to end of stream as an error */
        WINE_TRACE_!(__wine_dbch_dmfile,b"Short read: %lu < %lu\n\0".as_ptr() as *const i8, read, size);
        return E_FAIL;
    }

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn stream_get_chunk(stream: *mut IStream, chunk: *mut chunk_entry) -> HRESULT {
    let zero: LARGE_INTEGER = core::mem::zeroed();
    let mut ck_end: ULONGLONG = 0;
    let mut p_end: ULONGLONG = 0;
    let mut hr: HRESULT;

    hr = IStream_Seek(
        stream,
        zero,
        STREAM_SEEK_CUR,
        core::ptr::addr_of_mut!((*chunk).offset),
    );
    if hr < 0 {
        return hr;
    }
    assert!(((*chunk).offset.QuadPart & 1) == 0);
    if !(*chunk).parent.is_null() {
        p_end = ((*(*chunk).parent).offset.QuadPart as ULONGLONG)
            + (CHUNK_HDR_SIZE as ULONGLONG)
            + ((((*(*chunk).parent).size + 1) & !1)
                as ULONGLONG);
        if ((*chunk).offset.QuadPart as ULONGLONG) == p_end {
            return S_FALSE;
        }
        ck_end = ((*chunk).offset.QuadPart as ULONGLONG) + (CHUNK_HDR_SIZE) as u64;
        if ck_end > p_end {
            WINE_WARN_!(__wine_dbch_dmfile,
                "No space for sub-chunk header in parent chunk: ends at offset %s > %s\n",
                wine_dbgstr_longlong(ck_end),
                wine_dbgstr_longlong(p_end),
            );
            return E_FAIL;
        }
    }

    hr = stream_read(
        stream,
        chunk as *mut core::ffi::c_void,
        (CHUNK_HDR_SIZE) as ULONG,
    );
    if hr != S_OK {
        return hr;
    }
    if !(*chunk).parent.is_null() {
        ck_end += (((*chunk).size + 1) & !1) as ULONGLONG;
        if ck_end > p_end {
            WINE_WARN_!(__wine_dbch_dmfile,
                "No space for sub-chunk data in parent chunk: ends at offset %s > %s\n",
                wine_dbgstr_longlong(ck_end),
                wine_dbgstr_longlong(p_end),
            );
            return E_FAIL;
        }
    }

    if (*chunk).id != FOURCC_LIST && (*chunk).id != FOURCC_RIFF {
        (*chunk).type_ = 0;
    } else {
        hr = stream_read(
            stream,
            core::ptr::addr_of_mut!((*chunk).type_) as *mut core::ffi::c_void,
            core::mem::size_of::<FOURCC>() as ULONG,
        );
        if hr != S_OK {
            return if hr != S_FALSE {
                hr
            } else {
                E_FAIL
            };
        }
    }

    WINE_TRACE_!(__wine_dbch_dmfile,
        "Returning %s\n",
        debugstr_chunk(chunk),
    );

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn stream_skip_chunk(stream: *mut IStream, chunk: *const chunk_entry) -> HRESULT {
    let mut end: LARGE_INTEGER = core::mem::zeroed();

    end.QuadPart = (((*chunk).offset.QuadPart as ULONGLONG)
        .wrapping_add(CHUNK_HDR_SIZE as ULONGLONG)
        .wrapping_add((*chunk).size as ULONGLONG)
        .wrapping_add(1 as ULONGLONG)
        & !(1 as ULONGLONG)) as LONGLONG;

    return IStream_Seek(stream, end, STREAM_SEEK_SET as DWORD, core::ptr::null_mut());
}
#[no_mangle]
pub unsafe extern "C" fn stream_next_chunk(stream: *mut IStream, chunk: *mut chunk_entry) -> HRESULT {
    let mut hr: HRESULT;

    if (*chunk).id != 0 {
        hr = stream_skip_chunk(stream, chunk);
        if hr < 0 {
            return hr;
        }
    }

    return stream_get_chunk(stream, chunk);
}
#[no_mangle]
pub unsafe extern "C" fn stream_chunk_get_array(
    stream: *mut IStream,
    chunk: *const chunk_entry,
    array: *mut *mut core::ffi::c_void,
    count: *mut core::ffi::c_uint,
    elem_size: DWORD,
) -> HRESULT {
    let mut size: DWORD = core::mem::zeroed();
    let mut hr: HRESULT;

    *array = core::ptr::null_mut();
    *count = 0;

    if ((*chunk).size as usize) < core::mem::size_of::<DWORD>() {
        WINE_WARN_!(__wine_dbch_dmfile, "%s: Too short to read element size\n", debugstr_chunk(chunk));
        return E_FAIL;
    }
    hr = stream_read(
        stream,
        core::ptr::addr_of_mut!(size) as *mut core::ffi::c_void,
        core::mem::size_of::<DWORD>() as ULONG,
    );
    if hr < 0 {
        return hr;
    }
    if size != elem_size {
        WINE_WARN_!(__wine_dbch_dmfile,
            "%s: Array element size mismatch: got %lu, expected %lu\n",
            debugstr_chunk(chunk),
            size,
            elem_size
        );
        return DMUS_E_UNSUPPORTED_STREAM;
    }

    *count = (((*chunk).size as usize).wrapping_sub(core::mem::size_of::<DWORD>()))
        .wrapping_div(elem_size as usize) as core::ffi::c_uint;
    size = (*count).wrapping_mul(elem_size);
    *array = malloc(size as usize);
    if (*array).is_null() {
        return E_OUTOFMEMORY;
    }
    hr = stream_read(stream, *array, size as ULONG);
    if hr < 0 {
        free(*array);
        *array = core::ptr::null_mut();
        return hr;
    }

    if ((*chunk).size as usize)
        > (size as usize).wrapping_add(core::mem::size_of::<DWORD>())
    {
        WINE_WARN_!(__wine_dbch_dmfile, "%s: Extraneous data at end of array\n", debugstr_chunk(chunk));
        stream_skip_chunk(stream, chunk);
        return S_FALSE;
    }
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn stream_chunk_get_data(stream: *mut IStream, chunk: *const chunk_entry, data: *mut ::core::ffi::c_void, size: ULONG) -> HRESULT {
    if (*chunk).size != size {
        WINE_WARN_!(__wine_dbch_dmfile, "Chunk %s (size %lu, offset %s) doesn't contains the expected data size %lu\n", debugstr_fourcc((*chunk).id), (*chunk).size, wine_dbgstr_longlong((*chunk).offset.QuadPart), size);
        return E_FAIL;
    }
    return stream_read(stream, data, size);
}
#[no_mangle]
pub unsafe extern "C" fn stream_chunk_get_wstr(
    stream: *mut IStream,
    chunk: *const chunk_entry,
    str: *mut WCHAR,
    size: ULONG,
) -> HRESULT {
    let mut len: ULONG = 0;
    let mut hr: HRESULT = 0;

    hr = IStream_Read(
        stream,
        str as *mut core::ffi::c_void,
        min!((*chunk).size, size),
        core::ptr::addr_of_mut!(len),
    );
    if hr < 0 {
        return hr;
    }

    // Don't assume the string is properly zero terminated. Diverges from the C, which
    // indexes the WCHAR array with `min(len, size - 1)` -- both BYTE counts (every caller
    // passes `sizeof`), so a 64-WCHAR wszName got its terminator up to 127 WCHARs in, inside
    // wszCategory. The terminator goes after the last whole WCHAR read, inside the buffer.
    let room = (size as usize) / core::mem::size_of::<WCHAR>();
    if room != 0 {
        let read = (len as usize) / core::mem::size_of::<WCHAR>();
        *str.add(read.min(room - 1)) = 0;
    }

    if len < (*chunk).size {
        return S_FALSE;
    }
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn stream_get_loader(stream: *mut IStream, ret_loader: *mut *mut IDirectMusicLoader) -> HRESULT {
    let mut getter: *mut IDirectMusicGetLoader = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    hr = IStream_QueryInterface(
        stream,
        core::ptr::addr_of!(IID_IDirectMusicGetLoader),
        core::ptr::addr_of_mut!(getter) as *mut *mut core::ffi::c_void,
    );
    if hr >= 0 {
        hr = IDirectMusicGetLoader_GetLoader(getter, ret_loader);
        IDirectMusicGetLoader_Release(getter);
    }

    if hr < 0 {
        *ret_loader = core::ptr::null_mut();
    }
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn stream_get_object(stream: *mut IStream, desc: *mut DMUS_OBJECTDESC, iid: REFIID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut loader: *mut IDirectMusicLoader = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if { hr = stream_get_loader(stream, core::ptr::addr_of_mut!(loader)); hr } >= 0
    {
        hr = IDirectMusicLoader_GetObject!(loader, desc, iid, ret_iface);
        IDirectMusicLoader_Release(loader);
    }

    if hr < 0 {
        *ret_iface = core::ptr::null_mut();
    }
    return hr;
}

unsafe extern "C" fn impl_from_IDirectMusicObject(iface: *mut IDirectMusicObject) -> *mut dmobject {
    return ((iface as *mut u8).wrapping_sub(core::mem::offset_of!(dmobject, IDirectMusicObject_iface)))
        as *mut dmobject;
}
#[no_mangle]
pub unsafe extern "system" fn dmobj_IDirectMusicObject_QueryInterface(iface: *mut IDirectMusicObject, riid: *const IID, ret_iface: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut This: *mut dmobject = impl_from_IDirectMusicObject(iface);
    return IUnknown_QueryInterface((*This).outer_unk, riid, ret_iface);
}
#[no_mangle]
pub unsafe extern "system" fn dmobj_IDirectMusicObject_AddRef(iface: *mut IDirectMusicObject) -> ULONG {
    let This: *mut dmobject = impl_from_IDirectMusicObject(iface);
    return IUnknown_AddRef((*This).outer_unk);
}

#[no_mangle]
pub unsafe extern "system" fn dmobj_IDirectMusicObject_Release(iface: *mut IDirectMusicObject) -> ULONG {
    let This: *mut dmobject = impl_from_IDirectMusicObject(iface);
    return IUnknown_Release((*This).outer_unk);
}

#[no_mangle]
pub unsafe extern "system" fn dmobj_IDirectMusicObject_GetDescriptor(iface: *mut IDirectMusicObject, desc: *mut DMUS_OBJECTDESC) -> HRESULT {
    let This: *mut dmobject = impl_from_IDirectMusicObject(iface);

    if desc.is_null() {
        return E_POINTER;
    }

    memcpy(desc as *mut core::ffi::c_void, core::ptr::addr_of!((*This).desc) as *const core::ffi::c_void, (*This).desc.dwSize as usize);

    return S_OK;
}
#[no_mangle]
pub unsafe extern "system" fn dmobj_IDirectMusicObject_SetDescriptor(mut iface: *mut IDirectMusicObject, mut desc: *mut DMUS_OBJECTDESC) -> HRESULT {
    let mut This: *mut dmobject = impl_from_IDirectMusicObject(iface);
    let mut ret: HRESULT = S_OK;
    TRACE!("(%p, %p)\n", iface, desc);
    if desc.is_null() {
        return E_POINTER;
    }
    if (*desc).dwValidData & DMUS_OBJ_CLASS as DWORD != 0 {
        (*desc).dwValidData &= !DMUS_OBJ_CLASS as DWORD;
        ret = S_FALSE;
    }
    if (*desc).dwValidData & DMUS_OBJ_OBJECT as DWORD != 0 {
        (*This).desc.guidObject = (*desc).guidObject;
    }
    if (*desc).dwValidData & DMUS_OBJ_NAME as DWORD != 0 {
        lstrcpynW(
            core::ptr::addr_of_mut!((*This).desc.wszName) as LPWSTR,
            core::ptr::addr_of_mut!((*desc).wszName) as *mut WCHAR as LPCWSTR,
            (DMUS_MAX_NAME as i32),
        );
    }
    if (*desc).dwValidData & DMUS_OBJ_CATEGORY as DWORD != 0 {
        lstrcpynW(
            core::ptr::addr_of_mut!((*This).desc.wszCategory) as LPWSTR,
            core::ptr::addr_of_mut!((*desc).wszCategory) as *mut WCHAR as LPCWSTR,
            (DMUS_MAX_CATEGORY as i32),
        );
    }
    if (*desc).dwValidData & DMUS_OBJ_FILENAME as DWORD != 0 {
        lstrcpynW(
            core::ptr::addr_of_mut!((*This).desc.wszFileName) as LPWSTR,
            core::ptr::addr_of_mut!((*desc).wszFileName) as *mut WCHAR as LPCWSTR,
            (DMUS_MAX_FILENAME as i32),
        );
    }
    if (*desc).dwValidData & DMUS_OBJ_VERSION as DWORD != 0 {
        (*This).desc.vVersion = (*desc).vVersion;
    }
    if (*desc).dwValidData & DMUS_OBJ_DATE as DWORD != 0 {
        (*This).desc.ftDate = (*desc).ftDate;
    }
    if (*desc).dwValidData & DMUS_OBJ_MEMORY as DWORD != 0 {
        (*This).desc.llMemLength = (*desc).llMemLength;
        memcpy(
            (*This).desc.pbMemData as *mut core::ffi::c_void,
            (*desc).pbMemData as *const core::ffi::c_void,
            (*desc).llMemLength as usize,
        );
    }
    if (*desc).dwValidData & DMUS_OBJ_STREAM as DWORD != 0 {
        IStream_Clone((*desc).pStream, core::ptr::addr_of_mut!((*This).desc.pStream));
    }
    (*This).desc.dwValidData |= (*desc).dwValidData;
    return ret;
}

unsafe extern "C" fn info_get_name(
    mut stream: *mut IStream,
    mut info: *const chunk_entry,
    mut desc: *mut DMUS_OBJECTDESC,
) {
    let mut chunk: chunk_entry = core::mem::zeroed();
    chunk.parent = info;
    let mut name: [core::ffi::c_char; (DMUS_MAX_NAME as _)] = [0; (DMUS_MAX_NAME as _)];
    let mut len: ULONG = 0;
    let mut hr: HRESULT = E_FAIL;
    while stream_next_chunk(stream, core::ptr::addr_of_mut!(chunk)) == S_OK {
        if chunk.id == mmioFOURCC!('I' as u8, 'N' as u8, 'A' as u8, 'M' as u8) {
            hr = IStream_Read(
                stream,
                core::ptr::addr_of_mut!(name) as *mut core::ffi::c_void,
                min!(
                    chunk.size as usize,
                    core::mem::size_of::<[core::ffi::c_char; (DMUS_MAX_NAME as _)]>(),
                ) as ULONG,
                core::ptr::addr_of_mut!(len),
            );
        }
    }
    if hr >= 0 {
        len = MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            core::ptr::addr_of_mut!(name) as *mut core::ffi::c_char as LPCSTR,
            len as core::ffi::c_int,
            core::ptr::addr_of_mut!((*desc).wszName) as LPWSTR,
            core::mem::size_of::<[WCHAR; 64]>() as core::ffi::c_int,
        ) as ULONG;
        (*desc).wszName[min!(
            len as usize,
            core::mem::size_of::<[WCHAR; 64]>() - 1,
        )] = 0 as WCHAR;
        (*desc).dwValidData |= DMUS_OBJ_NAME as DWORD;
    }
}

unsafe extern "C" fn unfo_get_name(
    mut stream: *mut IStream,
    mut unfo: *const chunk_entry,
    mut desc: *mut DMUS_OBJECTDESC,
    mut inam: BOOL,
) {
    let mut chunk: chunk_entry = chunk_entry {
        id: 0,
        size: 0,
        type_: 0,
        offset: _ULARGE_INTEGER {
            __bindgen_anon_1: _ULARGE_INTEGER__bindgen_ty_1 { LowPart: 0,
                HighPart: 0,
            },
        },
        parent: unfo,
    };
    while stream_next_chunk(stream, &raw mut chunk) == S_OK {
        if chunk.id == DMUS_FOURCC_UNAM_CHUNK
            || inam != 0
                && chunk.id
                    == 'I' as i32 as BYTE as DWORD
                        | ('N' as i32 as BYTE as DWORD) << 8 as ::core::ffi::c_int
                        | ('A' as i32 as BYTE as DWORD) << 16 as ::core::ffi::c_int
                        | ('M' as i32 as BYTE as DWORD) << 24 as ::core::ffi::c_int
        {
            if stream_chunk_get_wstr(
                stream,
                &raw mut chunk,
                &raw mut (*desc).wszName as *mut WCHAR,
                ::core::mem::size_of::<[WCHAR; 64]>() as ULONG,
            ) == S_OK
            {
                (*desc).dwValidData |= DMUS_OBJ_NAME as DWORD;
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn dmobj_parsedescriptor(stream: *mut IStream, riff: *const chunk_entry, desc: *mut DMUS_OBJECTDESC, supported: DWORD) -> HRESULT {
    let mut chunk: chunk_entry = core::mem::zeroed();
    chunk.parent = riff;
    let mut hr: HRESULT = 0;

    (*desc).dwValidData = 0;
    (*desc).dwSize = core::mem::size_of::<DMUS_OBJECTDESC>() as DWORD;

    loop {
        hr = stream_next_chunk(stream, core::ptr::addr_of_mut!(chunk));
        if !(hr == S_OK) {
            break;
        }
        'sw: {
            if chunk.id == DMUS_FOURCC_CATEGORY_CHUNK {
                if (supported & DMUS_OBJ_CATEGORY) != 0
                    && stream_chunk_get_wstr(
                        stream,
                        core::ptr::addr_of_mut!(chunk),
                        core::ptr::addr_of_mut!((*desc).wszCategory) as *mut WCHAR,
                        core::mem::size_of::<[WCHAR; 64]>() as ULONG,
                    ) == S_OK
                {
                    (*desc).dwValidData |= DMUS_OBJ_CATEGORY;
                }
                break 'sw;
            } else if chunk.id == DMUS_FOURCC_DATE_CHUNK {
                if (supported & DMUS_OBJ_DATE) != 0
                    && stream_chunk_get_data(
                        stream,
                        core::ptr::addr_of_mut!(chunk),
                        core::ptr::addr_of_mut!((*desc).ftDate) as *mut ::core::ffi::c_void,
                        core::mem::size_of::<FILETIME>() as ULONG,
                    ) == S_OK
                {
                    (*desc).dwValidData |= DMUS_OBJ_DATE;
                }
                break 'sw;
            } else if chunk.id == DMUS_FOURCC_FILE_CHUNK {
                if (supported & DMUS_OBJ_FILENAME) != 0
                    && stream_chunk_get_wstr(
                        stream,
                        core::ptr::addr_of_mut!(chunk),
                        core::ptr::addr_of_mut!((*desc).wszFileName) as *mut WCHAR,
                        core::mem::size_of::<[WCHAR; 260]>() as ULONG,
                    ) == S_OK
                {
                    (*desc).dwValidData |= DMUS_OBJ_FILENAME;
                }
                break 'sw;
            } else if chunk.id == FOURCC_DLID {
                if (supported & DMUS_OBJ_GUID_DLID) == 0 {
                    break 'sw;
                }
                if (supported & DMUS_OBJ_OBJECT) != 0
                    && stream_chunk_get_data(
                        stream,
                        core::ptr::addr_of_mut!(chunk),
                        core::ptr::addr_of_mut!((*desc).guidObject) as *mut ::core::ffi::c_void,
                        core::mem::size_of::<GUID>() as ULONG,
                    ) == S_OK
                {
                    (*desc).dwValidData |= DMUS_OBJ_OBJECT;
                }
                break 'sw;
            } else if chunk.id == DMUS_FOURCC_GUID_CHUNK {
                if (supported & DMUS_OBJ_GUID_DLID) != 0 {
                    break 'sw;
                }
                if (supported & DMUS_OBJ_OBJECT) != 0
                    && stream_chunk_get_data(
                        stream,
                        core::ptr::addr_of_mut!(chunk),
                        core::ptr::addr_of_mut!((*desc).guidObject) as *mut ::core::ffi::c_void,
                        core::mem::size_of::<GUID>() as ULONG,
                    ) == S_OK
                {
                    (*desc).dwValidData |= DMUS_OBJ_OBJECT;
                }
                break 'sw;
            } else if chunk.id == DMUS_FOURCC_NAME_CHUNK {
                if (supported & DMUS_OBJ_NAME) != 0
                    && stream_chunk_get_wstr(
                        stream,
                        core::ptr::addr_of_mut!(chunk),
                        core::ptr::addr_of_mut!((*desc).wszName) as *mut WCHAR,
                        core::mem::size_of::<[WCHAR; 64]>() as ULONG,
                    ) == S_OK
                {
                    (*desc).dwValidData |= DMUS_OBJ_NAME;
                }
                break 'sw;
            } else if chunk.id == DMUS_FOURCC_VERSION_CHUNK {
                if (supported & DMUS_OBJ_VERSION) != 0
                    && stream_chunk_get_data(
                        stream,
                        core::ptr::addr_of_mut!(chunk),
                        core::ptr::addr_of_mut!((*desc).vVersion) as *mut ::core::ffi::c_void,
                        core::mem::size_of::<DMUS_VERSION>() as ULONG,
                    ) == S_OK
                {
                    (*desc).dwValidData |= DMUS_OBJ_VERSION;
                }
                break 'sw;
            } else if chunk.id == FOURCC_LIST {
                if chunk.type_ == DMUS_FOURCC_UNFO_LIST && (supported & DMUS_OBJ_NAME) != 0 {
                    unfo_get_name(
                        stream,
                        core::ptr::addr_of_mut!(chunk),
                        desc,
                        (supported & DMUS_OBJ_NAME_INAM) as BOOL,
                    );
                } else if chunk.type_ == DMUS_FOURCC_INFO_LIST && (supported & DMUS_OBJ_NAME_INFO) != 0 {
                    info_get_name(stream, core::ptr::addr_of_mut!(chunk), desc);
                }
                break 'sw;
            }
        }
    }

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn dmobj_parsereference(
    stream: *mut IStream,
    list: *const chunk_entry,
    dmobj: *mut *mut IDirectMusicObject,
) -> HRESULT {
    let mut chunk: chunk_entry = core::mem::zeroed();
    chunk.parent = list;
    let mut desc: DMUS_OBJECTDESC = core::mem::zeroed();
    let mut reference: DMUS_IO_REFERENCE = core::mem::zeroed();
    let mut hr: HRESULT;

    hr = stream_next_chunk(stream, core::ptr::addr_of_mut!(chunk));
    if hr < 0 {
        return hr;
    }
    if chunk.id != DMUS_FOURCC_REF_CHUNK {
        return DMUS_E_UNSUPPORTED_STREAM;
    }

    hr = stream_chunk_get_data(
        stream,
        core::ptr::addr_of_mut!(chunk),
        core::ptr::addr_of_mut!(reference) as *mut core::ffi::c_void,
        core::mem::size_of::<DMUS_IO_REFERENCE>() as ULONG,
    );
    if hr < 0 {
        WARN!("Failed to read data of %s\n", debugstr_chunk(core::ptr::addr_of_mut!(chunk)));
        return hr;
    }

    TRACE!(
        "REFERENCE guidClassID %s, dwValidData %#lx\n",
        debugstr_dmguid(core::ptr::addr_of_mut!(reference.guidClassID)),
        reference.dwValidData
    );

    hr = dmobj_parsedescriptor(
        stream,
        list,
        core::ptr::addr_of_mut!(desc),
        reference.dwValidData,
    );
    if hr < 0 {
        return hr;
    }
    desc.guidClass = reference.guidClassID;
    desc.dwValidData |= DMUS_OBJ_CLASS;
    dump_DMUS_OBJECTDESC(core::ptr::addr_of_mut!(desc));

    return stream_get_object(
        stream,
        core::ptr::addr_of_mut!(desc),
        core::ptr::addr_of!(IID_IDirectMusicObject),
        dmobj as *mut *mut core::ffi::c_void,
    );
}

unsafe extern "C" fn impl_from_IPersistStream(mut iface: *mut IPersistStream) -> *mut dmobject {
    return (iface as *mut u8).sub(core::mem::offset_of!(dmobject, IPersistStream_iface)) as *mut dmobject;
}

#[no_mangle]
pub unsafe extern "system" fn dmobj_IPersistStream_QueryInterface(iface: *mut IPersistStream, riid: *const IID, ret_iface: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut This: *mut dmobject = impl_from_IPersistStream(iface);
    return IUnknown_QueryInterface((*This).outer_unk, riid, ret_iface);
}

#[no_mangle]
pub unsafe extern "system" fn dmobj_IPersistStream_AddRef(iface: *mut IPersistStream) -> ULONG {
    let This: *mut dmobject = impl_from_IPersistStream(iface);
    return IUnknown_AddRef((*This).outer_unk);
}

#[no_mangle]
pub unsafe extern "system" fn dmobj_IPersistStream_Release(iface: *mut IPersistStream) -> ULONG {
    let This: *mut dmobject = impl_from_IPersistStream(iface);
    return IUnknown_Release((*This).outer_unk);
}
#[no_mangle]
pub unsafe extern "system" fn dmobj_IPersistStream_GetClassID(iface: *mut IPersistStream, class: *mut CLSID) -> HRESULT {
    let mut This: *mut dmobject = impl_from_IPersistStream(iface);
    WINE_TRACE!("(%p, %p)\n", This, class);
    if class.is_null() {
        return E_POINTER;
    }
    *class = (*This).desc.guidClass as CLSID;
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn unimpl_IPersistStream_GetClassID(iface: *mut IPersistStream, class: *mut CLSID) -> HRESULT {
    // TRACE("(%p, %p): method not implemented\n", iface, class);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn unimpl_IPersistStream_IsDirty(iface: *mut IPersistStream) -> HRESULT {
    // TRACE("(%p): method not implemented, always returning S_FALSE\n", iface);
    S_FALSE
}

#[no_mangle]
pub unsafe extern "system" fn unimpl_IPersistStream_Save(iface: *mut IPersistStream, stream: *mut IStream, clear_dirty: BOOL) -> HRESULT {
    // TRACE("(%p, %p, %d): method not implemented\n", iface, stream, clear_dirty);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn unimpl_IPersistStream_GetSizeMax(iface: *mut IPersistStream, size: *mut ULARGE_INTEGER) -> HRESULT {
    // TRACE("(%p, %p): method not implemented\n", iface, size);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn dmobject_init(dmobj: *mut dmobject, class: *const GUID, outer_unk: *mut IUnknown) {
    (*dmobj).outer_unk = outer_unk;
    (*dmobj).desc.dwSize = core::mem::size_of::<DMUS_OBJECTDESC>() as DWORD;
    (*dmobj).desc.dwValidData = DMUS_OBJ_CLASS as DWORD;
    (*dmobj).desc.guidClass = *class;
}
