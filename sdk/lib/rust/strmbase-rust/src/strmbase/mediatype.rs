use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_42 {
    pub guid: *const GUID,
    pub name: *const ::core::ffi::c_char,
}

static mut strmbase_guids: [C2RustUnnamed_42; 472] = unsafe {
    [
        C2RustUnnamed_42 {
            guid: &raw const GUID_NULL,
            name: b"GUID_NULL\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const AMPROPSETID_Pin,
            name: b"AMPROPSETID_Pin\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CAPTION_FORMAT_ATSC,
            name: b"CAPTION_FORMAT_ATSC\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CAPTION_FORMAT_DIRECTV,
            name: b"CAPTION_FORMAT_DIRECTV\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CAPTION_FORMAT_DVB,
            name: b"CAPTION_FORMAT_DVB\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CAPTION_FORMAT_ECHOSTAR,
            name: b"CAPTION_FORMAT_ECHOSTAR\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_ACMWrapper,
            name: b"CLSID_ACMWrapper\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_AMovie,
            name: b"CLSID_AMovie\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_ATSCNetworkPropertyPage,
            name: b"CLSID_ATSCNetworkPropertyPage\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_ATSCNetworkProvider,
            name: b"CLSID_ATSCNetworkProvider\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_AVICo,
            name: b"CLSID_AVICo\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_AVIDec,
            name: b"CLSID_AVIDec\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_AVIDoc,
            name: b"CLSID_AVIDoc\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_AVIDocWriter,
            name: b"CLSID_AVIDocWriter\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_AVIDraw,
            name: b"CLSID_AVIDraw\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_AVIMIDIRender,
            name: b"CLSID_AVIMIDIRender\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_ActiveMovieCategories,
            name: b"CLSID_ActiveMovieCategories\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_AllocPresenter,
            name: b"CLSID_AllocPresenter\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_AllocPresenterDDXclMode,
            name: b"CLSID_AllocPresenterDDXclMode\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_AnalogVideoDecoderPropertyPage,
            name: b"CLSID_AnalogVideoDecoderPropertyPage\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_AsfMux,
            name: b"CLSID_AsfMux\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_AsyncReader,
            name: b"CLSID_AsyncReader\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_AudioCompressorCategory,
            name: b"CLSID_AudioCompressorCategory\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_AudioFileClip,
            name: b"CLSID_AudioFileClip\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_AudioInputDeviceCategory,
            name: b"CLSID_AudioInputDeviceCategory\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_AudioInputMixerProperties,
            name: b"CLSID_AudioInputMixerProperties\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_AudioProperties,
            name: b"CLSID_AudioProperties\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_AudioRecord,
            name: b"CLSID_AudioRecord\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_AudioRender,
            name: b"CLSID_AudioRender\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_AudioRendererAdvancedProperties,
            name: b"CLSID_AudioRendererAdvancedProperties\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_AudioRendererCategory,
            name: b"CLSID_AudioRendererCategory\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_AviDest,
            name: b"CLSID_AviDest\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_AviMuxProptyPage,
            name: b"CLSID_AviMuxProptyPage\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_AviMuxProptyPage1,
            name: b"CLSID_AviMuxProptyPage1\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_AviReader,
            name: b"CLSID_AviReader\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_AviSplitter,
            name: b"CLSID_AviSplitter\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_CAcmCoClassManager,
            name: b"CLSID_CAcmCoClassManager\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_CCAFilter,
            name: b"CLSID_CCAFilter\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_CDeviceMoniker,
            name: b"CLSID_CDeviceMoniker\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_CIcmCoClassManager,
            name: b"CLSID_CIcmCoClassManager\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_CMidiOutClassManager,
            name: b"CLSID_CMidiOutClassManager\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_CMpegAudioCodec,
            name: b"CLSID_CMpegAudioCodec\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_CMpegVideoCodec,
            name: b"CLSID_CMpegVideoCodec\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_CQzFilterClassManager,
            name: b"CLSID_CQzFilterClassManager\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_CVidCapClassManager,
            name: b"CLSID_CVidCapClassManager\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_CWaveOutClassManager,
            name: b"CLSID_CWaveOutClassManager\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_CWaveinClassManager,
            name: b"CLSID_CWaveinClassManager\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_CameraControlPropertyPage,
            name: b"CLSID_CameraControlPropertyPage\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_CaptionsFilter,
            name: b"CLSID_CaptionsFilter\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_CaptureGraphBuilder,
            name: b"CLSID_CaptureGraphBuilder\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_CaptureGraphBuilder2,
            name: b"CLSID_CaptureGraphBuilder2\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_CaptureProperties,
            name: b"CLSID_CaptureProperties\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_Colour,
            name: b"CLSID_Colour\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_CrossbarFilterPropertyPage,
            name: b"CLSID_CrossbarFilterPropertyPage\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_CutListCacheMemory,
            name: b"CLSID_CutListCacheMemory\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_CutListGraphBuilder,
            name: b"CLSID_CutListGraphBuilder\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_CutListSource,
            name: b"CLSID_CutListSource\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_DShowTVEFilter,
            name: b"CLSID_DShowTVEFilter\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_DSoundRender,
            name: b"CLSID_DSoundRender\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_DVBCNetworkProvider,
            name: b"CLSID_DVBCNetworkProvider\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_DVBSNetworkProvider,
            name: b"CLSID_DVBSNetworkProvider\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_DVBTNetworkProvider,
            name: b"CLSID_DVBTNetworkProvider\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_DVDHWDecodersCategory,
            name: b"CLSID_DVDHWDecodersCategory\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_DVDNavigator,
            name: b"CLSID_DVDNavigator\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_DVDState,
            name: b"CLSID_DVDState\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_DVDecPropertiesPage,
            name: b"CLSID_DVDecPropertiesPage\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_DVEncPropertiesPage,
            name: b"CLSID_DVEncPropertiesPage\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_DVMux,
            name: b"CLSID_DVMux\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_DVMuxPropertyPage,
            name: b"CLSID_DVMuxPropertyPage\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_DVSplitter,
            name: b"CLSID_DVSplitter\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_DVVideoCodec,
            name: b"CLSID_DVVideoCodec\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_DVVideoEnc,
            name: b"CLSID_DVVideoEnc\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_DeviceControlCategory,
            name: b"CLSID_DeviceControlCategory\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_DirectDrawProperties,
            name: b"CLSID_DirectDrawProperties\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_DirectShowPluginControl,
            name: b"CLSID_DirectShowPluginControl\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_Dither,
            name: b"CLSID_Dither\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_DtvCcFilter,
            name: b"CLSID_DtvCcFilter\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_DvdGraphBuilder,
            name: b"CLSID_DvdGraphBuilder\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_EVRPlaybackPipelineOptimizer,
            name: b"CLSID_EVRPlaybackPipelineOptimizer\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_EVRTearlessWindowPresenter9,
            name: b"CLSID_EVRTearlessWindowPresenter9\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_EnhancedVideoRenderer,
            name: b"CLSID_EnhancedVideoRenderer\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_FGControl,
            name: b"CLSID_FGControl\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_FileSource,
            name: b"CLSID_FileSource\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_FileWriter,
            name: b"CLSID_FileWriter\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_FilterGraph,
            name: b"CLSID_FilterGraph\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_FilterGraphNoThread,
            name: b"CLSID_FilterGraphNoThread\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_FilterGraphPrivateThread,
            name: b"CLSID_FilterGraphPrivateThread\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_FilterMapper,
            name: b"CLSID_FilterMapper\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_FilterMapper2,
            name: b"CLSID_FilterMapper2\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_ICodecAPIProxy,
            name: b"CLSID_ICodecAPIProxy\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_IVideoEncoderCodecAPIProxy,
            name: b"CLSID_IVideoEncoderCodecAPIProxy\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_IVideoEncoderProxy,
            name: b"CLSID_IVideoEncoderProxy\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_InfTee,
            name: b"CLSID_InfTee\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_LegacyAmFilterCategory,
            name: b"CLSID_LegacyAmFilterCategory\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_Line21Decoder,
            name: b"CLSID_Line21Decoder\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_Line21Decoder2,
            name: b"CLSID_Line21Decoder2\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_MFVideoMixer9,
            name: b"CLSID_MFVideoMixer9\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_MFVideoPresenter9,
            name: b"CLSID_MFVideoPresenter9\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_MJPGEnc,
            name: b"CLSID_MJPGEnc\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_MMSPLITTER,
            name: b"CLSID_MMSPLITTER\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_MOVReader,
            name: b"CLSID_MOVReader\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_MPEG1Doc,
            name: b"CLSID_MPEG1Doc\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_MPEG1PacketPlayer,
            name: b"CLSID_MPEG1PacketPlayer\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_MPEG1Splitter,
            name: b"CLSID_MPEG1Splitter\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_MPEG2Demultiplexer,
            name: b"CLSID_MPEG2Demultiplexer\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_MPEG2Demultiplexer_NoClock,
            name: b"CLSID_MPEG2Demultiplexer_NoClock\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_MediaEncoderCategory,
            name: b"CLSID_MediaEncoderCategory\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_MediaMultiplexerCategory,
            name: b"CLSID_MediaMultiplexerCategory\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_MediaPropertyBag,
            name: b"CLSID_MediaPropertyBag\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_MemoryAllocator,
            name: b"CLSID_MemoryAllocator\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_MidiRendererCategory,
            name: b"CLSID_MidiRendererCategory\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_MjpegDec,
            name: b"CLSID_MjpegDec\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_ModexProperties,
            name: b"CLSID_ModexProperties\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_ModexRenderer,
            name: b"CLSID_ModexRenderer\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_Mpeg2VideoStreamAnalyzer,
            name: b"CLSID_Mpeg2VideoStreamAnalyzer\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_NetworkProvider,
            name: b"CLSID_NetworkProvider\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_NullRenderer,
            name: b"CLSID_NullRenderer\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_OverlayMixer,
            name: b"CLSID_OverlayMixer\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_PerformanceProperties,
            name: b"CLSID_PerformanceProperties\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_PersistMonikerPID,
            name: b"CLSID_PersistMonikerPID\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_ProtoFilterGraph,
            name: b"CLSID_ProtoFilterGraph\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_QTDec,
            name: b"CLSID_QTDec\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_QualityProperties,
            name: b"CLSID_QualityProperties\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_QuickTimeParser,
            name: b"CLSID_QuickTimeParser\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_SBE2File,
            name: b"CLSID_SBE2File\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_SBE2FileScan,
            name: b"CLSID_SBE2FileScan\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_SBE2MediaTypeProfile,
            name: b"CLSID_SBE2MediaTypeProfile\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_SBE2Sink,
            name: b"CLSID_SBE2Sink\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_SeekingPassThru,
            name: b"CLSID_SeekingPassThru\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_SimpleCutList,
            name: b"CLSID_SimpleCutList\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_SmartTee,
            name: b"CLSID_SmartTee\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_StreamBufferComposeRecording,
            name: b"CLSID_StreamBufferComposeRecording\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_StreamBufferConfig,
            name: b"CLSID_StreamBufferConfig\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_StreamBufferPropertyHandler,
            name: b"CLSID_StreamBufferPropertyHandler\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_StreamBufferRecordingAttributes,
            name: b"CLSID_StreamBufferRecordingAttributes\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_StreamBufferSink,
            name: b"CLSID_StreamBufferSink\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_StreamBufferSource,
            name: b"CLSID_StreamBufferSource\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_StreamBufferThumbnailHandler,
            name: b"CLSID_StreamBufferThumbnailHandler\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_SubtitlesFilter,
            name: b"CLSID_SubtitlesFilter\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_SystemClock,
            name: b"CLSID_SystemClock\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_SystemDeviceEnum,
            name: b"CLSID_SystemDeviceEnum\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_TVAudioFilterPropertyPage,
            name: b"CLSID_TVAudioFilterPropertyPage\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_TVEFilterCCProperties,
            name: b"CLSID_TVEFilterCCProperties\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_TVEFilterStatsProperties,
            name: b"CLSID_TVEFilterStatsProperties\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_TVEFilterTuneProperties,
            name: b"CLSID_TVEFilterTuneProperties\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_TVTunerFilterPropertyPage,
            name: b"CLSID_TVTunerFilterPropertyPage\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_TextRender,
            name: b"CLSID_TextRender\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_TransmitCategory,
            name: b"CLSID_TransmitCategory\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_URLReader,
            name: b"CLSID_URLReader\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_VBISurfaces,
            name: b"CLSID_VBISurfaces\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_VPObject,
            name: b"CLSID_VPObject\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_VPVBIObject,
            name: b"CLSID_VPVBIObject\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_VfwCapture,
            name: b"CLSID_VfwCapture\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_VideoCompressorCategory,
            name: b"CLSID_VideoCompressorCategory\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_VideoFileClip,
            name: b"CLSID_VideoFileClip\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_VideoInputDeviceCategory,
            name: b"CLSID_VideoInputDeviceCategory\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_VideoMixingRenderer,
            name: b"CLSID_VideoMixingRenderer\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_VideoMixingRenderer9,
            name: b"CLSID_VideoMixingRenderer9\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_VideoPortManager,
            name: b"CLSID_VideoPortManager\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_VideoProcAmpPropertyPage,
            name: b"CLSID_VideoProcAmpPropertyPage\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_VideoRenderer,
            name: b"CLSID_VideoRenderer\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_VideoRendererDefault,
            name: b"CLSID_VideoRendererDefault\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_VideoStreamConfigPropertyPage,
            name: b"CLSID_VideoStreamConfigPropertyPage\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_WAVEParser,
            name: b"CLSID_WAVEParser\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_WMAsfReader,
            name: b"CLSID_WMAsfReader\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_WMAsfWriter,
            name: b"CLSID_WMAsfWriter\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_WSTDecoder,
            name: b"CLSID_WSTDecoder\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_WstDecoderPropertyPage,
            name: b"CLSID_WstDecoderPropertyPage\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CODECAPI_ALLSETTINGS,
            name: b"CODECAPI_ALLSETTINGS\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CODECAPI_AUDIO_ENCODER,
            name: b"CODECAPI_AUDIO_ENCODER\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CODECAPI_AVDecMmcssClass,
            name: b"CODECAPI_AVDecMmcssClass\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CODECAPI_CHANGELISTS,
            name: b"CODECAPI_CHANGELISTS\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CODECAPI_CURRENTCHANGELIST,
            name: b"CODECAPI_CURRENTCHANGELIST\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CODECAPI_SETALLDEFAULTS,
            name: b"CODECAPI_SETALLDEFAULTS\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CODECAPI_SUPPORTSEVENTS,
            name: b"CODECAPI_SUPPORTSEVENTS\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CODECAPI_VIDEO_ENCODER,
            name: b"CODECAPI_VIDEO_ENCODER\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const DSATTRIB_CAPTURE_STREAMTIME,
            name: b"DSATTRIB_CAPTURE_STREAMTIME\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const DSATTRIB_CC_CONTAINER_INFO,
            name: b"DSATTRIB_CC_CONTAINER_INFO\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const DSATTRIB_DSHOW_STREAM_DESC,
            name: b"DSATTRIB_DSHOW_STREAM_DESC\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const DSATTRIB_OptionalVideoAttributes,
            name: b"DSATTRIB_OptionalVideoAttributes\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const DSATTRIB_PBDATAG_ATTRIBUTE,
            name: b"DSATTRIB_PBDATAG_ATTRIBUTE\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const DSATTRIB_PicSampleSeq,
            name: b"DSATTRIB_PicSampleSeq\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const DSATTRIB_SAMPLE_LIVE_STREAM_TIME,
            name: b"DSATTRIB_SAMPLE_LIVE_STREAM_TIME\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const DSATTRIB_TRANSPORT_PROPERTIES,
            name: b"DSATTRIB_TRANSPORT_PROPERTIES\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const DSATTRIB_UDCRTag,
            name: b"DSATTRIB_UDCRTag\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const ENCAPIPARAM_BITRATE,
            name: b"ENCAPIPARAM_BITRATE\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const ENCAPIPARAM_BITRATE_MODE,
            name: b"ENCAPIPARAM_BITRATE_MODE\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const ENCAPIPARAM_PEAK_BITRATE,
            name: b"ENCAPIPARAM_PEAK_BITRATE\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const ENCAPIPARAM_SAP_MODE,
            name: b"ENCAPIPARAM_SAP_MODE\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const EVRConfig_AllowBatching,
            name: b"EVRConfig_AllowBatching\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const EVRConfig_AllowDropToBob,
            name: b"EVRConfig_AllowDropToBob\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const EVRConfig_AllowDropToHalfInterlace,
            name: b"EVRConfig_AllowDropToHalfInterlace\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const EVRConfig_AllowDropToThrottle,
            name: b"EVRConfig_AllowDropToThrottle\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const EVRConfig_AllowScaling,
            name: b"EVRConfig_AllowScaling\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const EVRConfig_ForceBatching,
            name: b"EVRConfig_ForceBatching\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const EVRConfig_ForceBob,
            name: b"EVRConfig_ForceBob\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const EVRConfig_ForceHalfInterlace,
            name: b"EVRConfig_ForceHalfInterlace\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const EVRConfig_ForceScaling,
            name: b"EVRConfig_ForceScaling\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const EVRConfig_ForceThrottle,
            name: b"EVRConfig_ForceThrottle\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const FORMAT_525WSS,
            name: b"FORMAT_525WSS\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const FORMAT_AnalogVideo,
            name: b"FORMAT_AnalogVideo\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const FORMAT_CAPTIONED_H264VIDEO,
            name: b"FORMAT_CAPTIONED_H264VIDEO\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const FORMAT_CAPTIONED_MPEG2VIDEO,
            name: b"FORMAT_CAPTIONED_MPEG2VIDEO\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const FORMAT_CC_CONTAINER,
            name: b"FORMAT_CC_CONTAINER\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const FORMAT_DvInfo,
            name: b"FORMAT_DvInfo\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const FORMAT_MPEGStreams,
            name: b"FORMAT_MPEGStreams\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const FORMAT_MPEGVideo,
            name: b"FORMAT_MPEGVideo\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const FORMAT_None,
            name: b"FORMAT_None\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const FORMAT_VideoInfo,
            name: b"FORMAT_VideoInfo\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const FORMAT_VideoInfo2,
            name: b"FORMAT_VideoInfo2\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const FORMAT_WaveFormatEx,
            name: b"FORMAT_WaveFormatEx\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const IID_IAMAudioCutListElement,
            name: b"IID_IAMAudioCutListElement\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const IID_IAMCutListElement,
            name: b"IID_IAMCutListElement\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const IID_IAMDirectSound,
            name: b"IID_IAMDirectSound\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const IID_IAMFileCutListElement,
            name: b"IID_IAMFileCutListElement\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const IID_IAMLine21Decoder,
            name: b"IID_IAMLine21Decoder\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const IID_IAMVideoCutListElement,
            name: b"IID_IAMVideoCutListElement\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const IID_IAMWstDecoder,
            name: b"IID_IAMWstDecoder\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const IID_IBaseVideoMixer,
            name: b"IID_IBaseVideoMixer\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const IID_ICutListGraphBuilder,
            name: b"IID_ICutListGraphBuilder\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const IID_IDirectDrawVideo,
            name: b"IID_IDirectDrawVideo\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const IID_IFileClip,
            name: b"IID_IFileClip\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const IID_IFullScreenVideo,
            name: b"IID_IFullScreenVideo\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const IID_IFullScreenVideoEx,
            name: b"IID_IFullScreenVideoEx\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const IID_IMixerPinConfig,
            name: b"IID_IMixerPinConfig\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const IID_IMixerPinConfig2,
            name: b"IID_IMixerPinConfig2\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const IID_IMpegAudioDecoder,
            name: b"IID_IMpegAudioDecoder\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const IID_IQualProp,
            name: b"IID_IQualProp\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const IID_IStandardCutList,
            name: b"IID_IStandardCutList\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const IID_IVPConfig,
            name: b"IID_IVPConfig\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const IID_IVPControl,
            name: b"IID_IVPControl\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const IID_IVPNotify,
            name: b"IID_IVPNotify\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const IID_IVPNotify2,
            name: b"IID_IVPNotify2\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const IID_IVPObject,
            name: b"IID_IVPObject\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const IID_IVPVBIConfig,
            name: b"IID_IVPVBIConfig\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const IID_IVPVBINotify,
            name: b"IID_IVPVBINotify\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const IID_IVPVBIObject,
            name: b"IID_IVPVBIObject\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const LOOK_DOWNSTREAM_ONLY,
            name: b"LOOK_DOWNSTREAM_ONLY\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const LOOK_UPSTREAM_ONLY,
            name: b"LOOK_UPSTREAM_ONLY\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_420O,
            name: b"MEDIASUBTYPE_420O\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_708_608Data,
            name: b"MEDIASUBTYPE_708_608Data\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_A2B10G10R10,
            name: b"MEDIASUBTYPE_A2B10G10R10\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_A2R10G10B10,
            name: b"MEDIASUBTYPE_A2R10G10B10\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_AI44,
            name: b"MEDIASUBTYPE_AI44\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_AIFF,
            name: b"MEDIASUBTYPE_AIFF\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_ARGB1555,
            name: b"MEDIASUBTYPE_ARGB1555\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_ARGB1555_D3D_DX7_RT,
            name: b"MEDIASUBTYPE_ARGB1555_D3D_DX7_RT\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_ARGB1555_D3D_DX9_RT,
            name: b"MEDIASUBTYPE_ARGB1555_D3D_DX9_RT\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_ARGB32,
            name: b"MEDIASUBTYPE_ARGB32\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_ARGB32_D3D_DX7_RT,
            name: b"MEDIASUBTYPE_ARGB32_D3D_DX7_RT\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_ARGB32_D3D_DX9_RT,
            name: b"MEDIASUBTYPE_ARGB32_D3D_DX9_RT\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_ARGB4444,
            name: b"MEDIASUBTYPE_ARGB4444\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_ARGB4444_D3D_DX7_RT,
            name: b"MEDIASUBTYPE_ARGB4444_D3D_DX7_RT\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_ARGB4444_D3D_DX9_RT,
            name: b"MEDIASUBTYPE_ARGB4444_D3D_DX9_RT\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_AU,
            name: b"MEDIASUBTYPE_AU\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_AYUV,
            name: b"MEDIASUBTYPE_AYUV\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_AnalogVideo_NTSC_M,
            name: b"MEDIASUBTYPE_AnalogVideo_NTSC_M\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_AnalogVideo_PAL_B,
            name: b"MEDIASUBTYPE_AnalogVideo_PAL_B\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_AnalogVideo_PAL_D,
            name: b"MEDIASUBTYPE_AnalogVideo_PAL_D\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_AnalogVideo_PAL_G,
            name: b"MEDIASUBTYPE_AnalogVideo_PAL_G\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_AnalogVideo_PAL_H,
            name: b"MEDIASUBTYPE_AnalogVideo_PAL_H\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_AnalogVideo_PAL_I,
            name: b"MEDIASUBTYPE_AnalogVideo_PAL_I\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_AnalogVideo_PAL_M,
            name: b"MEDIASUBTYPE_AnalogVideo_PAL_M\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_AnalogVideo_PAL_N,
            name: b"MEDIASUBTYPE_AnalogVideo_PAL_N\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_AnalogVideo_PAL_N_COMBO,
            name: b"MEDIASUBTYPE_AnalogVideo_PAL_N_COMBO\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_AnalogVideo_SECAM_B,
            name: b"MEDIASUBTYPE_AnalogVideo_SECAM_B\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_AnalogVideo_SECAM_D,
            name: b"MEDIASUBTYPE_AnalogVideo_SECAM_D\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_AnalogVideo_SECAM_G,
            name: b"MEDIASUBTYPE_AnalogVideo_SECAM_G\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_AnalogVideo_SECAM_H,
            name: b"MEDIASUBTYPE_AnalogVideo_SECAM_H\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_AnalogVideo_SECAM_K,
            name: b"MEDIASUBTYPE_AnalogVideo_SECAM_K\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_AnalogVideo_SECAM_K1,
            name: b"MEDIASUBTYPE_AnalogVideo_SECAM_K1\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_AnalogVideo_SECAM_L,
            name: b"MEDIASUBTYPE_AnalogVideo_SECAM_L\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_Asf,
            name: b"MEDIASUBTYPE_Asf\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_Avi,
            name: b"MEDIASUBTYPE_Avi\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_CC_CONTAINER,
            name: b"MEDIASUBTYPE_CC_CONTAINER\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_CFCC,
            name: b"MEDIASUBTYPE_CFCC\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_CLJR,
            name: b"MEDIASUBTYPE_CLJR\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_CLPL,
            name: b"MEDIASUBTYPE_CLPL\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_CPLA,
            name: b"MEDIASUBTYPE_CPLA\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_DOLBY_AC3_SPDIF,
            name: b"MEDIASUBTYPE_DOLBY_AC3_SPDIF\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_DRM_Audio,
            name: b"MEDIASUBTYPE_DRM_Audio\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_DVB_SUBTITLES,
            name: b"MEDIASUBTYPE_DVB_SUBTITLES\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_DVCS,
            name: b"MEDIASUBTYPE_DVCS\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_DVSD,
            name: b"MEDIASUBTYPE_DVSD\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_DssAudio,
            name: b"MEDIASUBTYPE_DssAudio\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_DssVideo,
            name: b"MEDIASUBTYPE_DssVideo\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_DtvCcData,
            name: b"MEDIASUBTYPE_DtvCcData\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_H264,
            name: b"MEDIASUBTYPE_H264\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_IA44,
            name: b"MEDIASUBTYPE_IA44\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_IEEE_FLOAT,
            name: b"MEDIASUBTYPE_IEEE_FLOAT\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_IF09,
            name: b"MEDIASUBTYPE_IF09\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_IJPG,
            name: b"MEDIASUBTYPE_IJPG\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_IMC1,
            name: b"MEDIASUBTYPE_IMC1\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_IMC2,
            name: b"MEDIASUBTYPE_IMC2\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_IMC3,
            name: b"MEDIASUBTYPE_IMC3\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_IMC4,
            name: b"MEDIASUBTYPE_IMC4\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_ISDB_CAPTIONS,
            name: b"MEDIASUBTYPE_ISDB_CAPTIONS\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_ISDB_SUPERIMPOSE,
            name: b"MEDIASUBTYPE_ISDB_SUPERIMPOSE\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_IYUV,
            name: b"MEDIASUBTYPE_IYUV\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_Line21_BytePair,
            name: b"MEDIASUBTYPE_Line21_BytePair\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_Line21_GOPPacket,
            name: b"MEDIASUBTYPE_Line21_GOPPacket\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_Line21_VBIRawData,
            name: b"MEDIASUBTYPE_Line21_VBIRawData\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_MDVF,
            name: b"MEDIASUBTYPE_MDVF\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_MJPG,
            name: b"MEDIASUBTYPE_MJPG\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_MPEG1Audio,
            name: b"MEDIASUBTYPE_MPEG1Audio\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_MPEG1AudioPayload,
            name: b"MEDIASUBTYPE_MPEG1AudioPayload\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_MPEG1Packet,
            name: b"MEDIASUBTYPE_MPEG1Packet\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_MPEG1Payload,
            name: b"MEDIASUBTYPE_MPEG1Payload\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_MPEG1System,
            name: b"MEDIASUBTYPE_MPEG1System\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_MPEG1Video,
            name: b"MEDIASUBTYPE_MPEG1Video\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_MPEG1VideoCD,
            name: b"MEDIASUBTYPE_MPEG1VideoCD\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_NV11,
            name: b"MEDIASUBTYPE_NV11\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_NV12,
            name: b"MEDIASUBTYPE_NV12\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_NV24,
            name: b"MEDIASUBTYPE_NV24\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_None,
            name: b"MEDIASUBTYPE_None\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_Overlay,
            name: b"MEDIASUBTYPE_Overlay\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_P010,
            name: b"MEDIASUBTYPE_P010\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_P016,
            name: b"MEDIASUBTYPE_P016\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_P208,
            name: b"MEDIASUBTYPE_P208\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_P210,
            name: b"MEDIASUBTYPE_P210\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_P216,
            name: b"MEDIASUBTYPE_P216\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_P408,
            name: b"MEDIASUBTYPE_P408\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_PCM,
            name: b"MEDIASUBTYPE_PCM\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_PCMAudio_Obsolete,
            name: b"MEDIASUBTYPE_PCMAudio_Obsolete\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_Plum,
            name: b"MEDIASUBTYPE_Plum\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_QTJpeg,
            name: b"MEDIASUBTYPE_QTJpeg\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_QTMovie,
            name: b"MEDIASUBTYPE_QTMovie\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_QTRle,
            name: b"MEDIASUBTYPE_QTRle\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_QTRpza,
            name: b"MEDIASUBTYPE_QTRpza\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_QTSmc,
            name: b"MEDIASUBTYPE_QTSmc\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_RAW_SPORT,
            name: b"MEDIASUBTYPE_RAW_SPORT\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_RGB1,
            name: b"MEDIASUBTYPE_RGB1\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_RGB16_D3D_DX7_RT,
            name: b"MEDIASUBTYPE_RGB16_D3D_DX7_RT\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_RGB16_D3D_DX9_RT,
            name: b"MEDIASUBTYPE_RGB16_D3D_DX9_RT\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_RGB24,
            name: b"MEDIASUBTYPE_RGB24\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_RGB32,
            name: b"MEDIASUBTYPE_RGB32\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_RGB32_D3D_DX7_RT,
            name: b"MEDIASUBTYPE_RGB32_D3D_DX7_RT\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_RGB32_D3D_DX9_RT,
            name: b"MEDIASUBTYPE_RGB32_D3D_DX9_RT\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_RGB4,
            name: b"MEDIASUBTYPE_RGB4\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_RGB555,
            name: b"MEDIASUBTYPE_RGB555\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_RGB565,
            name: b"MEDIASUBTYPE_RGB565\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_RGB8,
            name: b"MEDIASUBTYPE_RGB8\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_S340,
            name: b"MEDIASUBTYPE_S340\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_S342,
            name: b"MEDIASUBTYPE_S342\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_SPDIF_TAG_241h,
            name: b"MEDIASUBTYPE_SPDIF_TAG_241h\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_TELETEXT,
            name: b"MEDIASUBTYPE_TELETEXT\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_TVMJ,
            name: b"MEDIASUBTYPE_TVMJ\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_UYVY,
            name: b"MEDIASUBTYPE_UYVY\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_VBI,
            name: b"MEDIASUBTYPE_VBI\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_VPS,
            name: b"MEDIASUBTYPE_VPS\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_VPVBI,
            name: b"MEDIASUBTYPE_VPVBI\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_VPVideo,
            name: b"MEDIASUBTYPE_VPVideo\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_WAKE,
            name: b"MEDIASUBTYPE_WAKE\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_WAVE,
            name: b"MEDIASUBTYPE_WAVE\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_WSS,
            name: b"MEDIASUBTYPE_WSS\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_XDS,
            name: b"MEDIASUBTYPE_XDS\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_Y210,
            name: b"MEDIASUBTYPE_Y210\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_Y211,
            name: b"MEDIASUBTYPE_Y211\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_Y216,
            name: b"MEDIASUBTYPE_Y216\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_Y411,
            name: b"MEDIASUBTYPE_Y411\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_Y41P,
            name: b"MEDIASUBTYPE_Y41P\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_YUY2,
            name: b"MEDIASUBTYPE_YUY2\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_YUYV,
            name: b"MEDIASUBTYPE_YUYV\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_YV12,
            name: b"MEDIASUBTYPE_YV12\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_YVU9,
            name: b"MEDIASUBTYPE_YVU9\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_YVYU,
            name: b"MEDIASUBTYPE_YVYU\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_dv25,
            name: b"MEDIASUBTYPE_dv25\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_dv50,
            name: b"MEDIASUBTYPE_dv50\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_dvh1,
            name: b"MEDIASUBTYPE_dvh1\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_dvhd,
            name: b"MEDIASUBTYPE_dvhd\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_dvsd,
            name: b"MEDIASUBTYPE_dvsd\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_dvsl,
            name: b"MEDIASUBTYPE_dvsl\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIATYPE_AUXLine21Data,
            name: b"MEDIATYPE_AUXLine21Data\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIATYPE_AUXTeletextPage,
            name: b"MEDIATYPE_AUXTeletextPage\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIATYPE_AnalogAudio,
            name: b"MEDIATYPE_AnalogAudio\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIATYPE_AnalogVideo,
            name: b"MEDIATYPE_AnalogVideo\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIATYPE_Audio,
            name: b"MEDIATYPE_Audio\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIATYPE_CC_CONTAINER,
            name: b"MEDIATYPE_CC_CONTAINER\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIATYPE_DTVCCData,
            name: b"MEDIATYPE_DTVCCData\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIATYPE_File,
            name: b"MEDIATYPE_File\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIATYPE_Interleaved,
            name: b"MEDIATYPE_Interleaved\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIATYPE_LMRT,
            name: b"MEDIATYPE_LMRT\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIATYPE_MPEG1SystemStream,
            name: b"MEDIATYPE_MPEG1SystemStream\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIATYPE_MSTVCaption,
            name: b"MEDIATYPE_MSTVCaption\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIATYPE_Midi,
            name: b"MEDIATYPE_Midi\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIATYPE_ScriptCommand,
            name: b"MEDIATYPE_ScriptCommand\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIATYPE_Stream,
            name: b"MEDIATYPE_Stream\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIATYPE_Text,
            name: b"MEDIATYPE_Text\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIATYPE_Timecode,
            name: b"MEDIATYPE_Timecode\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIATYPE_URL_STREAM,
            name: b"MEDIATYPE_URL_STREAM\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIATYPE_VBI,
            name: b"MEDIATYPE_VBI\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIATYPE_Video,
            name: b"MEDIATYPE_Video\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const PIN_CATEGORY_ANALOGVIDEOIN,
            name: b"PIN_CATEGORY_ANALOGVIDEOIN\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const PIN_CATEGORY_CAPTURE,
            name: b"PIN_CATEGORY_CAPTURE\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const PIN_CATEGORY_CC,
            name: b"PIN_CATEGORY_CC\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const PIN_CATEGORY_EDS,
            name: b"PIN_CATEGORY_EDS\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const PIN_CATEGORY_NABTS,
            name: b"PIN_CATEGORY_NABTS\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const PIN_CATEGORY_PREVIEW,
            name: b"PIN_CATEGORY_PREVIEW\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const PIN_CATEGORY_STILL,
            name: b"PIN_CATEGORY_STILL\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const PIN_CATEGORY_TELETEXT,
            name: b"PIN_CATEGORY_TELETEXT\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const PIN_CATEGORY_TIMECODE,
            name: b"PIN_CATEGORY_TIMECODE\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const PIN_CATEGORY_VBI,
            name: b"PIN_CATEGORY_VBI\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const PIN_CATEGORY_VIDEOPORT,
            name: b"PIN_CATEGORY_VIDEOPORT\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const PIN_CATEGORY_VIDEOPORT_VBI,
            name: b"PIN_CATEGORY_VIDEOPORT_VBI\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const TIME_FORMAT_BYTE,
            name: b"TIME_FORMAT_BYTE\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const TIME_FORMAT_FIELD,
            name: b"TIME_FORMAT_FIELD\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const TIME_FORMAT_FRAME,
            name: b"TIME_FORMAT_FRAME\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const TIME_FORMAT_MEDIA_TIME,
            name: b"TIME_FORMAT_MEDIA_TIME\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const TIME_FORMAT_NONE,
            name: b"TIME_FORMAT_NONE\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const TIME_FORMAT_SAMPLE,
            name: b"TIME_FORMAT_SAMPLE\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const UUID_UdriTagTables,
            name: b"UUID_UdriTagTables\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const UUID_WMDRMTagTables,
            name: b"UUID_WMDRMTagTables\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const CLSID_SampleGrabber,
            name: b"CLSID_SampleGrabber\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIATYPE_MPEG2_PACK,
            name: b"MEDIATYPE_MPEG2_PACK\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIATYPE_MPEG2_PES,
            name: b"MEDIATYPE_MPEG2_PES\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_MPEG2_WMDRM_TRANSPORT,
            name: b"MEDIASUBTYPE_MPEG2_WMDRM_TRANSPORT\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_MPEG2_VIDEO,
            name: b"MEDIASUBTYPE_MPEG2_VIDEO\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const FORMAT_MPEG2_VIDEO,
            name: b"FORMAT_MPEG2_VIDEO\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const FORMAT_VIDEOINFO2,
            name: b"FORMAT_VIDEOINFO2\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_MPEG2_PROGRAM,
            name: b"MEDIASUBTYPE_MPEG2_PROGRAM\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_MPEG2_TRANSPORT,
            name: b"MEDIASUBTYPE_MPEG2_TRANSPORT\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_MPEG2_AUDIO,
            name: b"MEDIASUBTYPE_MPEG2_AUDIO\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_DOLBY_AC3,
            name: b"MEDIASUBTYPE_DOLBY_AC3\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_DVD_SUBPICTURE,
            name: b"MEDIASUBTYPE_DVD_SUBPICTURE\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_DVD_LPCM_AUDIO,
            name: b"MEDIASUBTYPE_DVD_LPCM_AUDIO\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIATYPE_DVD_ENCRYPTED_PACK,
            name: b"MEDIATYPE_DVD_ENCRYPTED_PACK\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIATYPE_DVD_NAVIGATION,
            name: b"MEDIATYPE_DVD_NAVIGATION\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_DVD_NAVIGATION_PCI,
            name: b"MEDIASUBTYPE_DVD_NAVIGATION_PCI\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_DVD_NAVIGATION_DSI,
            name: b"MEDIASUBTYPE_DVD_NAVIGATION_DSI\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_DVD_NAVIGATION_PROVIDER,
            name: b"MEDIASUBTYPE_DVD_NAVIGATION_PROVIDER\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const FORMAT_MPEG2Video,
            name: b"FORMAT_MPEG2Video\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const FORMAT_DolbyAC3,
            name: b"FORMAT_DolbyAC3\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const FORMAT_MPEG2Audio,
            name: b"FORMAT_MPEG2Audio\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const FORMAT_DVD_LPCMAudio,
            name: b"FORMAT_DVD_LPCMAudio\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const AM_KSPROPSETID_AC3,
            name: b"AM_KSPROPSETID_AC3\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const AM_KSPROPSETID_DvdSubPic,
            name: b"AM_KSPROPSETID_DvdSubPic\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const AM_KSPROPSETID_CopyProt,
            name: b"AM_KSPROPSETID_CopyProt\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const AM_KSPROPSETID_TSRateChange,
            name: b"AM_KSPROPSETID_TSRateChange\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const AM_KSPROPSETID_MPEG4_MediaType_Attributes,
            name: b"AM_KSPROPSETID_MPEG4_MediaType_Attributes\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const AM_KSCATEGORY_CAPTURE,
            name: b"AM_KSCATEGORY_CAPTURE\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const AM_KSCATEGORY_RENDER,
            name: b"AM_KSCATEGORY_RENDER\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const AM_KSCATEGORY_DATACOMPRESSOR,
            name: b"AM_KSCATEGORY_DATACOMPRESSOR\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const AM_KSCATEGORY_AUDIO,
            name: b"AM_KSCATEGORY_AUDIO\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const AM_KSCATEGORY_VIDEO,
            name: b"AM_KSCATEGORY_VIDEO\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const AM_KSCATEGORY_TVTUNER,
            name: b"AM_KSCATEGORY_TVTUNER\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const AM_KSCATEGORY_CROSSBAR,
            name: b"AM_KSCATEGORY_CROSSBAR\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const AM_KSCATEGORY_TVAUDIO,
            name: b"AM_KSCATEGORY_TVAUDIO\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const AM_KSCATEGORY_VBICODEC,
            name: b"AM_KSCATEGORY_VBICODEC\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const AM_KSCATEGORY_SPLITTER,
            name: b"AM_KSCATEGORY_SPLITTER\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const IID_IKsInterfaceHandler,
            name: b"IID_IKsInterfaceHandler\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const IID_IKsDataTypeHandler,
            name: b"IID_IKsDataTypeHandler\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const IID_IKsPin,
            name: b"IID_IKsPin\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const IID_IKsControl,
            name: b"IID_IKsControl\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const IID_IKsPinFactory,
            name: b"IID_IKsPinFactory\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const AM_INTERFACESETID_Standard,
            name: b"AM_INTERFACESETID_Standard\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIATYPE_MPEG2_SECTIONS,
            name: b"MEDIATYPE_MPEG2_SECTIONS\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_MPEG2_VERSIONED_TABLES,
            name: b"MEDIASUBTYPE_MPEG2_VERSIONED_TABLES\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_ATSC_SI,
            name: b"MEDIASUBTYPE_ATSC_SI\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_DVB_SI,
            name: b"MEDIASUBTYPE_DVB_SI\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_ISDB_SI,
            name: b"MEDIASUBTYPE_ISDB_SI\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_TIF_SI,
            name: b"MEDIASUBTYPE_TIF_SI\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_MPEG2DATA,
            name: b"MEDIASUBTYPE_MPEG2DATA\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_MPEG2_TRANSPORT_STRIDE,
            name: b"MEDIASUBTYPE_MPEG2_TRANSPORT_STRIDE\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_MPEG2_UDCR_TRANSPORT,
            name: b"MEDIASUBTYPE_MPEG2_UDCR_TRANSPORT\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_MPEG2_PBDA_TRANSPORT_RAW,
            name: b"MEDIASUBTYPE_MPEG2_PBDA_TRANSPORT_RAW\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_MPEG2_PBDA_TRANSPORT_PROCESSED,
            name: b"MEDIASUBTYPE_MPEG2_PBDA_TRANSPORT_PROCESSED\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_DTS,
            name: b"MEDIASUBTYPE_DTS\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const MEDIASUBTYPE_SDDS,
            name: b"MEDIASUBTYPE_SDDS\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const AM_KSPROPSETID_DVD_RateChange,
            name: b"AM_KSPROPSETID_DVD_RateChange\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const AM_KSPROPSETID_DvdKaraoke,
            name: b"AM_KSPROPSETID_DvdKaraoke\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const AM_KSPROPSETID_FrameStep,
            name: b"AM_KSPROPSETID_FrameStep\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_42 {
            guid: &raw const AM_KSCATEGORY_VBICODEC_MI,
            name: b"AM_KSCATEGORY_VBICODEC_MI\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ]
};

// WINE_DEFAULT_DEBUG_CHANNEL(quartz) is a debug-channel macro with no Rust declaration to emit here.
// The anonymous `static const struct { const GUID *guid; const char *name; }` table is incomplete in the
// input (no name, no initializer) and is marked as defined by c2rust's file-scope data, so it is not emitted.

unsafe extern "C" fn strmbase_debugstr_guid(guid: *const GUID) -> *const ::core::ffi::c_char {
    let mut i: ::core::ffi::c_uint = 0;
    while (i as usize) < ARRAY_SIZE!(strmbase_guids) as usize {
        if IsEqualGUID!(strmbase_guids[i as usize].guid, guid) != false {
            return wine_dbg_sprintf(
                b"%s\0".as_ptr() as *const ::core::ffi::c_char,
                strmbase_guids[i as usize].name,
            );
        }
        i += 1;
    }

    return debugstr_guid(guid);
}
#[no_mangle]
pub unsafe extern "C" fn strmbase_dump_media_type(mt: *const AM_MEDIA_TYPE) {
    if TRACE_ON!(__wine_dbch_quartz) == 0 || mt.is_null() {
        return;
    }

    if (*mt).bFixedSizeSamples != 0 {
        TRACE!(", fixed size samples");
    }
    if (*mt).bTemporalCompression != 0 {
        TRACE!(", temporal compression");
    }
    if (*mt).lSampleSize != 0 {
        TRACE!(", sample size %ld", (*mt).lSampleSize);
    }
    if !(*mt).pUnk.is_null() {
        TRACE!(", pUnk %p", (*mt).pUnk);
    }

    if (*mt).pbFormat.is_null() {
        return;
    }

    if IsEqualGUID!(
        core::ptr::addr_of!((*mt).formattype),
        core::ptr::addr_of!(FORMAT_WaveFormatEx),
    ) != false
        && (*mt).cbFormat as usize >= core::mem::size_of::<WAVEFORMATEX>() as usize
    {
        let wfx: *mut WAVEFORMATEX = (*mt).pbFormat as *mut WAVEFORMATEX;

        if (*wfx).cbSize != 0 {
            let extra: *const core::ffi::c_uchar =
                wfx.add(1) as *const core::ffi::c_uchar;
            let mut i: core::ffi::c_uint = 0;

            TRACE!("  Extra bytes:");
            i = 0;
            while i < (*wfx).cbSize as core::ffi::c_uint {
                if i % 16 == 0 {
                    TRACE!("\n     ");
                }
                TRACE!(" %02x", *extra.add(i as usize) as core::ffi::c_int);
                i = i.wrapping_add(1);
            }
            TRACE!("\n");
        }
    } else if IsEqualGUID!(
        core::ptr::addr_of!((*mt).formattype),
        core::ptr::addr_of!(FORMAT_VideoInfo),
    ) != false
        && (*mt).cbFormat as usize >= core::mem::size_of::<VIDEOINFOHEADER>() as usize
    {
        let vih: *mut VIDEOINFOHEADER = (*mt).pbFormat as *mut VIDEOINFOHEADER;

        if IsRectEmpty(core::ptr::addr_of_mut!((*vih).rcSource) as LPCRECT) == 0 {
            TRACE!(
                "source %s, ",
                wine_dbgstr_rect(core::ptr::addr_of_mut!((*vih).rcSource))
            );
        }
        if IsRectEmpty(core::ptr::addr_of_mut!((*vih).rcTarget) as LPCRECT) == 0 {
            TRACE!(
                "target %s, ",
                wine_dbgstr_rect(core::ptr::addr_of_mut!((*vih).rcTarget))
            );
        }
        if (*vih).dwBitRate != 0 {
            TRACE!("bitrate %lu, ", (*vih).dwBitRate);
        }
        if (*vih).dwBitErrorRate != 0 {
            TRACE!("error rate %lu, ", (*vih).dwBitErrorRate);
        }
        TRACE!("%s sec/frame, ", debugstr_time((*vih).AvgTimePerFrame));
        TRACE!(
            "size %ldx%ld, %u planes, %u bpp, compression %s, image size %lu",
            (*vih).bmiHeader.biWidth,
            (*vih).bmiHeader.biHeight,
            (*vih).bmiHeader.biPlanes as core::ffi::c_int,
            (*vih).bmiHeader.biBitCount as core::ffi::c_int,
            debugstr_fourcc((*vih).bmiHeader.biCompression as core::ffi::c_uint),
            (*vih).bmiHeader.biSizeImage,
        );
        if (*vih).bmiHeader.biXPelsPerMeter != 0 || (*vih).bmiHeader.biYPelsPerMeter != 0 {
            TRACE!(
                ", resolution %ldx%ld",
                (*vih).bmiHeader.biXPelsPerMeter,
                (*vih).bmiHeader.biYPelsPerMeter
            );
        }
        if (*vih).bmiHeader.biClrUsed != 0 {
            TRACE!(", %lu colours", (*vih).bmiHeader.biClrUsed);
        }
        if (*vih).bmiHeader.biClrImportant != 0 {
            TRACE!(", %lu important colours", (*vih).bmiHeader.biClrImportant);
        }
        TRACE!(".\n");
    } else if IsEqualGUID!(
        core::ptr::addr_of!((*mt).formattype),
        core::ptr::addr_of!(FORMAT_VideoInfo2),
    ) != false
        && (*mt).cbFormat as usize >= core::mem::size_of::<VIDEOINFOHEADER2>() as usize
    {
        let vih_0: *mut VIDEOINFOHEADER2 = (*mt).pbFormat as *mut VIDEOINFOHEADER2;

        if IsRectEmpty(core::ptr::addr_of_mut!((*vih_0).rcSource) as LPCRECT) == 0 {
            TRACE!(
                "source %s, ",
                wine_dbgstr_rect(core::ptr::addr_of_mut!((*vih_0).rcSource))
            );
        }
        if IsRectEmpty(core::ptr::addr_of_mut!((*vih_0).rcTarget) as LPCRECT) == 0 {
            TRACE!(
                "target %s, ",
                wine_dbgstr_rect(core::ptr::addr_of_mut!((*vih_0).rcTarget))
            );
        }
        if (*vih_0).dwBitRate != 0 {
            TRACE!("bitrate %lu, ", (*vih_0).dwBitRate);
        }
        if (*vih_0).dwBitErrorRate != 0 {
            TRACE!("error rate %lu, ", (*vih_0).dwBitErrorRate);
        }
        TRACE!("%s sec/frame, ", debugstr_time((*vih_0).AvgTimePerFrame));
        if (*vih_0).dwInterlaceFlags != 0 {
            TRACE!("interlace flags %#lx, ", (*vih_0).dwInterlaceFlags);
        }
        if (*vih_0).dwCopyProtectFlags != 0 {
            TRACE!("copy-protection flags %#lx, ", (*vih_0).dwCopyProtectFlags);
        }
        TRACE!(
            "aspect ratio %lu/%lu, ",
            (*vih_0).dwPictAspectRatioX,
            (*vih_0).dwPictAspectRatioY,
        );
        if (*vih_0).__bindgen_anon_1.dwControlFlags != 0 {
            TRACE!("control flags %#lx, ", (*vih_0).__bindgen_anon_1.dwControlFlags);
        }
        if (*vih_0).__bindgen_anon_1.dwControlFlags & AMCONTROL_COLORINFO_PRESENT != 0 {
            let colorimetry: *const DXVA_ExtendedFormat =
                core::ptr::addr_of_mut!((*vih_0).__bindgen_anon_1.dwControlFlags)
                    as *const DXVA_ExtendedFormat;
            TRACE!(
                "chroma site %#x, range %#x, matrix %#x, lighting %#x, primaries %#x, transfer function %#x, ",
                (*colorimetry).VideoChromaSubsampling() as core::ffi::c_int,
                (*colorimetry).NominalRange() as core::ffi::c_int,
                (*colorimetry).VideoTransferMatrix() as core::ffi::c_int,
                (*colorimetry).VideoLighting() as core::ffi::c_int,
                (*colorimetry).VideoPrimaries() as core::ffi::c_int,
                (*colorimetry).VideoTransferFunction() as core::ffi::c_int,
            );
        }
        TRACE!(
            "size %ldx%ld, %u planes, %u bpp, compression %s, image size %lu",
            (*vih_0).bmiHeader.biWidth,
            (*vih_0).bmiHeader.biHeight,
            (*vih_0).bmiHeader.biPlanes as core::ffi::c_int,
            (*vih_0).bmiHeader.biBitCount as core::ffi::c_int,
            debugstr_fourcc((*vih_0).bmiHeader.biCompression as core::ffi::c_uint),
            (*vih_0).bmiHeader.biSizeImage,
        );
        if (*vih_0).bmiHeader.biXPelsPerMeter != 0 || (*vih_0).bmiHeader.biYPelsPerMeter != 0 {
            TRACE!(
                ", resolution %ldx%ld",
                (*vih_0).bmiHeader.biXPelsPerMeter,
                (*vih_0).bmiHeader.biYPelsPerMeter
            );
        }
        if (*vih_0).bmiHeader.biClrUsed != 0 {
            TRACE!(", %lu colours", (*vih_0).bmiHeader.biClrUsed);
        }
        if (*vih_0).bmiHeader.biClrImportant != 0 {
            TRACE!(", %lu important colours", (*vih_0).bmiHeader.biClrImportant);
        }
        TRACE!(".\n");
    } else {
        TRACE!("not implemented for this format type.\n");
    }
}
#[no_mangle]
pub unsafe extern "system" fn CopyMediaType(dest: *mut AM_MEDIA_TYPE, src: *const AM_MEDIA_TYPE) -> HRESULT {
    *dest = *src;
    if !(*src).pbFormat.is_null() {
        (*dest).pbFormat = CoTaskMemAlloc((*src).cbFormat as SIZE_T) as *mut BYTE;
        if (*dest).pbFormat.is_null() {
            return E_OUTOFMEMORY;
        }
        memcpy(
            (*dest).pbFormat as *mut core::ffi::c_void,
            (*src).pbFormat as *const core::ffi::c_void,
            (*src).cbFormat as size_t,
        );
    }
    if !(*dest).pUnk.is_null() {
        IUnknown_AddRef((*dest).pUnk);
    }
    return S_OK;
}
#[no_mangle]
pub unsafe extern "system" fn FreeMediaType(pMediaType: *mut AM_MEDIA_TYPE) {
    CoTaskMemFree((*pMediaType).pbFormat as LPVOID);
    (*pMediaType).pbFormat = core::ptr::null_mut();
    if !(*pMediaType).pUnk.is_null() {
        IUnknown_Release((*pMediaType).pUnk);
        (*pMediaType).pUnk = core::ptr::null_mut();
    }
}
#[no_mangle]
pub unsafe extern "system" fn CreateMediaType(pSrc: *const AM_MEDIA_TYPE) -> *mut AM_MEDIA_TYPE {
    let mut pDest: *mut AM_MEDIA_TYPE;

    pDest = CoTaskMemAlloc(core::mem::size_of::<AM_MEDIA_TYPE>() as SIZE_T) as *mut AM_MEDIA_TYPE;
    if pDest.is_null() {
        return core::ptr::null_mut::<AM_MEDIA_TYPE>();
    }

    if (CopyMediaType(pDest, pSrc)) < 0 {
        CoTaskMemFree(pDest as LPVOID);
        return core::ptr::null_mut::<AM_MEDIA_TYPE>();
    }

    return pDest;
}

#[no_mangle]
pub unsafe extern "system" fn DeleteMediaType(pMediaType: *mut AM_MEDIA_TYPE) {
    FreeMediaType(pMediaType);
    CoTaskMemFree(pMediaType as LPVOID);
}
