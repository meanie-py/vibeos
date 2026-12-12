use crate::gdiplus::graphicspath::GdipAddPathRectangle;
use crate::gdiplus::graphicspath::GdipClonePath;
use crate::gdiplus::graphics::GdipCreateFromHDC;
use crate::gdiplus::graphicspath::GdipCreatePath;
use crate::gdiplus::graphics::GdipDeleteGraphics;
use crate::gdiplus::graphicspath::GdipDeletePath;
use crate::gdiplus::matrix::GdipTransformMatrixPoints;
use crate::gdiplus::gdiplus::debugstr_rectf;
use crate::gdiplus::gdiplus::delete_element;
use crate::gdiplus::graphics::gdi_dc_acquire;
use crate::gdiplus::graphics::gdi_dc_release;
use crate::gdiplus::graphics::gdi_transform_acquire;
use crate::gdiplus::graphics::gdi_transform_release;
use crate::gdiplus::gdiplus::lengthen_path;
use crate::gdiplus::graphics::trace_path;
use crate::gdiplus::graphicspath::write_path_data;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(gdiplus): debug channel declaration, no Rust equivalent emitted.

pub const FLAGS_INTPATH: u32 = 0x4000;

#[repr(C)]
pub struct region_header {
    pub magic: DWORD,
    pub num_children: DWORD,
}

#[repr(C)]
pub struct region_data_header {
    pub size: DWORD,
    pub checksum: DWORD,
    pub header: region_header,
}

#[repr(C)]
pub struct path_header {
    pub size: DWORD,
    pub magic: DWORD,
    pub count: DWORD,
    pub flags: DWORD,
}

#[repr(C)]
pub struct packed_point {
    pub X: i16,
    pub Y: i16,
}

#[allow(unreachable_code)]

const InvalidParameter: GpStatus = 2; // InvalidParameter

unsafe extern "C" fn get_element_size(mut element: *const region_element) -> INT {
    let mut needed: INT = core::mem::size_of::<DWORD>() as INT;
    match (*element).type_ {
        268435456 => {
            return (needed as usize).wrapping_add(core::mem::size_of::<GpRect>() as usize) as INT;
        }
        268435457 => {
            needed = needed.wrapping_add(
                write_path_data((*element).elementdata.path, core::ptr::null_mut()) as INT,
            );
            needed = (needed as usize).wrapping_add(core::mem::size_of::<DWORD>() as usize) as INT;
            return needed;
        }
        268435458 | 268435459 => return needed,
        _ => {
            needed = needed.wrapping_add(get_element_size((*element).elementdata.combine.left));
            needed = needed.wrapping_add(get_element_size((*element).elementdata.combine.right));
            return needed;
        }
    };
    return 0;
}

unsafe extern "C" fn init_region(mut region: *mut GpRegion, type_0: RegionType) -> GpStatus {
    (*region).node.type_ = type_0 as DWORD;
    (*region).num_children = 0 as DWORD;
    return Ok_0;
}

unsafe extern "C" fn clone_element(
    element: *const region_element,
    element2: *mut *mut region_element,
) -> GpStatus {
    let mut stat: GpStatus;

    /* root node is allocated with GpRegion */
    if (*element2).is_null() {
        *element2 = calloc(
            1 as size_t,
            core::mem::size_of::<region_element>() as size_t,
        ) as *mut region_element;
        if (*element2).is_null() {
            return OutOfMemory;
        }
    }

    (**element2).type_ = (*element).type_;

    match (*element).type_ {
        RegionDataRect => {
            (**element2).elementdata.rect = (*element).elementdata.rect;
            return Ok_0;
        }
        RegionDataEmptyRect | RegionDataInfiniteRect => {
            return Ok_0;
        }
        RegionDataPath => {
            stat = GdipClonePath(
                (*element).elementdata.path,
                core::ptr::addr_of_mut!((**element2).elementdata.path),
            );
            if stat == Ok_0 {
                return Ok_0;
            }
        }
        _ => {
            (**element2).elementdata.combine.left = core::ptr::null_mut::<region_element>();
            (**element2).elementdata.combine.right = core::ptr::null_mut::<region_element>();

            stat = clone_element(
                (*element).elementdata.combine.left,
                core::ptr::addr_of_mut!((**element2).elementdata.combine.left),
            );
            if stat == Ok_0 {
                stat = clone_element(
                    (*element).elementdata.combine.right,
                    core::ptr::addr_of_mut!((**element2).elementdata.combine.right),
                );
                if stat == Ok_0 {
                    return Ok_0;
                }
            }
        }
    }

    delete_element(*element2);
    *element2 = core::ptr::null_mut::<region_element>();
    return stat;
}

unsafe extern "C" fn fuse_region(
    mut region: *mut GpRegion,
    mut left: *mut region_element,
    mut right: *mut region_element,
    mode: CombineMode,
) {
    (*region).node.type_ = mode as DWORD;
    (*region).node.elementdata.combine.left = left as *mut region_element;
    (*region).node.elementdata.combine.right = right as *mut region_element;
    (*region).num_children = (*region).num_children.wrapping_add(2 as DWORD);
}

#[no_mangle]
pub unsafe extern "system" fn GdipCloneRegion(region: *mut GpRegion, clone: *mut *mut GpRegion) -> GpStatus {
    let mut element: *mut region_element = core::ptr::null_mut::<region_element>();
    WINE_TRACE!("%p %p\n", region, clone);
    if !(!region.is_null() && !clone.is_null()) {
        return InvalidParameter;
    }
    *clone = calloc(1, core::mem::size_of::<GpRegion>() as usize) as *mut GpRegion;
    if (*clone).is_null() {
        return OutOfMemory;
    }
    element = &raw mut (**clone).node;
    (**clone).num_children = (*region).num_children;
    return clone_element(&raw mut (*region).node, &raw mut element);
}

#[no_mangle]
pub unsafe extern "system" fn GdipCombineRegionPath(
    region: *mut GpRegion,
    path: *mut GpPath,
    mode: CombineMode,
) -> GpStatus {
    let mut path_region: *mut GpRegion = core::ptr::null_mut();
    let mut left: *mut region_element = core::ptr::null_mut();
    let mut right: *mut region_element = core::ptr::null_mut();
    let mut stat: GpStatus;
    WINE_TRACE!("%p %p %d\n", region, path, mode as ::core::ffi::c_uint);
    if !(!region.is_null() && !path.is_null()) {
        return InvalidParameter;
    }

    stat = GdipCreateRegionPath(path, &raw mut path_region);
    if stat != Ok_0 {
        return stat;
    }

    /* simply replace region data */
    if mode == CombineModeReplace {
        delete_element(&raw mut (*region).node);
        memcpy(region as *mut ::core::ffi::c_void, path_region as *const ::core::ffi::c_void, ::core::mem::size_of::<GpRegion>() as size_t);
        free(path_region as *mut ::core::ffi::c_void);
        return Ok_0;
    }

    left = malloc(::core::mem::size_of::<region_element>() as size_t) as *mut region_element;
    if !left.is_null() {
        *left = (*region).node;
        stat = clone_element(&raw mut (*path_region).node, &raw mut right);
        if stat == Ok_0 {
            fuse_region(region, left, right, mode);
            GdipDeleteRegion(path_region);
            return Ok_0;
        }
    } else {
        stat = OutOfMemory;
    }

    free(left as *mut ::core::ffi::c_void);
    GdipDeleteRegion(path_region);
    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCombineRegionRect(
    mut region: *mut GpRegion,
    mut rect: *const GpRectF,
    mut mode: CombineMode,
) -> GpStatus {
    let mut rect_region: *mut GpRegion = core::ptr::null_mut::<GpRegion>();
    let mut left: *mut region_element = core::ptr::null_mut::<region_element>();
    let mut right: *mut region_element = core::ptr::null_mut::<region_element>();
    let mut stat: GpStatus = Ok_0;
    TRACE!(
        "%p %s %d\n",
        region,
        debugstr_rectf(rect as *const RectF),
        mode as ::core::ffi::c_uint
    );
    if !(!region.is_null() && !rect.is_null()) {
        return InvalidParameter;
    }
    stat = GdipCreateRegionRect(rect, &raw mut rect_region);
    if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        return stat;
    }
    if mode as ::core::ffi::c_uint
        == CombineModeReplace as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        delete_element(&raw mut (*region).node);
        memcpy(
            region as *mut ::core::ffi::c_void,
            rect_region as *const ::core::ffi::c_void,
            ::core::mem::size_of::<GpRegion>() as size_t,
        );
        free(rect_region as *mut ::core::ffi::c_void);
        return Ok_0;
    }
    left = malloc(::core::mem::size_of::<region_element>() as size_t)
        as *mut region_element;
    if !left.is_null() {
        memcpy(
            left as *mut ::core::ffi::c_void,
            &raw mut (*region).node as *const ::core::ffi::c_void,
            ::core::mem::size_of::<region_element>() as size_t,
        );
        stat = clone_element(&raw mut (*rect_region).node, &raw mut right);
        if stat as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            fuse_region(region, left, right, mode);
            GdipDeleteRegion(rect_region);
            return Ok_0;
        }
    } else {
        stat = OutOfMemory;
    }
    free(left as *mut ::core::ffi::c_void);
    GdipDeleteRegion(rect_region);
    return stat;
}

unsafe extern "system" fn GdipCombineRegionRectI_placeholder_never_used() {}

#[no_mangle]
pub unsafe extern "system" fn GdipCombineRegionRectI(region: *mut GpRegion, rect: *const GpRect, mode: CombineMode) -> GpStatus {
    let mut rectf: GpRectF = core::mem::zeroed();

    if rect.is_null() {
        return InvalidParameter;
    }

    set_rect(
        core::ptr::addr_of_mut!(rectf),
        (*rect).X as REAL,
        (*rect).Y as REAL,
        (*rect).Width as REAL,
        (*rect).Height as REAL,
    );
    return GdipCombineRegionRect(region, core::ptr::addr_of_mut!(rectf), mode);
}

#[no_mangle]
pub unsafe extern "system" fn GdipCombineRegionRegion(
    mut region1: *mut GpRegion,
    mut region2: *mut GpRegion,
    mut mode: CombineMode,
) -> GpStatus {
    let mut left: *mut region_element = ::core::ptr::null_mut::<region_element>();
    let mut right: *mut region_element = ::core::ptr::null_mut::<region_element>();
    let mut stat: GpStatus = Ok_0;
    let mut reg2copy: *mut GpRegion = ::core::ptr::null_mut::<GpRegion>();
    WINE_TRACE!("%p %p %d\n", region1, region2, mode as ::core::ffi::c_uint);
    if !(!region1.is_null() && !region2.is_null()) {
        return InvalidParameter;
    }
    if mode as ::core::ffi::c_uint
        == CombineModeReplace as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        stat = GdipCloneRegion(region2, &raw mut reg2copy);
        if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            return stat;
        }
        delete_element(&raw mut (*region1).node);
        memcpy(
            region1 as *mut ::core::ffi::c_void,
            reg2copy as *const ::core::ffi::c_void,
            ::core::mem::size_of::<GpRegion>() as size_t,
        );
        free(reg2copy as *mut ::core::ffi::c_void);
        return Ok_0;
    }
    left = malloc(::core::mem::size_of::<region_element>() as size_t)
        as *mut region_element;
    if left.is_null() {
        return OutOfMemory;
    }
    *left = (*region1).node;
    stat = clone_element(&raw mut (*region2).node, &raw mut right);
    if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        free(left as *mut ::core::ffi::c_void);
        return OutOfMemory;
    }
    fuse_region(region1, left, right, mode);
    (*region1).num_children = (*region1)
        .num_children
        .wrapping_add((*region2).num_children);
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateRegion(region: *mut *mut GpRegion) -> GpStatus {
    WINE_TRACE!("%p\n", region);
    if region.is_null() {
        return InvalidParameter;
    }
    *region = calloc(1, core::mem::size_of::<GpRegion>())
        as *mut GpRegion;
    if (*region).is_null() {
        return OutOfMemory;
    }
    WINE_TRACE!("=> %p\n", *region);
    return init_region(*region, RegionDataInfiniteRect);
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateRegionPath(
    mut path: *mut GpPath,
    mut region: *mut *mut GpRegion,
) -> GpStatus {
    let mut element: *mut region_element = ::core::ptr::null_mut::<region_element>();
    let mut stat: GpStatus = Ok_0;
    WINE_TRACE!("%p, %p\n", path, region);
    if !(!path.is_null() && !region.is_null()) {
        return InvalidParameter;
    }
    *region = calloc(1 as size_t, ::core::mem::size_of::<GpRegion>() as size_t) as *mut GpRegion;
    if (*region).is_null() {
        return OutOfMemory;
    }
    stat = init_region(*region, RegionDataPath);
    if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        GdipDeleteRegion(*region);
        return stat;
    }
    element = &raw mut (**region).node;
    stat = GdipClonePath(path, &raw mut (*element).elementdata.path);
    if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        GdipDeleteRegion(*region);
        return stat;
    }
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateRegionRect(
    rect: *const GpRectF,
    region: *mut *mut GpRegion,
) -> GpStatus {
    let stat: GpStatus;

    TRACE!("%s, %p\n", debugstr_rectf(rect as *const RectF), region);

    if !(!rect.is_null() && !region.is_null()) {
        return InvalidParameter;
    }

    *region = calloc(
        1 as size_t,
        ::core::mem::size_of::<GpRegion>() as size_t,
    ) as *mut GpRegion;
    stat = init_region(*region, RegionDataRect);
    if stat as u32 != Ok_0 as u32 {
        GdipDeleteRegion(*region);
        return stat;
    }

    (**region).node.elementdata.rect.X = (*rect).X;
    (**region).node.elementdata.rect.Y = (*rect).Y;
    (**region).node.elementdata.rect.Width = (*rect).Width;
    (**region).node.elementdata.rect.Height = (*rect).Height;

    Ok_0
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateRegionRectI(rect: *const GpRect, region: *mut *mut GpRegion) -> GpStatus {
    let mut rectf: GpRectF = core::mem::zeroed();

    set_rect(core::ptr::addr_of_mut!(rectf), (*rect).X as REAL, (*rect).Y as REAL, (*rect).Width as REAL, (*rect).Height as REAL);
    return GdipCreateRegionRect(core::ptr::addr_of_mut!(rectf), region);
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateRegionHrgn(hrgn: HRGN, region: *mut *mut GpRegion) -> GpStatus {
    let mut size: DWORD = 0;
    let mut buf: LPRGNDATA = core::ptr::null_mut();
    let mut rect: LPRECT = core::ptr::null_mut();
    let mut stat: GpStatus = Ok_0;
    let mut path: *mut GpPath = core::ptr::null_mut();
    let mut local: *mut GpRegion = core::ptr::null_mut();
    let mut i: DWORD = 0;

    if region.is_null() || {
        size = GetRegionData(hrgn, 0 as DWORD, core::ptr::null_mut::<_RGNDATA>());
        size == 0
    } {
        return InvalidParameter;
    }

    buf = malloc(size as usize) as LPRGNDATA;
    if buf.is_null() {
        return OutOfMemory;
    }

    if GetRegionData(hrgn, size, buf) == 0 {
        free(buf as *mut core::ffi::c_void);
        return GenericError;
    }

    if (*buf).rdh.nCount == 0 as DWORD {
        stat = GdipCreateRegion(core::ptr::addr_of_mut!(local));
        if stat != Ok_0 {
            free(buf as *mut core::ffi::c_void);
            return stat;
        }
        stat = GdipSetEmpty(local);
        if stat != Ok_0 {
            free(buf as *mut core::ffi::c_void);
            GdipDeleteRegion(local);
            return stat;
        }
        *region = local;
        free(buf as *mut core::ffi::c_void);
        return Ok_0;
    }

    stat = GdipCreatePath(FillModeAlternate, core::ptr::addr_of_mut!(path));
    if stat != Ok_0 {
        free(buf as *mut core::ffi::c_void);
        return stat;
    }

    rect = core::ptr::addr_of_mut!((*buf).Buffer) as LPRECT;
    i = 0 as DWORD;
    while i < (*buf).rdh.nCount {
        stat = GdipAddPathRectangle(
            path,
            (*rect).left as REAL,
            (*rect).top as REAL,
            ((*rect).right - (*rect).left) as REAL,
            ((*rect).bottom - (*rect).top) as REAL,
        );
        if stat != Ok_0 {
            free(buf as *mut core::ffi::c_void);
            GdipDeletePath(path);
            return stat;
        }
        rect = rect.add(1);
        i = i.wrapping_add(1);
    }

    stat = GdipCreateRegionPath(path, region);

    free(buf as *mut core::ffi::c_void);
    GdipDeletePath(path);
    return stat;
}
#[no_mangle]
pub unsafe extern "system" fn GdipDeleteRegion(region: *mut GpRegion) -> GpStatus {
    if region.is_null() {
        return InvalidParameter;
    }
    delete_element(core::ptr::addr_of_mut!((*region).node));
    free(region as *mut core::ffi::c_void);

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetRegionBounds(
    region: *mut GpRegion,
    graphics: *mut GpGraphics,
    rect: *mut GpRectF,
) -> GpStatus {
    let mut min_x: REAL = 0.0;
    let mut min_y: REAL = 0.0;
    let mut max_x: REAL = 0.0;
    let mut max_y: REAL = 0.0;
    let mut empty: BOOL = 0;
    let mut infinite: BOOL = 0;

    TRACE!("(%p, %p, %p)\n", region, graphics, rect);

    if region.is_null() || graphics.is_null() || rect.is_null() {
        return InvalidParameter;
    }

    /* Contrary to MSDN, native ignores the graphics transform. */
    get_region_bounding_box(
        core::ptr::addr_of_mut!((*region).node),
        core::ptr::addr_of_mut!(min_x),
        core::ptr::addr_of_mut!(min_y),
        core::ptr::addr_of_mut!(max_x),
        core::ptr::addr_of_mut!(max_y),
        core::ptr::addr_of_mut!(empty),
        core::ptr::addr_of_mut!(infinite),
    );

    /* infinite */
    if infinite != 0 {
        (*rect).X = -((1 << 22) as REAL);
        (*rect).Y = -((1 << 22) as REAL);
        (*rect).Width = (1 << 23) as REAL;
        (*rect).Height = (1 << 23) as REAL;
        TRACE!("%p => infinite\n", region);
        return Ok_0;
    }

    if empty != 0 {
        (*rect).X = 0.0;
        (*rect).Y = 0.0;
        (*rect).Width = 0.0;
        (*rect).Height = 0.0;
        TRACE!("%p => empty\n", region);
        return Ok_0;
    }

    (*rect).X = min_x;
    (*rect).Y = min_y;
    (*rect).Width = max_x - min_x;
    (*rect).Height = max_y - min_y;
    TRACE!("%p => %s\n", region, debugstr_rectf(rect));

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetRegionBoundsI(
    region: *mut GpRegion,
    graphics: *mut GpGraphics,
    rect: *mut GpRect,
) -> GpStatus {
    let mut rectf: GpRectF = RectF {
        X: 0.0,
        Y: 0.0,
        Width: 0.0,
        Height: 0.0,
    };
    let mut status: GpStatus;

    if rect.is_null() {
        return InvalidParameter;
    }

    status = GdipGetRegionBounds(region, graphics, &mut rectf as *mut GpRectF);
    if status == Ok_0 {
        (*rect).X = gdip_round(rectf.X);
        (*rect).Y = gdip_round(rectf.Y);
        (*rect).Width = gdip_round(rectf.Width);
        (*rect).Height = gdip_round(rectf.Height);
    }

    return status;
}

unsafe extern "C" fn write_dword(location: *mut DWORD, offset: *mut INT, write: DWORD) {
    *location.offset(*offset as isize) = write;
    *offset += 1;
}

unsafe extern "C" fn write_float(location: *mut DWORD, offset: *mut INT, write: FLOAT) {
    *(location as *mut FLOAT).offset(*offset as isize) = write;
    (*offset) += 1;
}

unsafe extern "C" fn write_element(
    element: *const region_element,
    buffer: *mut DWORD,
    filled: *mut INT,
) {
    write_dword(buffer, filled, (*element).type_);
    match (*element).type_ {
        0 | 1 | 2 | 3 | 4 | 5 => {
            write_element((*element).elementdata.combine.left, buffer, filled);
            write_element((*element).elementdata.combine.right, buffer, filled);
        }
        268435456 => {
            write_float(buffer, filled, (*element).elementdata.rect.X as FLOAT);
            write_float(buffer, filled, (*element).elementdata.rect.Y as FLOAT);
            write_float(buffer, filled, (*element).elementdata.rect.Width as FLOAT);
            write_float(buffer, filled, (*element).elementdata.rect.Height as FLOAT);
        }
        268435457 => {
            let size: DWORD = write_path_data(
                (*element).elementdata.path,
                buffer.offset(*filled as isize + 1 as isize)
                    as *mut ::core::ffi::c_void,
            );
            write_dword(buffer, filled, size);
            *filled += (size as usize / ::core::mem::size_of::<DWORD>()) as INT;
        }
        268435458 | 268435459 => {}
        _ => {}
    }
}
#[no_mangle]
pub unsafe extern "C" fn write_region_data(region: *const GpRegion, data: *mut core::ffi::c_void) -> DWORD {
    let header: *mut region_header = data as *mut region_header;
    let mut filled: INT = 0;
    let mut size: DWORD;

    size = (core::mem::size_of::<region_header>() as usize)
        .wrapping_add(get_element_size(core::ptr::addr_of!((*region).node)) as usize) as DWORD;
    if data.is_null() {
        return size;
    }

    (*header).magic = VERSION_MAGIC2 as DWORD;
    (*header).num_children = (*region).num_children;
    filled += 2;
    /* With few exceptions, everything written is DWORD aligned,
     * so use that as our base */
    write_element(
        core::ptr::addr_of!((*region).node),
        data as *mut DWORD,
        core::ptr::addr_of_mut!(filled),
    );
    return size;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetRegionData(
    mut region: *mut GpRegion,
    mut buffer: *mut BYTE,
    mut size: UINT,
    mut needed: *mut UINT,
) -> GpStatus {
    let mut region_data_header: *mut region_data_header = core::ptr::null_mut::<region_data_header>();
    let mut required: UINT = 0;

    TRACE!("%p, %p, %d, %p\n", region, buffer, size, needed);

    if region.is_null() || buffer.is_null() || size == 0 {
        return InvalidParameter;
    }

    required = (core::mem::offset_of!(region_data_header, header) as DWORD)
        .wrapping_add(write_region_data(region, core::ptr::null_mut())) as UINT;
    if size < required {
        if !needed.is_null() {
            *needed = size;
        }
        return InsufficientBuffer;
    }

    region_data_header = buffer as *mut region_data_header;
    (*region_data_header).size = write_region_data(
        region,
        &raw mut (*region_data_header).header as *mut core::ffi::c_void,
    );
    (*region_data_header).checksum = 0;

    if !needed.is_null() {
        *needed = required;
    }

    return Ok_0;
}

unsafe extern "C" fn read_element(
    mut mbuf: *mut memory_buffer,
    mut region: *mut GpRegion,
    mut node: *mut region_element,
    mut count: *mut INT,
) -> GpStatus {
    let mut status: GpStatus = Ok_0;
    let mut type_0: *const DWORD = ::core::ptr::null::<DWORD>();
    type_0 = buffer_read(mbuf, ::core::mem::size_of::<DWORD>() as INT) as *const DWORD;
    if type_0.is_null() {
        return Ok_0;
    }

    (*node).type_ = *type_0;

    match (*node).type_ {
        // CombineModeReplace..CombineModeComplement
        0 | 1 | 2 | 3 | 4 | 5 => {
            let mut left: *mut region_element = ::core::ptr::null_mut::<region_element>();
            let mut right: *mut region_element = ::core::ptr::null_mut::<region_element>();

            left = calloc(
                1 as size_t,
                ::core::mem::size_of::<region_element>() as size_t,
            ) as *mut region_element;
            if left.is_null() {
                return OutOfMemory;
            }
            right = calloc(
                1 as size_t,
                ::core::mem::size_of::<region_element>() as size_t,
            ) as *mut region_element;
            if right.is_null() {
                free(left as *mut ::core::ffi::c_void);
                return OutOfMemory;
            }

            status = read_element(mbuf, region, left, count);
            if status as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
                status = read_element(mbuf, region, right, count);
                if status as ::core::ffi::c_uint
                    == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    (*node).elementdata.combine.left = left as *mut region_element;
                    (*node).elementdata.combine.right = right as *mut region_element;
                    (*region).num_children =
                        (*region).num_children.wrapping_add(2 as DWORD);
                    return Ok_0;
                }
            }

            free(left as *mut ::core::ffi::c_void);
            free(right as *mut ::core::ffi::c_void);
            return status;
        }

        // RegionDataRect
        268435456 => {
            let mut rc: *const GpRectF = ::core::ptr::null::<GpRectF>();
            rc = buffer_read(mbuf, ::core::mem::size_of::<GpRectF>() as INT)
                as *const GpRectF;
            if rc.is_null() {
                ERR!("failed to read rect data\n");
                return InvalidParameter;
            }

            (*node).elementdata.rect = *rc;
            *count += 1 as INT;
            return Ok_0;
        }

        // RegionDataPath
        268435457 => {
            let mut path: *mut GpPath = ::core::ptr::null_mut::<GpPath>();
            let mut path_header: *const path_header = ::core::ptr::null::<path_header>();
            let mut types: *const BYTE = ::core::ptr::null::<BYTE>();

            path_header = buffer_read(
                mbuf,
                ::core::mem::size_of::<path_header>() as INT,
            ) as *const path_header;
            if path_header.is_null() {
                ERR!("failed to read path header\n");
                return InvalidParameter;
            }
            if !(VALID_MAGIC!((*path_header).magic)) {
                ERR!("invalid path header magic %#lx\n", (*path_header).magic);
                return InvalidParameter;
            }

            /* Windows always fails to create an empty path in a region */
            if (*path_header).count == 0 {
                return GenericError;
            }

            status = GdipCreatePath(
                FillModeAlternate,
                core::ptr::addr_of_mut!(path),
            );
            if status as u64 != 0 {
                return status;
            }

            (*node).elementdata.path = path;

            if lengthen_path(path, (*path_header).count as INT) == 0 {
                return OutOfMemory;
            }

            (*path).pathdata.Count = (*path_header).count as INT;

            if (*path_header).flags & !(FLAGS_INTPATH as DWORD) != 0 {
                FIXME!("unhandled path flags %#lx\n", (*path_header).flags);
            }

            if (*path_header).flags & (FLAGS_INTPATH as DWORD) != 0 {
                let mut pt: *const packed_point = ::core::ptr::null::<packed_point>();
                let mut i: DWORD = 0;

                pt = buffer_read(
                    mbuf,
                    (::core::mem::size_of::<packed_point>() as usize)
                        .wrapping_mul((*path_header).count as usize) as INT,
                ) as *const packed_point;
                if pt.is_null() {
                    ERR!(
                        "failed to read packed %lu path points\n",
                        (*path_header).count
                    );
                    return InvalidParameter;
                }

                i = 0 as DWORD;
                while i < (*path_header).count {
                    (*(*path).pathdata.Points.offset(i as isize)).X =
                        (*pt.offset(i as isize)).X as REAL;
                    (*(*path).pathdata.Points.offset(i as isize)).Y =
                        (*pt.offset(i as isize)).Y as REAL;
                    i = i.wrapping_add(1);
                }
            } else {
                let mut ptf: *const GpPointF = ::core::ptr::null::<GpPointF>();

                ptf = buffer_read(
                    mbuf,
                    (::core::mem::size_of::<GpPointF>() as usize)
                        .wrapping_mul((*path_header).count as usize) as INT,
                ) as *const GpPointF;
                if ptf.is_null() {
                    ERR!("failed to read %lu path points\n", (*path_header).count);
                    return InvalidParameter;
                }
                memcpy(
                    (*path).pathdata.Points as *mut ::core::ffi::c_void,
                    ptf as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<GpPointF>() as size_t)
                        .wrapping_mul((*path_header).count as size_t),
                );
            }

            types = buffer_read(mbuf, (*path_header).count as INT) as *const BYTE;
            if types.is_null() {
                ERR!("failed to read %lu path types\n", (*path_header).count);
                return InvalidParameter;
            }
            memcpy(
                (*path).pathdata.Types as *mut ::core::ffi::c_void,
                types as *const ::core::ffi::c_void,
                (*path_header).count as size_t,
            );

            if (*path_header).count & (3 as DWORD) != 0 {
                if buffer_read(
                    mbuf,
                    ((4 as DWORD).wrapping_sub(
                        (*path_header).count & (3 as DWORD),
                    )) as INT,
                )
                .is_null()
                {
                    ERR!(
                        "failed to read rounding %lu bytes\n",
                        (4 as DWORD).wrapping_sub(
                            (*path_header).count & (3 as DWORD),
                        )
                    );
                    return InvalidParameter;
                }
            }

            *count += 1 as INT;
            return Ok_0;
        }

        // RegionDataEmptyRect / RegionDataInfiniteRect
        268435458 | 268435459 => {
            *count += 1 as INT;
            return Ok_0;
        }

        _ => {
            FIXME!("element type %#lx is not supported\n", *type_0);
        }
    }

    return InvalidParameter;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateRegionRgnData(
    data: *const BYTE,
    size: INT,
    region: *mut *mut GpRegion,
) -> GpStatus {
    let mut region_data_header: *const region_data_header;
    let mut mbuf: memory_buffer = memory_buffer {
        buffer: core::ptr::null::<BYTE>(),
        size: 0,
        pos: 0,
    };
    let mut status: GpStatus;
    let mut count: INT = 0;

    if data.is_null() || size == 0 {
        return InvalidParameter;
    }

    init_memory_buffer(core::ptr::addr_of_mut!(mbuf), data, size);

    region_data_header = buffer_read(
        core::ptr::addr_of_mut!(mbuf),
        core::mem::size_of::<region_data_header>() as INT,
    ) as *const region_data_header;
    if region_data_header.is_null()
        || !VALID_MAGIC!((*region_data_header).header.magic)
    {
        return InvalidParameter;
    }

    status = GdipCreateRegion(region);
    if status != Ok_0 {
        return status;
    }

    count = 0;
    status = read_element(
        core::ptr::addr_of_mut!(mbuf),
        *region,
        core::ptr::addr_of_mut!((**region).node),
        core::ptr::addr_of_mut!(count),
    );
    if status == Ok_0 && count == 0 {
        status = InvalidParameter;
    }

    if status != Ok_0 {
        GdipDeleteRegion(*region);
        *region = core::ptr::null_mut::<GpRegion>();
    }

    return status;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetRegionDataSize(
    region: *mut GpRegion,
    needed: *mut UINT,
) -> GpStatus {
    if !(!region.is_null() && !needed.is_null()) {
        return InvalidParameter;
    }

    /* header.size doesn't count header.size and header.checksum */
    *needed = (core::mem::offset_of!(region_data_header, header) as DWORD)
        .wrapping_add(write_region_data(region, core::ptr::null_mut())) as UINT;

    return Ok_0;
}

unsafe extern "C" fn get_path_hrgn(mut path: *mut GpPath, mut graphics: *mut GpGraphics, mut hrgn: *mut HRGN) -> GpStatus {
    let mut new_hdc: HDC = core::ptr::null_mut();
    let mut hdc: HDC = core::ptr::null_mut();
    let mut new_graphics: *mut GpGraphics = core::ptr::null_mut();
    let mut stat: GpStatus = Ok_0 as GpStatus;
    let mut save_state: INT = 0;

    if (*path).pathdata.Count == 0 {
        *hrgn = CreateRectRgn(0, 0, 0, 0);
        return (if !(*hrgn).is_null() { Ok_0 as GpStatus } else { OutOfMemory as GpStatus }) as GpStatus;
    }

    if graphics.is_null() {
        new_hdc = CreateCompatibleDC(core::ptr::null_mut());
        hdc = new_hdc;
        if new_hdc.is_null() {
            return OutOfMemory as GpStatus;
        }

        stat = GdipCreateFromHDC(new_hdc, &mut new_graphics);
        graphics = new_graphics;
        if stat != Ok_0 as GpStatus {
            DeleteDC(new_hdc);
            return stat;
        }
    } else if has_gdi_dc(graphics) != 0 {
        stat = gdi_dc_acquire(graphics, &mut hdc);
        if stat != Ok_0 as GpStatus {
            return stat;
        }
    } else {
        new_hdc = CreateCompatibleDC(core::ptr::null_mut());
        hdc = new_hdc;
        (*graphics).hdc = hdc;
        if new_hdc.is_null() {
            return OutOfMemory as GpStatus;
        }
    }

    save_state = SaveDC(hdc) as INT;
    EndPath(hdc);

    SetPolyFillMode(
        hdc,
        if (*path).fill as core::ffi::c_uint == FillModeAlternate as core::ffi::c_uint {
            ALTERNATE
        } else {
            WINDING
        },
    );

    gdi_transform_acquire(graphics);

    stat = trace_path(graphics, path);
    if stat == Ok_0 as GpStatus {
        *hrgn = PathToRegion(hdc);
        stat = (if !(*hrgn).is_null() { Ok_0 as GpStatus } else { OutOfMemory as GpStatus }) as GpStatus;
    }

    gdi_transform_release(graphics);

    RestoreDC(hdc, save_state);
    if !new_hdc.is_null() {
        DeleteDC(new_hdc);
        if !new_graphics.is_null() {
            GdipDeleteGraphics(new_graphics);
        } else {
            (*graphics).hdc = core::ptr::null_mut();
        }
    } else {
        gdi_dc_release(graphics, hdc);
    }

    return stat;
}

unsafe extern "C" fn get_region_hrgn(mut element: *mut region_element, mut graphics: *mut GpGraphics, mut hrgn: *mut HRGN) -> GpStatus {
    match (*element).type_ {
        268435459 => {
            *hrgn = ::core::ptr::null_mut::<HRGN__>();
            return Ok_0;
        }
        268435458 => {
            *hrgn = CreateRectRgn(0, 0, 0, 0);
            return (if !(*hrgn).is_null() {
                Ok_0 as ::core::ffi::c_int
            } else {
                OutOfMemory as ::core::ffi::c_int
            }) as GpStatus;
        }
        268435457 => {
            return get_path_hrgn((*element).elementdata.path, graphics, hrgn);
        }
        268435456 => {
            let mut path: *mut GpPath = ::core::ptr::null_mut::<GpPath>();
            let mut stat: GpStatus = Ok_0;
            let mut rc: *mut GpRectF = &raw mut (*element).elementdata.rect;
            stat = GdipCreatePath(FillModeAlternate, &raw mut path);
            if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
                return stat;
            }
            stat = GdipAddPathRectangle(path, (*rc).X, (*rc).Y, (*rc).Width, (*rc).Height);
            if stat as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
                stat = get_path_hrgn(path, graphics, hrgn);
            }
            GdipDeletePath(path);
            return stat;
        }
        1 | 2 | 3 | 4 | 5 => {
            let mut left: HRGN = ::core::ptr::null_mut::<HRGN__>();
            let mut right: HRGN = ::core::ptr::null_mut::<HRGN__>();
            let mut stat_0: GpStatus = Ok_0;
            let mut ret: ::core::ffi::c_int = 0;
            stat_0 = get_region_hrgn((*element).elementdata.combine.left, graphics, &raw mut left);
            if stat_0 as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
                *hrgn = ::core::ptr::null_mut::<HRGN__>();
                return stat_0;
            }
            if left.is_null() {
                match (*element).type_ {
                    1 => {
                        return get_region_hrgn((*element).elementdata.combine.right, graphics, hrgn);
                    }
                    3 | 4 => {
                        left = CreateRectRgn(
                            -(1 << 22),
                            -(1 << 22),
                            1 << 22,
                            1 << 22,
                        );
                    }
                    5 => {
                        *hrgn = CreateRectRgn(0, 0, 0, 0);
                        return (if !(*hrgn).is_null() {
                            Ok_0 as ::core::ffi::c_int
                        } else {
                            OutOfMemory as ::core::ffi::c_int
                        }) as GpStatus;
                    }
                    2 => {
                        *hrgn = ::core::ptr::null_mut::<HRGN__>();
                        return Ok_0;
                    }
                    _ => {}
                }
            }
            stat_0 = get_region_hrgn((*element).elementdata.combine.right, graphics, &raw mut right);
            if stat_0 as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
                DeleteObject((left) as *mut c_void);
                *hrgn = ::core::ptr::null_mut::<HRGN__>();
                return stat_0;
            }
            if right.is_null() {
                match (*element).type_ {
                    1 => {
                        *hrgn = left;
                        return Ok_0;
                    }
                    3 | 5 => {
                        right = CreateRectRgn(
                            -(1 << 22),
                            -(1 << 22),
                            1 << 22,
                            1 << 22,
                        );
                    }
                    4 => {
                        DeleteObject((left) as *mut c_void);
                        *hrgn = CreateRectRgn(0, 0, 0, 0);
                        return (if !(*hrgn).is_null() {
                            Ok_0 as ::core::ffi::c_int
                        } else {
                            OutOfMemory as ::core::ffi::c_int
                        }) as GpStatus;
                    }
                    2 => {
                        DeleteObject((left) as *mut c_void);
                        *hrgn = ::core::ptr::null_mut::<HRGN__>();
                        return Ok_0;
                    }
                    _ => {}
                }
            }
            match (*element).type_ {
                1 => {
                    ret = CombineRgn(left, left, right, RGN_AND);
                }
                2 => {
                    ret = CombineRgn(left, left, right, RGN_OR);
                }
                3 => {
                    ret = CombineRgn(left, left, right, RGN_XOR);
                }
                4 => {
                    ret = CombineRgn(left, left, right, RGN_DIFF);
                }
                5 => {
                    ret = CombineRgn(left, right, left, RGN_DIFF);
                }
                _ => {
                    ret = ERROR;
                }
            }
            DeleteObject((right) as *mut c_void);
            if ret == ERROR {
                DeleteObject((left) as *mut c_void);
                *hrgn = ::core::ptr::null_mut::<HRGN__>();
                return GenericError;
            }
            *hrgn = left;
            return Ok_0;
        }
        _ => {
            FIXME!("GdipGetRegionHRgn unimplemented for region type=%lx\n", (*element).type_);
            *hrgn = ::core::ptr::null_mut::<HRGN__>();
            return NotImplemented;
        }
    };
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetRegionHRgn(region: *mut GpRegion, graphics: *mut GpGraphics, hrgn: *mut HRGN) -> GpStatus {
    TRACE!("(%p, %p, %p)\n", region, graphics, hrgn);

    if region.is_null() || hrgn.is_null() {
        return InvalidParameter;
    }

    return get_region_hrgn(core::ptr::addr_of_mut!((*region).node), graphics, hrgn);
}

#[no_mangle]
pub unsafe extern "system" fn GdipIsEmptyRegion(region: *mut GpRegion, graphics: *mut GpGraphics, res: *mut BOOL) -> GpStatus {
    let mut status: GpStatus;
    let mut rect: GpRectF = core::mem::zeroed();

    if region.is_null() || graphics.is_null() || res.is_null() {
        return InvalidParameter;
    }

    status = GdipGetRegionBounds(region, graphics, core::ptr::addr_of_mut!(rect));
    if status != Ok_0 {
        return status;
    }

    *res = (rect.Width == 0.0 && rect.Height == 0.0) as BOOL;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipIsEqualRegion(
    region: *mut GpRegion,
    region2: *mut GpRegion,
    graphics: *mut GpGraphics,
    res: *mut BOOL,
) -> GpStatus {
    let mut hrgn1: HRGN = core::ptr::null_mut();
    let mut hrgn2: HRGN = core::ptr::null_mut();
    let mut stat: GpStatus;

    if region.is_null() || region2.is_null() || graphics.is_null() || res.is_null() {
        return 2; // InvalidParameter
    }

    stat = GdipGetRegionHRgn(region, graphics, &mut hrgn1);
    if stat as core::ffi::c_uint != 0 {
        return stat;
    }
    stat = GdipGetRegionHRgn(region2, graphics, &mut hrgn2);
    if stat as core::ffi::c_uint != 0 {
        DeleteObject(hrgn1 as HGDIOBJ);
        return stat;
    }

    *res = EqualRgn(hrgn1, hrgn2);

    /* one of GpRegions is infinite */
    if *res == ERROR {
        *res = (hrgn1.is_null() && hrgn2.is_null()) as BOOL;
    }

    DeleteObject(hrgn1 as HGDIOBJ);
    DeleteObject(hrgn2 as HGDIOBJ);

    0 // Ok_0
}

#[no_mangle]
pub unsafe extern "system" fn GdipIsInfiniteRegion(
    region: *mut GpRegion,
    graphics: *mut GpGraphics,
    res: *mut BOOL,
) -> GpStatus {
    TRACE!("(%p, %p, %p)\n", region, graphics, res);

    /* I think graphics is ignored here */

    if region.is_null() || graphics.is_null() || res.is_null() {
        return InvalidParameter;
    }

    *res = ((*region).node.type_ == RegionDataInfiniteRect as DWORD) as BOOL;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipIsVisibleRegionRect(region: *mut GpRegion, x: REAL, y: REAL, w: REAL, h: REAL, graphics: *mut GpGraphics, res: *mut BOOL) -> GpStatus {
    let mut hrgn: HRGN = core::ptr::null_mut();
    let mut stat: GpStatus = Ok_0;
    let mut rect: RECT = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    if region.is_null() || res.is_null() {
        return InvalidParameter;
    }
    stat = GdipGetRegionHRgn(region, core::ptr::null_mut::<GpGraphics>(), core::ptr::addr_of_mut!(hrgn));
    if stat != Ok_0 {
        return stat;
    }
    if hrgn.is_null() {
        *res = TRUE;
        return Ok_0;
    }
    SetRect(
        core::ptr::addr_of_mut!(rect),
        ceilr(x) as i32,
        ceilr(y) as i32,
        ceilr(x + w) as i32,
        ceilr(y + h) as i32,
    );
    *res = RectInRegion(hrgn, core::ptr::addr_of_mut!(rect) as LPCRECT);
    DeleteObject(hrgn as HGDIOBJ);
    Ok_0
}

#[no_mangle]
pub unsafe extern "system" fn GdipIsVisibleRegionRectI(
    mut region: *mut GpRegion,
    mut x: INT,
    mut y: INT,
    mut w: INT,
    mut h: INT,
    mut graphics: *mut GpGraphics,
    mut res: *mut BOOL,
) -> GpStatus {
    WINE_TRACE!("(%p, %d, %d, %d, %d, %p, %p)\n", region, x, y, w, h, graphics, res);
    if region.is_null() || res.is_null() {
        return 2; // InvalidParameter
    }
    return GdipIsVisibleRegionRect(
        region, x as REAL, y as REAL, w as REAL, h as REAL, graphics, res,
    );
}

unsafe extern "C" fn get_region_bounding_box(
    mut element: *mut region_element,
    mut min_x: *mut REAL,
    mut min_y: *mut REAL,
    mut max_x: *mut REAL,
    mut max_y: *mut REAL,
    mut empty: *mut BOOL,
    mut infinite: *mut BOOL,
) {
    let mut left_min_x: REAL = 0.;
    let mut left_min_y: REAL = 0.;
    let mut left_max_x: REAL = 0.;
    let mut left_max_y: REAL = 0.;
    let mut left_empty: BOOL = 0;
    let mut left_infinite: BOOL = 0;
    let mut right_min_x: REAL = 0.;
    let mut right_min_y: REAL = 0.;
    let mut right_max_x: REAL = 0.;
    let mut right_max_y: REAL = 0.;
    let mut right_empty: BOOL = 0;
    let mut right_infinite: BOOL = 0;
    let mut flags: ::core::ffi::c_int = 0;
    let combine_mode_flags: [::core::ffi::c_int; 6] = [
        0xa as ::core::ffi::c_int,
        0x8 as ::core::ffi::c_int,
        0xe as ::core::ffi::c_int,
        0x6 as ::core::ffi::c_int,
        0x4 as ::core::ffi::c_int,
        0x2 as ::core::ffi::c_int,
    ];
    match (*element).type_ {
        268435459 => {
            *max_y = 0.0f32;
            *max_x = *max_y;
            *min_y = *max_x;
            *min_x = *min_y;
            *empty = TRUE as BOOL;
            *infinite = TRUE as BOOL;
            return;
        }
        268435458 => {
            *max_y = 0.0f32;
            *max_x = *max_y;
            *min_y = *max_x;
            *min_x = *min_y;
            *empty = TRUE as BOOL;
            *infinite = FALSE as BOOL;
            return;
        }
        268435457 => {
            let mut path: *mut GpPath = (*element).elementdata.path;
            let mut i: ::core::ffi::c_int = 0;
            if (*path).pathdata.Count <= 1 as ::core::ffi::c_int {
                *max_y = 0.0f32;
                *max_x = *max_y;
                *min_y = *max_x;
                *min_x = *min_y;
                *empty = TRUE as BOOL;
                *infinite = FALSE as BOOL;
                return;
            }
            *max_x = (*(*path)
                .pathdata
                .Points
                .offset(0 as isize))
            .X;
            *min_x = *max_x;
            *max_y = (*(*path)
                .pathdata
                .Points
                .offset(0 as isize))
            .Y;
            *min_y = *max_y;
            *empty = FALSE as BOOL;
            *infinite = FALSE as BOOL;
            i = 1 as ::core::ffi::c_int;
            while i < (*path).pathdata.Count {
                if (*(*path).pathdata.Points.offset(i as isize)).X < *min_x {
                    *min_x = (*(*path).pathdata.Points.offset(i as isize)).X;
                } else if (*(*path).pathdata.Points.offset(i as isize)).X > *max_x {
                    *max_x = (*(*path).pathdata.Points.offset(i as isize)).X;
                }
                if (*(*path).pathdata.Points.offset(i as isize)).Y < *min_y {
                    *min_y = (*(*path).pathdata.Points.offset(i as isize)).Y;
                } else if (*(*path).pathdata.Points.offset(i as isize)).Y > *max_y {
                    *max_y = (*(*path).pathdata.Points.offset(i as isize)).Y;
                }
                i += 1;
            }
            return;
        }
        268435456 => {
            *min_x = (*element).elementdata.rect.X;
            *min_y = (*element).elementdata.rect.Y;
            *max_x = (*element).elementdata.rect.X + (*element).elementdata.rect.Width;
            *max_y = (*element).elementdata.rect.Y + (*element).elementdata.rect.Height;
            *empty = FALSE as BOOL;
            *infinite = FALSE as BOOL;
            return;
        }
        _ => {}
    }

    /* Should be only combine modes left */
    assert!(((*element).type_ as usize) < ARRAY_SIZE!(combine_mode_flags) as usize);

    flags = combine_mode_flags[(*element).type_ as usize];

    get_region_bounding_box(
        (*element).elementdata.combine.left,
        &raw mut left_min_x,
        &raw mut left_min_y,
        &raw mut left_max_x,
        &raw mut left_max_y,
        &raw mut left_empty,
        &raw mut left_infinite,
    );

    if left_infinite != 0 {
        flags = ((flags & 0x3 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
            | ((flags & 0xc as ::core::ffi::c_int) >> 2 as ::core::ffi::c_int);
    }

    if left_empty != 0 && (flags & 0x3 as ::core::ffi::c_int) == 0 as ::core::ffi::c_int {
        *empty = TRUE as BOOL;
        *infinite = FALSE as BOOL;
        return;
    }

    if left_empty != 0 && (flags & 0x3 as ::core::ffi::c_int) == 0x3 as ::core::ffi::c_int {
        *empty = TRUE as BOOL;
        *infinite = TRUE as BOOL;
        return;
    }

    get_region_bounding_box(
        (*element).elementdata.combine.right,
        &raw mut right_min_x,
        &raw mut right_min_y,
        &raw mut right_max_x,
        &raw mut right_max_y,
        &raw mut right_empty,
        &raw mut right_infinite,
    );

    if right_infinite != 0 {
        flags = ((flags & 0x5 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
            | ((flags & 0xa as ::core::ffi::c_int) >> 1 as ::core::ffi::c_int);
    }

    /* result is infinite if points in neither region are in the result */
    *infinite = (flags & 0x1 as ::core::ffi::c_int) as BOOL;

    if *infinite != 0 {
        flags ^= 0xf as ::core::ffi::c_int;
    }

    if left_empty != 0 {
        *min_x = right_min_x;
        *min_y = right_min_y;
        *max_x = right_max_x;
        *max_y = right_max_y;
        *empty = right_empty;
        return;
    }

    if right_empty != 0 {
        if flags & 0x4 as ::core::ffi::c_int != 0 {
            *min_x = left_min_x;
            *min_y = left_min_y;
            *max_x = left_max_x;
            *max_y = left_max_y;
            *empty = left_empty;
            return;
        }
        *empty = TRUE as BOOL;
        return;
    }

    match flags & 0x6 as ::core::ffi::c_int {
        0x0 => {
            /* intersection */
            *min_x = fmaxf(
                left_min_x as ::core::ffi::c_float,
                right_min_x as ::core::ffi::c_float,
            ) as REAL;
            *min_y = fmaxf(
                left_min_y as ::core::ffi::c_float,
                right_min_y as ::core::ffi::c_float,
            ) as REAL;
            *max_x = fminf(
                left_max_x as ::core::ffi::c_float,
                right_max_x as ::core::ffi::c_float,
            ) as REAL;
            *max_y = fminf(
                left_max_y as ::core::ffi::c_float,
                right_max_y as ::core::ffi::c_float,
            ) as REAL;
            *empty = (*min_x > *max_x || *min_y > *max_y) as ::core::ffi::c_int as BOOL;
            return;
        }
        0x2 => {
            /* right (or complement) */
            *min_x = right_min_x;
            *min_y = right_min_y;
            *max_x = right_max_x;
            *max_y = right_max_y;
            *empty = right_empty;
            return;
        }
        0x4 => {
            /* left (or exclude) */
            *min_x = left_min_x;
            *min_y = left_min_y;
            *max_x = left_max_x;
            *max_y = left_max_y;
            *empty = left_empty;
            return;
        }
        0x6 => {
            /* union (or xor) */
            *min_x = fminf(
                left_min_x as ::core::ffi::c_float,
                right_min_x as ::core::ffi::c_float,
            ) as REAL;
            *min_y = fminf(
                left_min_y as ::core::ffi::c_float,
                right_min_y as ::core::ffi::c_float,
            ) as REAL;
            *max_x = fmaxf(
                left_max_x as ::core::ffi::c_float,
                right_max_x as ::core::ffi::c_float,
            ) as REAL;
            *max_y = fmaxf(
                left_max_y as ::core::ffi::c_float,
                right_max_y as ::core::ffi::c_float,
            ) as REAL;
            *empty = FALSE as BOOL;
            return;
        }
        _ => {}
    };
}

#[no_mangle]
pub unsafe extern "system" fn GdipIsVisibleRegionPoint(
    mut region: *mut GpRegion,
    mut x: REAL,
    mut y: REAL,
    mut graphics: *mut GpGraphics,
    mut res: *mut BOOL,
) -> GpStatus {
    let mut hrgn: HRGN = core::ptr::null_mut::<HRGN__>();
    let mut stat: GpStatus = Ok_0;
    let mut min_x: REAL = 0.0;
    let mut min_y: REAL = 0.0;
    let mut max_x: REAL = 0.0;
    let mut max_y: REAL = 0.0;
    let mut empty: BOOL = 0;
    let mut infinite: BOOL = 0;
    WINE_TRACE!("(%p, %.2f, %.2f, %p, %p)\n", region, x as core::ffi::c_double, y as core::ffi::c_double, graphics, res);
    if region.is_null() || res.is_null() {
        return InvalidParameter;
    }

    x = gdip_round(x) as REAL;
    y = gdip_round(y) as REAL;

    /* Check for cases where we can skip quantization. */
    get_region_bounding_box(
        &raw mut (*region).node,
        &raw mut min_x,
        &raw mut min_y,
        &raw mut max_x,
        &raw mut max_y,
        &raw mut empty,
        &raw mut infinite,
    );
    if empty != 0 || x < min_x || y < min_y || x > max_x || y > max_y {
        *res = infinite;
        return Ok_0;
    }

    stat = GdipGetRegionHRgn(region, core::ptr::null_mut::<GpGraphics>(), &raw mut hrgn);
    if stat as core::ffi::c_uint != Ok_0 as core::ffi::c_int as core::ffi::c_uint {
        return stat;
    }

    /* infinite */
    if hrgn.is_null() {
        *res = TRUE as BOOL;
        return Ok_0;
    }

    *res = PtInRegion(hrgn, x as core::ffi::c_int, y as core::ffi::c_int);

    DeleteObject(hrgn as HGDIOBJ);

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipIsVisibleRegionPointI(
    region: *mut GpRegion,
    x: INT,
    y: INT,
    graphics: *mut GpGraphics,
    res: *mut BOOL,
) -> GpStatus {
    return GdipIsVisibleRegionPoint(region, x as REAL, y as REAL, graphics, res);
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetEmpty(region: *mut GpRegion) -> GpStatus {
    let mut stat: GpStatus;

    if region.is_null() {
        return InvalidParameter;
    }

    delete_element(core::ptr::addr_of_mut!((*region).node));
    stat = init_region(region, RegionDataEmptyRect);

    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetInfinite(region: *mut GpRegion) -> GpStatus {
    let mut stat: GpStatus;
    WINE_TRACE!("%p\n", region);
    if region.is_null() {
        return InvalidParameter;
    }
    delete_element(core::ptr::addr_of_mut!((*region).node));
    stat = init_region(region, RegionDataInfiniteRect);

    return stat;
}

unsafe extern "C" fn transform_region_element(
    element: *mut region_element,
    matrix: *mut GpMatrix,
) -> GpStatus {
    let mut stat: GpStatus = Ok_0;
    // 0 = RegionDataRect (falls through to path), 1 = RegionDataPath, 2 = default, others return Ok_0
    let mut at: u8 = match (*element).type_ {
        268435458 | 268435459 => return Ok_0,
        268435456 => 0,
        268435457 => 1,
        _ => 2,
    };
    loop {
        match at {
            0 => {
                let mut new_region: *mut GpRegion = ::core::ptr::null_mut::<GpRegion>();
                let mut path: *mut GpPath = ::core::ptr::null_mut::<GpPath>();
                if (*matrix).matrix[1 as usize] == 0.0
                    && (*matrix).matrix[2 as usize] == 0.0
                {
                    let mut points: [GpPointF; 2] =
                        [PointF { X: 0., Y: 0. }; 2];

                    points[0 as usize].X = (*element).elementdata.rect.X;
                    points[0 as usize].Y = (*element).elementdata.rect.Y;
                    points[1 as usize].X =
                        (*element).elementdata.rect.X + (*element).elementdata.rect.Width;
                    points[1 as usize].Y =
                        (*element).elementdata.rect.Y + (*element).elementdata.rect.Height;

                    stat = GdipTransformMatrixPoints(
                        matrix,
                        core::ptr::addr_of_mut!(points) as *mut GpPointF,
                        2 as INT,
                    );
                    if stat != Ok_0 {
                        return stat;
                    }

                    if points[0 as usize].X
                        > points[1 as usize].X
                    {
                        let mut temp: REAL = 0.;
                        temp = points[0 as usize].X;
                        points[0 as usize].X =
                            points[1 as usize].X;
                        points[1 as usize].X = temp;
                    }

                    if points[0 as usize].Y
                        > points[1 as usize].Y
                    {
                        let mut temp_0: REAL = 0.;
                        temp_0 = points[0 as usize].Y;
                        points[0 as usize].Y =
                            points[1 as usize].Y;
                        points[1 as usize].Y = temp_0;
                    }

                    (*element).elementdata.rect.X = points[0 as usize].X;
                    (*element).elementdata.rect.Y = points[0 as usize].Y;
                    (*element).elementdata.rect.Width = points[1 as usize].X
                        - points[0 as usize].X;
                    (*element).elementdata.rect.Height = points[1 as usize].Y
                        - points[0 as usize].Y;
                    return Ok_0;
                }

                /* We can't rotate/shear a rectangle, so convert it to a path. */
                stat = GdipCreatePath(FillModeAlternate, core::ptr::addr_of_mut!(path));
                if stat == Ok_0 {
                    stat = GdipAddPathRectangle(
                        path,
                        (*element).elementdata.rect.X,
                        (*element).elementdata.rect.Y,
                        (*element).elementdata.rect.Width,
                        (*element).elementdata.rect.Height,
                    );

                    if stat == Ok_0 {
                        stat = GdipCreateRegionPath(
                            path,
                            core::ptr::addr_of_mut!(new_region),
                        );
                    }

                    GdipDeletePath(path);
                }

                if stat == Ok_0 {
                    /* Steal the element from the created region. */
                    memcpy(
                        element as *mut core::ffi::c_void,
                        core::ptr::addr_of_mut!((*new_region).node) as *const core::ffi::c_void,
                        core::mem::size_of::<region_element>() as usize,
                    );
                    free(new_region as *mut core::ffi::c_void);
                } else {
                    return stat;
                }
                /* Fall-through to do the actual conversion. */
                at = 1;
                continue;
            }
            1 => {
                if (*(*element).elementdata.path).pathdata.Count == 0 {
                    return Ok_0;
                }

                stat = GdipTransformMatrixPoints(
                    matrix,
                    (*(*element).elementdata.path).pathdata.Points as *mut GpPointF,
                    (*(*element).elementdata.path).pathdata.Count,
                );
                return stat;
            }
            _ => {
                stat = transform_region_element(
                    (*element).elementdata.combine.left as *mut region_element,
                    matrix,
                );
                if stat == Ok_0 {
                    stat = transform_region_element(
                        (*element).elementdata.combine.right as *mut region_element,
                        matrix,
                    );
                }
                return stat;
            }
        }
    }
}

#[no_mangle]
pub unsafe extern "system" fn GdipTransformRegion(region: *mut GpRegion, matrix: *mut GpMatrix) -> GpStatus {
    if region.is_null() || matrix.is_null() {
        return InvalidParameter;
    }

    return transform_region_element(core::ptr::addr_of_mut!((*region).node), matrix);
}

unsafe extern "C" fn translate_region_element(element: *mut region_element, dx: REAL, dy: REAL) {
    let mut i: INT = 0;
    match (*element).type_ {
        268435458 | 268435459 => {
            return;
        }
        268435456 => {
            (*element).elementdata.rect.X += dx;
            (*element).elementdata.rect.Y += dy;
            return;
        }
        268435457 => {
            i = 0;
            while i < (*(*element).elementdata.path).pathdata.Count {
                (*(*(*element).elementdata.path).pathdata.Points.offset(i as isize)).X += dx;
                (*(*(*element).elementdata.path).pathdata.Points.offset(i as isize)).Y += dy;
                i += 1;
            }
            return;
        }
        _ => {
            translate_region_element(
                (*element).elementdata.combine.left as *mut region_element,
                dx,
                dy,
            );
            translate_region_element(
                (*element).elementdata.combine.right as *mut region_element,
                dx,
                dy,
            );
            return;
        }
    }
}

#[no_mangle]
pub unsafe extern "system" fn GdipTranslateRegion(region: *mut GpRegion, dx: REAL, dy: REAL) -> GpStatus {
    if region.is_null() {
        return InvalidParameter;
    }

    translate_region_element(core::ptr::addr_of_mut!((*region).node), dx, dy);

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipTranslateRegionI(region: *mut GpRegion, dx: INT, dy: INT) -> GpStatus {
    WINE_TRACE!("(%p, %d, %d)\n", region, dx, dy);
    return GdipTranslateRegion(region, dx as REAL, dy as REAL);
}

unsafe extern "C" fn get_region_scans_data(region: *mut GpRegion, matrix: *mut GpMatrix, data: *mut LPRGNDATA) -> GpStatus {
    let mut region_copy: *mut GpRegion = core::ptr::null_mut();
    let mut stat: GpStatus = Ok_0;
    let mut hrgn: HRGN = core::ptr::null_mut();
    let mut data_size: DWORD = 0;

    stat = GdipCloneRegion(region, core::ptr::addr_of_mut!(region_copy));

    if stat == Ok_0 {
        stat = GdipTransformRegion(region_copy, matrix);

        if stat == Ok_0 {
            stat = GdipGetRegionHRgn(region_copy, core::ptr::null_mut(), core::ptr::addr_of_mut!(hrgn));
        }

        if stat == Ok_0 {
            if !hrgn.is_null() {
                data_size = GetRegionData(hrgn, 0 as DWORD, core::ptr::null_mut()) as DWORD;

                *data = malloc(data_size as usize) as LPRGNDATA;

                if !(*data).is_null() {
                    GetRegionData(hrgn, data_size, *data);
                } else {
                    stat = OutOfMemory;
                }

                DeleteObject(hrgn as HGDIOBJ);
            } else {
                data_size = (core::mem::size_of::<RGNDATAHEADER>() as usize)
                    .wrapping_add(core::mem::size_of::<RECT>() as usize) as DWORD;

                *data = calloc(1 as usize, data_size as usize) as LPRGNDATA;

                if !(*data).is_null() {
                    (**data).rdh.dwSize = core::mem::size_of::<RGNDATAHEADER>() as DWORD;
                    (**data).rdh.iType = RDH_RECTANGLES as DWORD;
                    (**data).rdh.nCount = 1 as DWORD;
                    (**data).rdh.nRgnSize = core::mem::size_of::<RECT>() as DWORD;
                    (**data).rdh.rcBound.top = -(0x400000 as ::core::ffi::c_int) as LONG;
                    (**data).rdh.rcBound.left = (**data).rdh.rcBound.top;
                    (**data).rdh.rcBound.bottom = 0x400000 as ::core::ffi::c_int as LONG;
                    (**data).rdh.rcBound.right = (**data).rdh.rcBound.bottom;

                    memcpy(
                        core::ptr::addr_of_mut!((**data).Buffer) as *mut ::core::ffi::c_void,
                        core::ptr::addr_of_mut!((**data).rdh.rcBound) as *const ::core::ffi::c_void,
                        core::mem::size_of::<RECT>() as usize,
                    );
                } else {
                    stat = OutOfMemory;
                }
            }
        }

        GdipDeleteRegion(region_copy);
    }

    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetRegionScansCount(
    region: *mut GpRegion,
    count: *mut UINT,
    matrix: *mut GpMatrix,
) -> GpStatus {
    let mut stat: GpStatus;
    let mut data: LPRGNDATA = core::ptr::null_mut();

    if region.is_null() || count.is_null() || matrix.is_null() {
        return InvalidParameter;
    }

    stat = get_region_scans_data(region, matrix, core::ptr::addr_of_mut!(data));

    if stat == Ok_0 {
        *count = (*data).rdh.nCount;
        free(data as *mut core::ffi::c_void);
    }

    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetRegionScansI(
    region: *mut GpRegion,
    scans: *mut GpRect,
    count: *mut INT,
    matrix: *mut GpMatrix,
) -> GpStatus {
    let mut stat: GpStatus = Ok_0;
    let mut i: DWORD = 0;
    let mut data: LPRGNDATA = core::ptr::null_mut();
    let mut rects: *mut RECT = core::ptr::null_mut();

    if region.is_null() || count.is_null() || matrix.is_null() {
        return InvalidParameter;
    }

    stat = get_region_scans_data(region, matrix, core::ptr::addr_of_mut!(data));

    if stat == Ok_0 {
        *count = (*data).rdh.nCount as INT;
        rects = core::ptr::addr_of_mut!((*data).Buffer) as *mut RECT;

        if !scans.is_null() {
            while i < (*data).rdh.nCount {
                (*scans.offset(i as isize)).X = (*rects.offset(i as isize)).left as INT;
                (*scans.offset(i as isize)).Y = (*rects.offset(i as isize)).top as INT;
                (*scans.offset(i as isize)).Width =
                    ((*rects.offset(i as isize)).right - (*rects.offset(i as isize)).left) as INT;
                (*scans.offset(i as isize)).Height =
                    ((*rects.offset(i as isize)).bottom - (*rects.offset(i as isize)).top) as INT;
                i = i.wrapping_add(1);
            }
        }

        free(data as *mut core::ffi::c_void);
    }

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetRegionScans(
    region: *mut GpRegion,
    scans: *mut GpRectF,
    count: *mut INT,
    matrix: *mut GpMatrix,
) -> GpStatus {
    let mut stat: GpStatus;
    let mut i: DWORD;
    let mut data: LPRGNDATA = core::ptr::null_mut();
    let mut rects: *mut RECT;

    if region.is_null() || count.is_null() || matrix.is_null() {
        return InvalidParameter;
    }

    stat = get_region_scans_data(region, matrix, core::ptr::addr_of_mut!(data));

    if stat == Ok_0 {
        *count = (*data).rdh.nCount as INT;
        rects = core::ptr::addr_of_mut!((*data).Buffer) as *mut RECT;

        if !scans.is_null() {
            i = 0;
            while i < (*data).rdh.nCount {
                (*scans.offset(i as isize)).X = (*rects.offset(i as isize)).left as REAL;
                (*scans.offset(i as isize)).Y = (*rects.offset(i as isize)).top as REAL;
                (*scans.offset(i as isize)).Width =
                    ((*rects.offset(i as isize)).right - (*rects.offset(i as isize)).left) as REAL;
                (*scans.offset(i as isize)).Height =
                    ((*rects.offset(i as isize)).bottom - (*rects.offset(i as isize)).top) as REAL;
                i = i.wrapping_add(1);
            }
        }

        free(data as *mut core::ffi::c_void);
    }

    return Ok_0;
}
