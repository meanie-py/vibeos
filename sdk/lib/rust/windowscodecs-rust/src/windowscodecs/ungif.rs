use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static GIF_STAMP: [::core::ffi::c_char; 7] =
    unsafe { ::core::mem::transmute::<[u8; 7], [::core::ffi::c_char; 7]>(*b"GIFVER\0") };


// WINE_DEFAULT_DEBUG_CHANNEL(wincodecs): debug channel declaration, provided by the crate's DPRINT/ERR/WARN macros.

pub const LZ_MAX_CODE: i32 = 4095; /* Biggest code possible in 12 bits. */

pub const LZ_BITS: i32 = 12;

pub const NO_SUCH_CODE: i32 = 4098; /* Impossible code, to signal empty. */

#[repr(C)]
pub struct GifFilePrivateType {
    /* Bits per pixel (Codes uses at least this + 1). */
    pub BitsPerPixel: GifWord,
    /* The CLEAR LZ code. */
    pub ClearCode: GifWord,
    /* The EOF LZ code. */
    pub EOFCode: GifWord,
    /* The next code algorithm can generate. */
    pub RunningCode: GifWord,
    /* The number of bits required to represent RunningCode. */
    pub RunningBits: GifWord,
    /* 1 bigger than max. possible code, in RunningBits bits. */
    pub MaxCode1: GifWord,
    /* The code before the current code. */
    pub LastCode: GifWord,
    /* Current algorithm code. */
    pub CrntCode: GifWord,
    /* For character stack (see below). */
    pub StackPtr: GifWord,
    /* Number of bits in CrntShiftDWord. */
    pub CrntShiftState: GifWord,
    /* For bytes decomposition into codes. */
    pub CrntShiftDWord: u32,
    /* Number of pixels in image. */
    pub PixelCount: u32,
    /* function to read gif input (TVT) */
    pub Read: InputFunc,
    /* Compressed input is buffered here. */
    pub Buf: [GifByteType; 256],
    /* Decoded pixels are stacked here. */
    pub Stack: [GifByteType; LZ_MAX_CODE as usize],
    /* So we can trace the codes. */
    pub Suffix: [GifByteType; (LZ_MAX_CODE + 1) as usize],
    pub Prefix: [GifPrefixType; (LZ_MAX_CODE + 1) as usize],
}

unsafe extern "C" fn BitSize(n: ::core::ffi::c_int) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int;
    i = 1;
    while i <= 8 {
        if (1 << i) >= n {
            break;
        }
        i += 1;
    }
    return i;
}

unsafe extern "C" fn MakeMapObject(
    mut ColorCount: ::core::ffi::c_int,
    mut ColorMap: *const GifColorType,
) -> *mut ColorMapObject {
    let mut Object: *mut ColorMapObject;
    if ColorCount != (1 as ::core::ffi::c_int) << BitSize(ColorCount) {
        return core::ptr::null_mut();
    }

    Object = malloc(core::mem::size_of::<ColorMapObject>() as size_t) as *mut ColorMapObject;
    if Object.is_null() {
        return core::ptr::null_mut();
    }

    (*Object).Colors = calloc(
        (ColorCount as size_t) as _,
        (core::mem::size_of::<GifColorType>() as size_t) as _,
    ) as *mut GifColorType;
    if (*Object).Colors.is_null() {
        free(Object as *mut ::core::ffi::c_void);
        return core::ptr::null_mut();
    }

    (*Object).ColorCount = ColorCount;
    (*Object).BitsPerPixel = BitSize(ColorCount);

    if !ColorMap.is_null() {
        memcpy(
            (*Object).Colors as *mut ::core::ffi::c_void,
            ColorMap as *const ::core::ffi::c_void,
            (ColorCount as size_t).wrapping_mul(core::mem::size_of::<GifColorType>() as size_t),
        );
    }

    return Object;
}

unsafe extern "C" fn FreeMapObject(Object: *mut ColorMapObject) {
    if !Object.is_null() {
        free((*Object).Colors as *mut ::core::ffi::c_void);
        free(Object as *mut ::core::ffi::c_void);
    }
}

unsafe extern "C" fn AddExtensionBlock(
    mut New: *mut Extensions,
    mut Len: ::core::ffi::c_int,
    mut ExtData: *const ::core::ffi::c_uchar,
) -> ::core::ffi::c_int {
    let mut ep: *mut ExtensionBlock = ::core::ptr::null_mut::<ExtensionBlock>();

    (*New).ExtensionBlocks = realloc(
        (*New).ExtensionBlocks as *mut ::core::ffi::c_void,
        (::core::mem::size_of::<ExtensionBlock>() as usize)
            .wrapping_mul(((*New).ExtensionBlockCount + 1) as usize),
    ) as *mut ExtensionBlock;

    if (*New).ExtensionBlocks.is_null() {
        return GIF_ERROR as ::core::ffi::c_int;
    }

    let fresh15 = (*New).ExtensionBlockCount;
    (*New).ExtensionBlockCount = (*New).ExtensionBlockCount + 1;
    ep = (*New).ExtensionBlocks.offset(fresh15 as isize) as *mut ExtensionBlock;

    (*ep).ByteCount = Len + 3 as ::core::ffi::c_int;
    (*ep).Bytes = malloc(
        ((*ep).ByteCount + 3 as ::core::ffi::c_int) as usize,
    ) as *mut ::core::ffi::c_char;
    if (*ep).Bytes.is_null() {
        return GIF_ERROR as ::core::ffi::c_int;
    }

    /* Extension Header */
    *(*ep).Bytes.offset(0 as isize) =
        0x21 as ::core::ffi::c_char;
    *(*ep).Bytes.offset(1 as isize) =
        (*New).Function as ::core::ffi::c_char;
    *(*ep).Bytes.offset(2 as isize) = Len as ::core::ffi::c_char;

    if !ExtData.is_null() {
        memcpy(
            (*ep).Bytes.offset(3 as isize) as *mut ::core::ffi::c_void,
            ExtData as *const ::core::ffi::c_void,
            Len as usize,
        );
        (*ep).Function = (*New).Function;
    }

    return GIF_OK as ::core::ffi::c_int;
}

unsafe extern "C" fn AppendExtensionBlock(
    mut New: *mut Extensions,
    mut Len: ::core::ffi::c_int,
    mut ExtData: *const ::core::ffi::c_uchar,
) -> ::core::ffi::c_int {
    let mut ep: *mut ExtensionBlock = ::core::ptr::null_mut::<ExtensionBlock>();
    if (*New).ExtensionBlocks.is_null() {
        return (GIF_ERROR as i32);
    }
    ep = (*New)
        .ExtensionBlocks
        .offset(((*New).ExtensionBlockCount - 1) as isize)
        as *mut ExtensionBlock;
    (*ep).Bytes = realloc(
        (*ep).Bytes as *mut ::core::ffi::c_void,
        ((*ep).ByteCount + Len + 1) as usize,
    ) as *mut ::core::ffi::c_char;
    if (*ep).Bytes.is_null() {
        return (GIF_ERROR as i32);
    }
    *(*ep).Bytes.offset((*ep).ByteCount as isize) = Len as ::core::ffi::c_char;
    if !ExtData.is_null() {
        memcpy(
            (*ep)
                .Bytes
                .offset((*ep).ByteCount as isize)
                .offset(1 as isize) as *mut ::core::ffi::c_void,
            ExtData as *const ::core::ffi::c_void,
            Len as usize,
        );
    }
    (*ep).ByteCount += Len + 1;
    return (GIF_OK as i32);
}

unsafe extern "C" fn FreeExtension(Extensions: *mut Extensions) {
    let mut ep: *mut ExtensionBlock = core::ptr::null_mut();
    if Extensions.is_null() || (*Extensions).ExtensionBlocks.is_null() {
        return;
    }
    ep = (*Extensions).ExtensionBlocks;
    while ep < (*Extensions).ExtensionBlocks.offset((*Extensions).ExtensionBlockCount as isize) {
        free((*ep).Bytes as *mut core::ffi::c_void);
        ep = ep.offset(1);
    }
    free((*Extensions).ExtensionBlocks as *mut core::ffi::c_void);
    (*Extensions).ExtensionBlocks = core::ptr::null_mut();
}

unsafe extern "C" fn FreeSavedImages(GifFile: *mut GifFileType) {
    let mut sp: *mut SavedImage = core::ptr::null_mut();

    if GifFile.is_null() || (*GifFile).SavedImages.is_null() {
        return;
    }
    sp = (*GifFile).SavedImages;
    while sp < (*GifFile).SavedImages.offset((*GifFile).ImageCount as isize) {
        if !(*sp).ImageDesc.ColorMap.is_null() {
            FreeMapObject((*sp).ImageDesc.ColorMap);
            (*sp).ImageDesc.ColorMap = core::ptr::null_mut();
        }

        free((*sp).RasterBits as *mut core::ffi::c_void);

        if !(*sp).Extensions.ExtensionBlocks.is_null() {
            FreeExtension(core::ptr::addr_of_mut!((*sp).Extensions));
        }
        sp = sp.offset(1);
    }
    free((*GifFile).SavedImages as *mut core::ffi::c_void);
    (*GifFile).SavedImages = core::ptr::null_mut();
}

unsafe extern "C" fn DGifGetScreenDesc(mut GifFile: *mut GifFileType) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut BitsPerPixel: ::core::ffi::c_int = 0;
    let mut SortFlag: ::core::ffi::c_int = 0;
    let mut Buf: [GifByteType; 3 as usize] = [0; 3 as usize];
    if DGifGetWord(GifFile, &raw mut (*GifFile).SWidth) == (GIF_ERROR as i32)
        || DGifGetWord(GifFile, &raw mut (*GifFile).SHeight) == (GIF_ERROR as i32)
    {
        return (GIF_ERROR as i32);
    }
    if (*((*GifFile).Private as *mut GifFilePrivateType))
        .Read
        .unwrap_unchecked()(
        GifFile,
        &raw mut Buf as *mut GifByteType,
        3 as ::core::ffi::c_int,
    ) != 3 as ::core::ffi::c_int
    {
        return (GIF_ERROR as i32);
    }
    (*GifFile).SColorResolution = (((Buf[0 as usize] as ::core::ffi::c_int
        & 0x70)
        + 1
        >> 4)
        + 1) as GifWord;
    SortFlag = ((Buf[0 as usize] as ::core::ffi::c_int
        & 0x08)
        != 0) as ::core::ffi::c_int;
    BitsPerPixel = (Buf[0 as usize] as ::core::ffi::c_int
        & 0x07)
        + 1;
    (*GifFile).SColorTableSize = (1 << BitsPerPixel) as GifWord;
    (*GifFile).SBackGroundColor = Buf[1 as usize] as GifWord;
    (*GifFile).SAspectRatio = Buf[2 as usize] as GifWord;
    if (Buf[0 as usize] as ::core::ffi::c_int & 0x80) != 0
    {
        (*GifFile).SColorMap = MakeMapObject(
            (1 << BitsPerPixel),
            ::core::ptr::null::<GifColorType>(),
        );
        if (*GifFile).SColorMap.is_null() {
            return (GIF_ERROR as i32);
        }
        (*(*GifFile).SColorMap).SortFlag = SortFlag;
        i = 0;
        while i < (*(*GifFile).SColorMap).ColorCount {
            if (*((*GifFile).Private as *mut GifFilePrivateType))
                .Read
                .unwrap_unchecked()(
                GifFile,
                &raw mut Buf as *mut GifByteType,
                3 as ::core::ffi::c_int,
            ) != 3 as ::core::ffi::c_int
            {
                FreeMapObject((*GifFile).SColorMap);
                (*GifFile).SColorMap = ::core::ptr::null_mut::<ColorMapObject>();
                return (GIF_ERROR as i32);
            }
            (*(*(*GifFile).SColorMap).Colors.offset(i as isize)).Red =
                Buf[0 as usize];
            (*(*(*GifFile).SColorMap).Colors.offset(i as isize)).Green =
                Buf[1 as usize];
            (*(*(*GifFile).SColorMap).Colors.offset(i as isize)).Blue =
                Buf[2 as usize];
            i += 1;
        }
    } else {
        (*GifFile).SColorMap = ::core::ptr::null_mut::<ColorMapObject>();
    }
    return (GIF_OK as i32);
}

unsafe extern "C" fn DGifGetRecordType(
    GifFile: *mut GifFileType,
    Type: *mut GifRecordType,
) -> i32 {
    let mut Buf: GifByteType = 0;

    if READ!(GifFile, core::ptr::addr_of_mut!(Buf), 1) != 1 {
        /* Wine-specific behavior: Native accepts broken GIF files that have no
         * terminator, so we match this by treating EOF as a terminator. */
        *Type = TERMINATE_RECORD_TYPE;
        return (GIF_OK as i32);
    }

    match Buf {
        b',' => {
            *Type = IMAGE_DESC_RECORD_TYPE;
        }
        b'!' => {
            *Type = EXTENSION_RECORD_TYPE;
        }
        b';' => {
            *Type = TERMINATE_RECORD_TYPE;
        }
        _ => {
            *Type = UNDEFINED_RECORD_TYPE;
            return (GIF_ERROR as i32);
        }
    }

    return (GIF_OK as i32);
}

unsafe extern "C" fn DGifGetImageDesc(mut GifFile: *mut GifFileType) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut BitsPerPixel: ::core::ffi::c_int = 0;
    let mut SortFlag: ::core::ffi::c_int = 0;
    let mut Buf: [GifByteType; 3] = [0; 3];
    let mut Private: *mut GifFilePrivateType = (*GifFile).Private as *mut GifFilePrivateType;
    let mut sp: *mut SavedImage = ::core::ptr::null_mut::<SavedImage>();
    if DGifGetWord(GifFile, ::core::ptr::addr_of_mut!((*GifFile).Image.Left)) == (GIF_ERROR as i32)
        || DGifGetWord(GifFile, ::core::ptr::addr_of_mut!((*GifFile).Image.Top)) == (GIF_ERROR as i32)
        || DGifGetWord(GifFile, ::core::ptr::addr_of_mut!((*GifFile).Image.Width)) == (GIF_ERROR as i32)
        || DGifGetWord(GifFile, ::core::ptr::addr_of_mut!((*GifFile).Image.Height)) == (GIF_ERROR as i32)
    {
        return (GIF_ERROR as i32);
    }
    if READ!(GifFile, ::core::ptr::addr_of_mut!(Buf) as *mut GifByteType, 1) != 1 {
        return (GIF_ERROR as i32);
    }
    BitsPerPixel = (Buf[0 as usize] as ::core::ffi::c_int & 0x07)
        + 1;
    SortFlag = ((Buf[0 as usize] as ::core::ffi::c_int & 0x20)
        != 0) as ::core::ffi::c_int;
    (*GifFile).Image.Interlace = (Buf[0 as usize] as ::core::ffi::c_int
        & 0x40) as GifWord;
    if Buf[0 as usize] as ::core::ffi::c_int & 0x80 != 0 {
        /* Does this image have local color map? */

        FreeMapObject((*GifFile).Image.ColorMap);

        (*GifFile).Image.ColorMap = MakeMapObject(
            1 << BitsPerPixel,
            ::core::ptr::null::<GifColorType>(),
        );
        if (*GifFile).Image.ColorMap.is_null() {
            return (GIF_ERROR as i32);
        }

        /* Get the image local color map: */
        (*(*GifFile).Image.ColorMap).SortFlag = SortFlag;
        i = 0;
        while i < (*(*GifFile).Image.ColorMap).ColorCount {
            if READ!(GifFile, ::core::ptr::addr_of_mut!(Buf) as *mut GifByteType, 3) != 3 {
                FreeMapObject((*GifFile).Image.ColorMap);
                (*GifFile).Image.ColorMap = ::core::ptr::null_mut::<ColorMapObject>();
                return (GIF_ERROR as i32);
            }
            (*(*(*GifFile).Image.ColorMap).Colors.offset(i as isize)).Red =
                Buf[0 as usize];
            (*(*(*GifFile).Image.ColorMap).Colors.offset(i as isize)).Green =
                Buf[1 as usize];
            (*(*(*GifFile).Image.ColorMap).Colors.offset(i as isize)).Blue =
                Buf[2 as usize];
            i += 1;
        }
    } else if !(*GifFile).Image.ColorMap.is_null() {
        FreeMapObject((*GifFile).Image.ColorMap);
        (*GifFile).Image.ColorMap = ::core::ptr::null_mut::<ColorMapObject>();
    }

    (*GifFile).SavedImages = realloc(
        (*GifFile).SavedImages as *mut ::core::ffi::c_void,
        (::core::mem::size_of::<SavedImage>() as usize)
            .wrapping_mul(((*GifFile).ImageCount + 1) as usize),
    ) as *mut SavedImage;
    if (*GifFile).SavedImages.is_null() {
        return (GIF_ERROR as i32);
    }

    sp = (*GifFile).SavedImages.offset((*GifFile).ImageCount as isize) as *mut SavedImage;
    (*sp).ImageDesc = (*GifFile).Image;
    if !(*GifFile).Image.ColorMap.is_null() {
        (*sp).ImageDesc.ColorMap = MakeMapObject(
            (*(*GifFile).Image.ColorMap).ColorCount,
            (*(*GifFile).Image.ColorMap).Colors,
        );
        if (*sp).ImageDesc.ColorMap.is_null() {
            return (GIF_ERROR as i32);
        }
        (*(*sp).ImageDesc.ColorMap).SortFlag = (*(*GifFile).Image.ColorMap).SortFlag;
    }
    (*sp).RasterBits = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    (*sp).Extensions.ExtensionBlockCount = 0;
    (*sp).Extensions.ExtensionBlocks = ::core::ptr::null_mut::<ExtensionBlock>();

    (*GifFile).ImageCount += 1;

    (*Private).PixelCount =
        ((*GifFile).Image.Width * (*GifFile).Image.Height) as ::core::ffi::c_ulong;

    DGifSetupDecompress(GifFile); /* Reset decompress algorithm parameters. */

    return (GIF_OK as i32);
}

unsafe extern "C" fn DGifGetLine(
    GifFile: *mut GifFileType,
    Line: *mut GifPixelType,
    mut LineLen: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut Dummy: *mut GifByteType = core::ptr::null_mut();
    let Private: *mut GifFilePrivateType = (*GifFile).Private as *mut GifFilePrivateType;

    if LineLen == 0 {
        LineLen = (*GifFile).Image.Width as ::core::ffi::c_int;
    }

    (*Private).PixelCount = (*Private)
        .PixelCount
        .wrapping_sub(LineLen as ::core::ffi::c_ulong);
    if (*Private).PixelCount > 0xffff0000 {
        return (GIF_ERROR as i32);
    }

    if DGifDecompressLine(GifFile, Line, LineLen) == (GIF_OK as i32) {
        if (*Private).PixelCount == 0 {
            /* We probably would not be called any more, so lets clean
             * everything before we return: need to flush out all rest of
             * image until empty block (size 0) detected. We use GetCodeNext. */
            loop {
                if DGifGetCodeNext(GifFile, core::ptr::addr_of_mut!(Dummy)) == (GIF_ERROR as i32) {
                    WARN!("GIF is not properly terminated\n");
                    break;
                }
                if Dummy.is_null() {
                    break;
                }
            }
        }
        return (GIF_OK as i32);
    } else {
        return (GIF_ERROR as i32);
    }
}

unsafe extern "C" fn DGifGetExtension(
    mut GifFile: *mut GifFileType,
    mut ExtCode: *mut ::core::ffi::c_int,
    mut Extension: *mut *mut GifByteType,
) -> ::core::ffi::c_int {
    let mut Buf: GifByteType = 0;
    if READ!(GifFile, core::ptr::addr_of_mut!(Buf), 1) != 1 {
        return (GIF_ERROR as i32);
    }
    *ExtCode = Buf as ::core::ffi::c_int;

    return DGifGetExtensionNext(GifFile, Extension);
}

unsafe extern "C" fn DGifGetExtensionNext(
    GifFile: *mut GifFileType,
    Extension: *mut *mut GifByteType,
) -> ::core::ffi::c_int {
    let mut Buf: GifByteType = 0;
    let Private: *mut GifFilePrivateType = (*GifFile).Private as *mut GifFilePrivateType;

    if READ!(GifFile, core::ptr::addr_of_mut!(Buf), 1) != 1 {
        return (GIF_ERROR as i32);
    }
    if (Buf as ::core::ffi::c_int) > 0 {
        *Extension = core::ptr::addr_of_mut!((*Private).Buf) as *mut GifByteType;
        *(*Extension).offset(0 as isize) = Buf;
        if READ!(
            GifFile,
            (*Extension).offset(1 as isize) as *mut GifByteType,
            Buf as ::core::ffi::c_int,
        ) != Buf as ::core::ffi::c_int
        {
            return (GIF_ERROR as i32);
        }
    } else {
        *Extension = core::ptr::null_mut::<GifByteType>();
    }

    return (GIF_OK as i32);
}

unsafe extern "C" fn DGifGetWord(GifFile: *mut GifFileType, Word: *mut GifWord) -> ::core::ffi::c_int {
    let mut c: [::core::ffi::c_uchar; 2] = [0; 2];

    if READ!(GifFile, c.as_mut_ptr() as *mut GifByteType, 2) != 2 {
        return (GIF_ERROR as i32);
    }

    *Word = (((c[1 as usize] as ::core::ffi::c_uint) << 8)
        .wrapping_add(c[0 as usize] as ::core::ffi::c_uint)) as GifWord;
    return (GIF_OK as i32);
}

unsafe extern "C" fn DGifGetCodeNext(
    mut GifFile: *mut GifFileType,
    mut CodeBlock: *mut *mut GifByteType,
) -> ::core::ffi::c_int {
    let mut Buf: GifByteType = 0;
    let mut Private: *mut GifFilePrivateType = (*GifFile).Private as *mut GifFilePrivateType;
    if READ!(GifFile, core::ptr::addr_of_mut!(Buf), 1) != 1 {
        return (GIF_ERROR as i32);
    }
    if Buf as ::core::ffi::c_int > 0 {
        *CodeBlock = core::ptr::addr_of_mut!((*Private).Buf) as *mut GifByteType;
        *(*CodeBlock).offset(0 as isize) = Buf;
        if READ!(
            GifFile,
            (*CodeBlock).offset(1 as isize) as *mut GifByteType,
            Buf as ::core::ffi::c_int,
        ) != Buf as ::core::ffi::c_int
        {
            return (GIF_ERROR as i32);
        }
    } else {
        *CodeBlock = core::ptr::null_mut::<GifByteType>();
        (*Private).Buf[0 as usize] = 0 as GifByteType;
        (*Private).PixelCount = 0 as ::core::ffi::c_ulong;
    }
    return (GIF_OK as i32);
}

unsafe extern "C" fn DGifSetupDecompress(GifFile: *mut GifFileType) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut BitsPerPixel: ::core::ffi::c_int = 0;
    let mut CodeSize: GifByteType = 0;
    let mut Prefix: *mut GifPrefixType = core::ptr::null_mut();
    let mut Private: *mut GifFilePrivateType = (*GifFile).Private as *mut GifFilePrivateType;

    READ!(GifFile, &raw mut CodeSize, 1);
    BitsPerPixel = CodeSize as ::core::ffi::c_int;

    (*Private).Buf[0 as usize] = 0 as GifByteType;
    (*Private).BitsPerPixel = BitsPerPixel as GifWord;
    (*Private).ClearCode = ((1 as ::core::ffi::c_int) << BitsPerPixel) as GifWord;
    (*Private).EOFCode =
        ((*Private).ClearCode as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as GifWord;
    (*Private).RunningCode =
        ((*Private).EOFCode as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as GifWord;
    (*Private).RunningBits =
        (BitsPerPixel + 1 as ::core::ffi::c_int) as GifWord;
    (*Private).MaxCode1 =
        ((1 as ::core::ffi::c_int) << (*Private).RunningBits) as GifWord;
    (*Private).StackPtr = 0 as GifWord;
    (*Private).LastCode = NO_SUCH_CODE as GifWord;
    (*Private).CrntShiftState = 0 as GifWord;
    (*Private).CrntShiftDWord = 0 as ::core::ffi::c_ulong;

    Prefix = &raw mut (*Private).Prefix as *mut GifPrefixType;
    i = 0 as ::core::ffi::c_int;
    while i <= LZ_MAX_CODE as ::core::ffi::c_int {
        *Prefix.offset(i as isize) = NO_SUCH_CODE as GifPrefixType;
        i += 1;
    }

    return GIF_OK as ::core::ffi::c_int;
}

unsafe extern "C" fn DGifDecompressLine(
    mut GifFile: *mut GifFileType,
    mut Line: *mut GifPixelType,
    mut LineLen: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut CrntCode: ::core::ffi::c_int = 0;
    let mut EOFCode: ::core::ffi::c_int = 0;
    let mut ClearCode: ::core::ffi::c_int = 0;
    let mut CrntPrefix: ::core::ffi::c_int = 0;
    let mut LastCode: ::core::ffi::c_int = 0;
    let mut StackPtr: ::core::ffi::c_int = 0;
    let mut Stack: *mut GifByteType = ::core::ptr::null_mut::<GifByteType>();
    let mut Suffix: *mut GifByteType = ::core::ptr::null_mut::<GifByteType>();
    let mut Prefix: *mut GifPrefixType = ::core::ptr::null_mut::<GifPrefixType>();
    let mut Private: *mut GifFilePrivateType = (*GifFile).Private as *mut GifFilePrivateType;
    StackPtr = (*Private).StackPtr as ::core::ffi::c_int;
    Prefix = &raw mut (*Private).Prefix as *mut GifPrefixType;
    Suffix = &raw mut (*Private).Suffix as *mut GifByteType;
    Stack = &raw mut (*Private).Stack as *mut GifByteType;
    EOFCode = (*Private).EOFCode as ::core::ffi::c_int;
    ClearCode = (*Private).ClearCode as ::core::ffi::c_int;
    LastCode = (*Private).LastCode as ::core::ffi::c_int;
    if StackPtr != 0 {
        while StackPtr != 0 && i < LineLen {
            StackPtr -= 1;
            let fresh16 = i;
            i = i + 1;
            *Line.offset(fresh16 as isize) = *Stack.offset(StackPtr as isize) as GifPixelType;
        }
    }
    while i < LineLen {
        if DGifDecompressInput(GifFile, &raw mut CrntCode) == (GIF_ERROR as i32) {
            return (GIF_ERROR as i32);
        }
        if CrntCode == EOFCode {
            if i != LineLen - 1
                || (*Private).PixelCount != 0 as ::core::ffi::c_ulong
            {
                return (GIF_ERROR as i32);
            }
            i += 1;
        } else if CrntCode == ClearCode {
            j = 0;
            while j <= LZ_MAX_CODE {
                *Prefix.offset(j as isize) = NO_SUCH_CODE as GifPrefixType;
                j += 1;
            }
            (*Private).RunningCode =
                ((*Private).EOFCode as ::core::ffi::c_int + 1) as GifWord;
            (*Private).RunningBits = ((*Private).BitsPerPixel as ::core::ffi::c_int
                + 1) as GifWord;
            (*Private).MaxCode1 =
                ((1 as ::core::ffi::c_int) << (*Private).RunningBits) as GifWord;
            (*Private).LastCode = NO_SUCH_CODE as GifWord;
            LastCode = (*Private).LastCode as ::core::ffi::c_int;
        } else {
            if CrntCode < ClearCode {
                let fresh17 = i;
                i = i + 1;
                *Line.offset(fresh17 as isize) = CrntCode as GifPixelType;
            } else {
                if *Prefix.offset(CrntCode as isize) == NO_SUCH_CODE as GifPrefixType {
                    if CrntCode
                        == (*Private).RunningCode as ::core::ffi::c_int - 2
                    {
                        CrntPrefix = LastCode;
                        let fresh18 = StackPtr;
                        StackPtr = StackPtr + 1;
                        *Stack.offset(fresh18 as isize) =
                            DGifGetPrefixChar(Prefix, LastCode, ClearCode) as GifByteType;
                        *Suffix.offset(
                            ((*Private).RunningCode as ::core::ffi::c_int
                                - 2) as isize,
                        ) = *Stack.offset(fresh18 as isize);
                    } else {
                        return (GIF_ERROR as i32);
                    }
                } else {
                    CrntPrefix = CrntCode;
                }
                j = 0;
                loop {
                    let fresh20 = j;
                    j = j + 1;
                    if !(fresh20 <= LZ_MAX_CODE
                        && CrntPrefix > ClearCode
                        && CrntPrefix <= LZ_MAX_CODE)
                    {
                        break;
                    }
                    let fresh21 = StackPtr;
                    StackPtr = StackPtr + 1;
                    *Stack.offset(fresh21 as isize) = *Suffix.offset(CrntPrefix as isize);
                    CrntPrefix = *Prefix.offset(CrntPrefix as isize) as ::core::ffi::c_int;
                }
                if j >= LZ_MAX_CODE || CrntPrefix > LZ_MAX_CODE {
                    return (GIF_ERROR as i32);
                }
                let fresh22 = StackPtr;
                StackPtr = StackPtr + 1;
                *Stack.offset(fresh22 as isize) = CrntPrefix as GifByteType;
                while StackPtr != 0 && i < LineLen {
                    StackPtr -= 1;
                    let fresh23 = i;
                    i = i + 1;
                    *Line.offset(fresh23 as isize) =
                        *Stack.offset(StackPtr as isize) as GifPixelType;
                }
            }
            if LastCode != NO_SUCH_CODE {
                *Prefix.offset(
                    ((*Private).RunningCode as ::core::ffi::c_int - 2)
                        as isize,
                ) = LastCode as GifPrefixType;
                if CrntCode
                    == (*Private).RunningCode as ::core::ffi::c_int - 2
                {
                    *Suffix.offset(
                        ((*Private).RunningCode as ::core::ffi::c_int
                            - 2) as isize,
                    ) = DGifGetPrefixChar(Prefix, LastCode, ClearCode) as GifByteType;
                } else {
                    *Suffix.offset(
                        ((*Private).RunningCode as ::core::ffi::c_int
                            - 2) as isize,
                    ) = DGifGetPrefixChar(Prefix, CrntCode, ClearCode) as GifByteType;
                }
            }
            LastCode = CrntCode;
        }
    }
    (*Private).LastCode = LastCode as GifWord;
    (*Private).StackPtr = StackPtr as GifWord;
    return (GIF_OK as i32);
}

unsafe extern "C" fn DGifGetPrefixChar(
    mut Prefix: *const GifPrefixType,
    mut Code: ::core::ffi::c_int,
    mut ClearCode: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    while Code > ClearCode && {
        let fresh24 = i;
        i = i + 1;
        fresh24 <= LZ_MAX_CODE
    } {
        Code = *Prefix.offset(Code as isize) as ::core::ffi::c_int;
    }
    return Code;
}

unsafe extern "C" fn DGifDecompressInput(
    GifFile: *mut GifFileType,
    Code: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let Private: *mut GifFilePrivateType = (*GifFile).Private as *mut GifFilePrivateType;

    let mut NextByte: GifByteType = 0;
    static CodeMasks: [::core::ffi::c_ushort; 13] = [
        0x0000, 0x0001, 0x0003, 0x0007,
        0x000f, 0x001f, 0x003f, 0x007f,
        0x00ff, 0x01ff, 0x03ff, 0x07ff,
        0x0fff,
    ];
    /* The image can't contain more than LZ_BITS per code. */
    if (*Private).RunningBits > LZ_BITS {
        return (GIF_ERROR as i32);
    }

    while (*Private).CrntShiftState < (*Private).RunningBits {
        /* Needs to get more bytes from input stream for next code: */
        if DGifBufferedInput(
            GifFile,
            core::ptr::addr_of_mut!((*Private).Buf) as *mut GifByteType,
            core::ptr::addr_of_mut!(NextByte),
        ) == (GIF_ERROR as i32)
        {
            return (GIF_ERROR as i32);
        }
        (*Private).CrntShiftDWord |=
            ((NextByte as ::core::ffi::c_ulong) << (*Private).CrntShiftState);
        (*Private).CrntShiftState += 8;
    }
    *Code = ((*Private).CrntShiftDWord
        & CodeMasks[(*Private).RunningBits as usize] as ::core::ffi::c_ulong)
        as ::core::ffi::c_int;

    (*Private).CrntShiftDWord >>= (*Private).RunningBits;
    (*Private).CrntShiftState -= (*Private).RunningBits;

    /* If code cannot fit into RunningBits bits, must raise its size. Note
     * however that codes above 4095 are used for special signaling.
     * If we're using LZ_BITS bits already and we're at the max code, just
     * keep using the table as it is, don't increment Private->RunningCode.
     */
    if (*Private).RunningCode < LZ_MAX_CODE + 2
        && {
            (*Private).RunningCode += 1;
            (*Private).RunningCode > (*Private).MaxCode1
        }
        && (*Private).RunningBits < LZ_BITS
    {
        (*Private).MaxCode1 <<= 1;
        (*Private).RunningBits += 1;
    }
    return (GIF_OK as i32);
}

unsafe extern "C" fn DGifBufferedInput(
    mut GifFile: *mut GifFileType,
    mut Buf: *mut GifByteType,
    mut NextByte: *mut GifByteType,
) -> ::core::ffi::c_int {
    if *Buf.offset(0 as isize) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        /* Needs to read the next buffer - this one is empty: */
        if (*((*GifFile).Private as *mut GifFilePrivateType))
            .Read
            .unwrap_unchecked()(
            GifFile,
            Buf,
            1 as ::core::ffi::c_int,
        ) != 1 as ::core::ffi::c_int
        {
            return (GIF_ERROR as i32);
        }
        /* There shouldn't be any empty data blocks here as the LZW spec
         * says the LZW termination code should come first.  Therefore we
         * shouldn't be inside this routine at that point.
         */
        if *Buf.offset(0 as isize) as ::core::ffi::c_int
            == 0 as ::core::ffi::c_int
        {
            return (GIF_ERROR as i32);
        }
        if (*((*GifFile).Private as *mut GifFilePrivateType))
            .Read
            .unwrap_unchecked()(
            GifFile,
            Buf.offset(1 as isize) as *mut GifByteType,
            *Buf.offset(0 as isize) as ::core::ffi::c_int,
        ) != *Buf.offset(0 as isize) as ::core::ffi::c_int
        {
            return (GIF_ERROR as i32);
        }
        *NextByte = *Buf.offset(1 as isize);
        /* We use now the second place as last char read! */
        *Buf.offset(1 as isize) = 2 as GifByteType;
        let ref mut fresh25 = *Buf.offset(0 as isize);
        *fresh25 = (*fresh25).wrapping_sub(1);
    } else {
        let ref mut fresh26 = *Buf.offset(1 as isize);
        let fresh27 = *fresh26;
        *fresh26 = (*fresh26).wrapping_add(1);
        *NextByte = *Buf.offset(fresh27 as isize);
        let ref mut fresh28 = *Buf.offset(0 as isize);
        *fresh28 = (*fresh28).wrapping_sub(1);
    }

    return (GIF_OK as i32);
}
#[no_mangle]
pub unsafe extern "C" fn DGifSlurp(mut GifFile: *mut GifFileType) -> ::core::ffi::c_int {
    let mut ImageSize: ::core::ffi::c_int = 0;
    let mut RecordType: GifRecordType = UNDEFINED_RECORD_TYPE;
    let mut sp: *mut SavedImage = ::core::ptr::null_mut::<SavedImage>();
    let mut ExtData: *mut GifByteType = ::core::ptr::null_mut::<GifByteType>();
    let mut temp_save: Extensions = Extensions {
        Function: 0,
        ExtensionBlockCount: 0,
        ExtensionBlocks: ::core::ptr::null_mut::<ExtensionBlock>(),
    };

    temp_save.ExtensionBlocks = ::core::ptr::null_mut::<ExtensionBlock>();
    temp_save.ExtensionBlockCount = 0 as ::core::ffi::c_int;

    loop {
        if DGifGetRecordType(GifFile, core::ptr::addr_of_mut!(RecordType))
            == (GIF_ERROR as i32)
        {
            return GIF_ERROR as ::core::ffi::c_int;
        }

        match RecordType as ::core::ffi::c_uint {
            IMAGE_DESC_RECORD_TYPE => {
                if DGifGetImageDesc(GifFile) == (GIF_ERROR as i32) {
                    return GIF_ERROR as ::core::ffi::c_int;
                }

                sp = (*GifFile)
                    .SavedImages
                    .offset(
                        ((*GifFile).ImageCount - 1 as ::core::ffi::c_int)
                            as isize,
                    ) as *mut SavedImage;
                ImageSize = ((*sp).ImageDesc.Width * (*sp).ImageDesc.Height) as ::core::ffi::c_int;

                (*sp).RasterBits = malloc(
                    (ImageSize as usize).wrapping_mul(core::mem::size_of::<GifPixelType>()),
                ) as *mut ::core::ffi::c_uchar;
                if (*sp).RasterBits.is_null() {
                    return GIF_ERROR as ::core::ffi::c_int;
                }
                if DGifGetLine(GifFile, (*sp).RasterBits as *mut GifPixelType, ImageSize)
                    == (GIF_ERROR as i32)
                {
                    return GIF_ERROR as ::core::ffi::c_int;
                }
                if !temp_save.ExtensionBlocks.is_null() {
                    (*sp).Extensions.ExtensionBlocks = temp_save.ExtensionBlocks;
                    (*sp).Extensions.ExtensionBlockCount = temp_save.ExtensionBlockCount;

                    temp_save.ExtensionBlocks = ::core::ptr::null_mut::<ExtensionBlock>();
                    temp_save.ExtensionBlockCount = 0 as ::core::ffi::c_int;

                    (*sp).Extensions.Function = (*(*sp)
                        .Extensions
                        .ExtensionBlocks
                        .offset(0 as isize))
                    .Function;
                }
            }
            EXTENSION_RECORD_TYPE => {
                let mut Function: ::core::ffi::c_int = 0;
                let mut Extensions: *mut Extensions = ::core::ptr::null_mut::<Extensions>();

                if DGifGetExtension(
                    GifFile,
                    core::ptr::addr_of_mut!(Function),
                    core::ptr::addr_of_mut!(ExtData),
                ) == (GIF_ERROR as i32)
                {
                    return GIF_ERROR as ::core::ffi::c_int;
                }

                if (*GifFile).ImageCount != 0 || Function == (GRAPHICS_EXT_FUNC_CODE as i32) {
                    Extensions = core::ptr::addr_of_mut!(temp_save);
                } else {
                    Extensions = core::ptr::addr_of_mut!((*GifFile).Extensions);
                }

                (*Extensions).Function = Function;

                if !ExtData.is_null() {
                    if AddExtensionBlock(
                        Extensions,
                        *ExtData.offset(0 as isize) as ::core::ffi::c_int,
                        ExtData.offset(1 as isize) as *mut GifByteType
                            as *const ::core::ffi::c_uchar,
                    ) == (GIF_ERROR as i32)
                    {
                        return GIF_ERROR as ::core::ffi::c_int;
                    }
                } else {
                    if AddExtensionBlock(
                        Extensions,
                        0 as ::core::ffi::c_int,
                        ::core::ptr::null::<::core::ffi::c_uchar>(),
                    ) == (GIF_ERROR as i32)
                    {
                        return GIF_ERROR as ::core::ffi::c_int;
                    }
                }

                while !ExtData.is_null() {
                    let mut Len: ::core::ffi::c_int = 0;
                    let mut Data: *mut GifByteType = ::core::ptr::null_mut::<GifByteType>();

                    if DGifGetExtensionNext(GifFile, core::ptr::addr_of_mut!(ExtData))
                        == (GIF_ERROR as i32)
                    {
                        return GIF_ERROR as ::core::ffi::c_int;
                    }

                    if !ExtData.is_null() {
                        Len = *ExtData.offset(0 as isize) as ::core::ffi::c_int;
                        Data = ExtData.offset(1 as isize) as *mut GifByteType;
                    } else {
                        Len = 0 as ::core::ffi::c_int;
                        Data = ::core::ptr::null_mut::<GifByteType>();
                    }

                    if AppendExtensionBlock(Extensions, Len, Data as *const ::core::ffi::c_uchar)
                        == (GIF_ERROR as i32)
                    {
                        return GIF_ERROR as ::core::ffi::c_int;
                    }
                }
            }
            TERMINATE_RECORD_TYPE => {}
            _ => {}
        }

        if !(RecordType as ::core::ffi::c_uint
            != (TERMINATE_RECORD_TYPE) as ::core::ffi::c_uint)
        {
            break;
        }
    }

    if !temp_save.ExtensionBlocks.is_null() {
        FreeExtension(core::ptr::addr_of_mut!(temp_save));
    }

    return GIF_OK as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn DGifOpen(mut userData: *mut ::core::ffi::c_void, mut readFunc: InputFunc) -> *mut GifFileType {
    let mut Buf = [0 as ::core::ffi::c_uchar; (GIF_STAMP_LEN + 1) as _];
    let mut GifFile: *mut GifFileType = ::core::ptr::null_mut::<GifFileType>();
    let mut Private: *mut GifFilePrivateType = ::core::ptr::null_mut::<GifFilePrivateType>();

    GifFile = malloc(::core::mem::size_of::<GifFileType>() as size_t) as *mut GifFileType;
    if GifFile.is_null() {
        return ::core::ptr::null_mut::<GifFileType>();
    }

    memset(
        GifFile as *mut ::core::ffi::c_void,
        '\0' as ::core::ffi::c_int,
        ::core::mem::size_of::<GifFileType>() as size_t,
    );

    Private = malloc(::core::mem::size_of::<GifFilePrivateType>() as size_t) as *mut GifFilePrivateType;
    if Private.is_null() {
        free(GifFile as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<GifFileType>();
    }

    (*GifFile).Private = Private as *mut ::core::ffi::c_void;

    (*Private).Read = readFunc;
    (*GifFile).UserData = userData;

    /* Lets see if this is a GIF file: */
    if (*((*GifFile).Private as *mut GifFilePrivateType))
        .Read
        .unwrap_unchecked()(
        GifFile,
        ::core::ptr::addr_of_mut!(Buf) as *mut GifByteType,
        GIF_STAMP_LEN as ::core::ffi::c_int,
    ) as usize
        != GIF_STAMP_LEN as usize
    {
        free(Private as *mut ::core::ffi::c_void);
        free(GifFile as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<GifFileType>();
    }

    /* The GIF Version number is ignored at this time. Maybe we should do
     * something more useful with it. */
    Buf[GIF_STAMP_LEN as usize] = 0 as ::core::ffi::c_uchar;
    if memcmp(
        GIF_STAMP.as_ptr() as *const ::core::ffi::c_void,
        ::core::ptr::addr_of_mut!(Buf) as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
        GIF_VERSION_POS as size_t,
    ) != 0 as ::core::ffi::c_int
    {
        free(Private as *mut ::core::ffi::c_void);
        free(GifFile as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<GifFileType>();
    }

    if DGifGetScreenDesc(GifFile) == (GIF_ERROR as i32) {
        free(Private as *mut ::core::ffi::c_void);
        free(GifFile as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<GifFileType>();
    }

    return GifFile;
}
#[no_mangle]
pub unsafe extern "C" fn DGifCloseFile(mut GifFile: *mut GifFileType) -> ::core::ffi::c_int {
    let mut Private: *mut GifFilePrivateType = ::core::ptr::null_mut::<GifFilePrivateType>();

    if GifFile.is_null() {
        return (GIF_ERROR as i32);
    }

    Private = (*GifFile).Private as *mut GifFilePrivateType;

    if !(*GifFile).Image.ColorMap.is_null() {
        FreeMapObject((*GifFile).Image.ColorMap);
        (*GifFile).Image.ColorMap = ::core::ptr::null_mut::<ColorMapObject>();
    }

    if !(*GifFile).SColorMap.is_null() {
        FreeMapObject((*GifFile).SColorMap);
        (*GifFile).SColorMap = ::core::ptr::null_mut::<ColorMapObject>();
    }

    free(Private as *mut ::core::ffi::c_void);
    Private = ::core::ptr::null_mut::<GifFilePrivateType>();

    if !(*GifFile).SavedImages.is_null() {
        FreeSavedImages(GifFile);
        (*GifFile).SavedImages = ::core::ptr::null_mut::<SavedImage>();
    }

    FreeExtension(core::ptr::addr_of_mut!((*GifFile).Extensions));

    free(GifFile as *mut ::core::ffi::c_void);

    return (GIF_OK as i32);
}
