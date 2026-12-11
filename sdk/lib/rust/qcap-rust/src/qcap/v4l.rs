// v4l.c is the Linux V4L2 unixlib: everything after its includes sits under
// `#ifdef HAVE_LINUX_VIDEODEV2_H`, which no ReactOS build defines, so on every arch the C
// object carries only the GUIDs its `initguid.h` include instantiates. vfwcapture.c's
// `V4L_CALL` is `E_NOTIMPL` under __REACTOS__ for the same reason. The translation is kept,
// under the C's own condition (never true here), rather than compiled against headers
// (<linux/videodev2.h>, unixlib.h) this tree does not have.
#[cfg(any())] // HAVE_LINUX_VIDEODEV2_H
#[allow(unused_imports)]
mod linux_videodev2 {
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
// BIONIC_IOCTL_NO_SIGNEDNESS_OVERLOAD (work-around define, no Rust equivalent needed)
// WIN32_NO_STATUS (define, no Rust equivalent needed)
// WINE_DEFAULT_DEBUG_CHANNEL(quartz)
// WINE_DECLARE_DEBUG_CHANNEL(winediag)

pub type PTR32 = ULONG;

#[repr(C)]
pub struct caps {
    pub pixelformat: __u32,
    pub media_type: AM_MEDIA_TYPE,
    pub video_info: VIDEOINFOHEADER,
    pub config: VIDEO_STREAM_CONFIG_CAPS,
}

#[repr(C)]
pub struct video_capture_device {
    pub current_caps: *const caps,
    pub caps: *mut caps,
    pub caps_count: LONG,
    pub device_format: v4l2_format,
    pub started: BOOL,

    pub image_size: i32,
    pub image_pitch: i32,
    pub image_data: *mut BYTE,

    pub fd: i32,
    pub mmap: i32,
}

pub const TICKSPERSEC: i64 = 10000000;

static mut video_open: unsafe extern "C" fn(*const i8, i32, ...) -> i32 = open;
static mut video_close: unsafe extern "C" fn(i32) -> i32 = close;
static mut video_ioctl: unsafe extern "C" fn(i32, u64, ...) -> i32 = ioctl;
static mut video_read: unsafe extern "C" fn(i32, *mut core::ffi::c_void, usize) -> isize = read;

pub static __wine_unix_call_funcs: [unixlib_entry_t; 14] = [
    v4l_device_create,
    v4l_device_start,
    v4l_device_destroy,
    v4l_device_check_format,
    v4l_device_set_format,
    v4l_device_get_format,
    v4l_device_get_media_type,
    v4l_device_get_caps,
    v4l_device_get_caps_count,
    v4l_device_get_frame_intervals,
    v4l_device_get_prop_range,
    v4l_device_get_prop,
    v4l_device_set_prop,
    v4l_device_read_frame,
];
const _: () = assert!(14 == unix_funcs_count as usize);

#[repr(C)]
pub struct am_media_type32 {
    pub majortype: GUID,
    pub subtype: GUID,
    pub bFixedSizeSamples: BOOL,
    pub bTemporalCompression: BOOL,
    pub lSampleSize: ULONG,
    pub formattype: GUID,
    pub pUnk: PTR32,
    pub cbFormat: ULONG,
    pub pbFormat: PTR32,
}

pub static __wine_unix_call_wow64_funcs: [unixlib_entry_t; 14] = [
    wow64_v4l_device_create,
    v4l_device_start,
    v4l_device_destroy,
    wow64_v4l_device_check_format,
    wow64_v4l_device_set_format,
    wow64_v4l_device_get_format,
    wow64_v4l_device_get_media_type,
    wow64_v4l_device_get_caps,
    wow64_v4l_device_get_caps_count,
    wow64_v4l_device_get_frame_intervals,
    wow64_v4l_device_get_prop_range,
    wow64_v4l_device_get_prop,
    v4l_device_set_prop,
    wow64_v4l_device_read_frame,
];
const _: () = assert!(14 == unix_funcs_count as usize);
} // HAVE_LINUX_VIDEODEV2_H
