use crate::gdiplus::graphicspath::GdipAddPathPolygon;
use crate::gdiplus::graphics::GdipBeginContainer2;
use crate::gdiplus::customlinecap::GdipCreateAdjustableArrowCap;
use crate::gdiplus::image::GdipCreateBitmapFromScan0;
use crate::gdiplus::image::GdipCreateBitmapFromStream;
use crate::gdiplus::customlinecap::GdipCreateCustomLineCap;
use crate::gdiplus::font::GdipCreateFont;
use crate::gdiplus::font::GdipCreateFontFamilyFromName;
use crate::gdiplus::brush::GdipCreateHatchBrush;
use crate::gdiplus::imageattributes::GdipCreateImageAttributes;
use crate::gdiplus::brush::GdipCreateLineBrushFromRect;
use crate::gdiplus::matrix::GdipCreateMatrix;
use crate::gdiplus::matrix::GdipCreateMatrix3;
use crate::gdiplus::graphicspath::GdipCreatePath;
use crate::gdiplus::graphicspath::GdipCreatePath2;
use crate::gdiplus::brush::GdipCreateSolidFill;
use crate::gdiplus::graphics::GdipCreateStreamOnFile;
use crate::gdiplus::brush::GdipCreateTexture;
use crate::gdiplus::brush::GdipDeleteBrush;
use crate::gdiplus::customlinecap::GdipDeleteCustomLineCap;
use crate::gdiplus::font::GdipDeleteFont;
use crate::gdiplus::font::GdipDeleteFontFamily;
use crate::gdiplus::graphics::GdipDeleteGraphics;
use crate::gdiplus::matrix::GdipDeleteMatrix;
use crate::gdiplus::graphicspath::GdipDeletePath;
use crate::gdiplus::image::GdipDisposeImage;
use crate::gdiplus::imageattributes::GdipDisposeImageAttributes;
use crate::gdiplus::graphics::GdipDrawArc;
use crate::gdiplus::graphics::GdipDrawArcI;
use crate::gdiplus::graphics::GdipDrawDriverString;
use crate::gdiplus::graphics::GdipDrawEllipse;
use crate::gdiplus::graphics::GdipDrawEllipseI;
use crate::gdiplus::graphics::GdipDrawImagePointsRect;
use crate::gdiplus::graphics::GdipDrawImageRectRectI;
use crate::gdiplus::graphics::GdipDrawPath;
use crate::gdiplus::graphics::GdipDrawPie;
use crate::gdiplus::graphics::GdipDrawPieI;
use crate::gdiplus::graphics::GdipDrawRectangles;
use crate::gdiplus::graphics::GdipEndContainer;
use crate::gdiplus::graphics::GdipFillClosedCurve2;
use crate::gdiplus::graphics::GdipFillEllipse;
use crate::gdiplus::graphics::GdipFillEllipseI;
use crate::gdiplus::graphics::GdipFillPath;
use crate::gdiplus::graphics::GdipFillPie;
use crate::gdiplus::graphics::GdipFillPieI;
use crate::gdiplus::graphics::GdipFillRectangles;
use crate::gdiplus::graphics::GdipFillRegion;
use crate::gdiplus::graphics::GdipGetClip;
use crate::gdiplus::graphics::GdipGetDC;
use crate::gdiplus::font::GdipGetFontStyle;
use crate::gdiplus::font::GdipGetGenericFontFamilySansSerif;
use crate::gdiplus::image::GdipGetImageGraphicsContext;
use crate::gdiplus::graphics::GdipGraphicsClear;
use crate::gdiplus::matrix::GdipIsMatrixIdentity;
use crate::gdiplus::image::GdipLoadImageFromStream;
use crate::gdiplus::matrix::GdipMultiplyMatrix;
use crate::gdiplus::graphics::GdipReleaseDC;
use crate::gdiplus::graphics::GdipResetWorldTransform;
use crate::gdiplus::graphics::GdipRestoreGraphics;
use crate::gdiplus::matrix::GdipRotateMatrix;
use crate::gdiplus::graphics::GdipSaveGraphics;
use crate::gdiplus::matrix::GdipScaleMatrix;
use crate::gdiplus::customlinecap::GdipSetAdjustableArrowCapMiddleInset;
use crate::gdiplus::graphics::GdipSetCompositingMode;
use crate::gdiplus::graphics::GdipSetCompositingQuality;
use crate::gdiplus::customlinecap::GdipSetCustomLineCapStrokeCaps;
use crate::gdiplus::customlinecap::GdipSetCustomLineCapStrokeJoin;
use crate::gdiplus::customlinecap::GdipSetCustomLineCapWidthScale;
use crate::gdiplus::imageattributes::GdipSetImageAttributesWrapMode;
use crate::gdiplus::image::GdipSetImagePalette;
use crate::gdiplus::graphics::GdipSetInterpolationMode;
use crate::gdiplus::brush::GdipSetLineBlend;
use crate::gdiplus::brush::GdipSetLinePresetBlend;
use crate::gdiplus::brush::GdipSetLineTransform;
use crate::gdiplus::matrix::GdipSetMatrixElements;
use crate::gdiplus::graphics::GdipSetPageScale;
use crate::gdiplus::graphics::GdipSetPageUnit;
use crate::gdiplus::graphics::GdipSetPixelOffsetMode;
use crate::gdiplus::graphics::GdipSetRenderingOrigin;
use crate::gdiplus::graphics::GdipSetSmoothingMode;
use crate::gdiplus::graphics::GdipSetTextRenderingHint;
use crate::gdiplus::brush::GdipSetTextureTransform;
use crate::gdiplus::graphics::GdipSetWorldTransform;
use crate::gdiplus::graphics::GdipTransformPoints;
use crate::gdiplus::matrix::GdipTranslateMatrix;
use crate::gdiplus::gdiplus::debugstr_rectf;
use crate::gdiplus::image::encode_image_png;
use crate::gdiplus::graphics::get_graphics_transform;
use crate::gdiplus::graphics::graphics_from_image;
use crate::gdiplus::gdiplus::hresult_to_status;
use crate::gdiplus::gdiplus::units_to_pixels;
use crate::gdiplus::graphicspath::write_path_data;
use crate::prelude::*;
use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
pub type EmfPlusARGB = ARGB;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusPointF {
    pub X: f32,
    pub Y: f32,
}
pub type PEmfPlusPointF = *mut EmfPlusPointF;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusRecordHeader {
    pub Type: u16,
    pub Flags: u16,
    pub Size: u32,
    pub DataSize: u32,
}
pub type PEmfPlusRecordHeader = *mut EmfPlusRecordHeader;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusHeader {
    pub Header: EmfPlusRecordHeader,
    pub Version: u32,
    pub EmfPlusFlags: u32,
    pub LogicalDpiX: u32,
    pub LogicalDpiY: u32,
}
pub type PEmfPlusHeader = *mut EmfPlusHeader;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusClear {
    pub Header: EmfPlusRecordHeader,
    pub Color: u32,
}
pub type PEmfPlusClear = *mut EmfPlusClear;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusFillRects {
    pub Header: EmfPlusRecordHeader,
    pub BrushID: u32,
    pub Count: u32,
}
pub type PEmfPlusFillRects = *mut EmfPlusFillRects;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusSetClipRect {
    pub Header: EmfPlusRecordHeader,
    pub ClipRect: GpRectF,
}
pub type PEmfPlusSetClipRect = *mut EmfPlusSetClipRect;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusSetPageTransform {
    pub Header: EmfPlusRecordHeader,
    pub PageScale: f32,
}
pub type PEmfPlusSetPageTransform = *mut EmfPlusSetPageTransform;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusRect {
    pub X: i16,
    pub Y: i16,
    pub Width: i16,
    pub Height: i16,
}
pub type PEmfPlusRect = *mut EmfPlusRect;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusSetWorldTransform {
    pub Header: EmfPlusRecordHeader,
    pub MatrixData: [f32; 6],
}
pub type PEmfPlusSetWorldTransform = *mut EmfPlusSetWorldTransform;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusScaleWorldTransform {
    pub Header: EmfPlusRecordHeader,
    pub Sx: f32,
    pub Sy: f32,
}
pub type PEmfPlusScaleWorldTransform = *mut EmfPlusScaleWorldTransform;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusMultiplyWorldTransform {
    pub Header: EmfPlusRecordHeader,
    pub MatrixData: [f32; 6],
}
pub type PEmfPlusMultiplyWorldTransform = *mut EmfPlusMultiplyWorldTransform;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusRotateWorldTransform {
    pub Header: EmfPlusRecordHeader,
    pub Angle: f32,
}
pub type PEmfPlusRotateWorldTransform = *mut EmfPlusRotateWorldTransform;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusTranslateWorldTransform {
    pub Header: EmfPlusRecordHeader,
    pub dx: f32,
    pub dy: f32,
}
pub type PEmfPlusTranslateWorldTransform = *mut EmfPlusTranslateWorldTransform;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusBeginContainer {
    pub Header: EmfPlusRecordHeader,
    pub DestRect: GpRectF,
    pub SrcRect: GpRectF,
    pub StackIndex: u32,
}
pub type PEmfPlusBeginContainer = *mut EmfPlusBeginContainer;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusContainerRecord {
    pub Header: EmfPlusRecordHeader,
    pub StackIndex: u32,
}
pub type PEmfPlusContainerRecord = *mut EmfPlusContainerRecord;

pub const BEGIN_CONTAINER: i32 = 0;
pub const SAVE_GRAPHICS: i32 = 1;
pub type container_type = i32;

#[repr(C)]
pub struct container {
    pub entry: list,
    pub id: u32,
    pub type_: container_type,
    pub state: GraphicsContainer,
    pub world_transform: GpMatrix,
    pub page_unit: GpUnit,
    pub page_scale: f32,
    pub clip: *mut GpRegion,
}
pub type PContainer = *mut container;

pub const PenDataTransform: u32 = 0x0001;
pub const PenDataStartCap: u32 = 0x0002;
pub const PenDataEndCap: u32 = 0x0004;
pub const PenDataJoin: u32 = 0x0008;
pub const PenDataMiterLimit: u32 = 0x0010;
pub const PenDataLineStyle: u32 = 0x0020;
pub const PenDataDashedLineCap: u32 = 0x0040;
pub const PenDataDashedLineOffset: u32 = 0x0080;
pub const PenDataDashedLine: u32 = 0x0100;
pub const PenDataNonCenter: u32 = 0x0200;
pub const PenDataCompoundLine: u32 = 0x0400;
pub const PenDataCustomStartCap: u32 = 0x0800;
pub const PenDataCustomEndCap: u32 = 0x1000;

pub const CustomLineCapDataFillPath: u32 = 0x1;
pub const CustomLineCapDataLinePath: u32 = 0x2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusTransformMatrix {
    pub TransformMatrix: [f32; 6],
}
pub type PEmfPlusTransformMatrix = *mut EmfPlusTransformMatrix;

pub const LineStyleSolid: i32 = 0;
pub const LineStyleDash: i32 = 1;
pub const LineStyleDot: i32 = 2;
pub const LineStyleDashDot: i32 = 3;
pub const LineStyleDashDotDot: i32 = 4;
pub const LineStyleCustom: i32 = 5;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusDashedLineData {
    pub DashedLineDataSize: u32,
    pub data: [u8; 1],
}
pub type PEmfPlusDashedLineData = *mut EmfPlusDashedLineData;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusCompoundLineData {
    pub CompoundLineDataSize: u32,
    pub data: [u8; 1],
}
pub type PEmfPlusCompoundLineData = *mut EmfPlusCompoundLineData;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusCustomStartCapData {
    pub CustomStartCapSize: u32,
    pub data: [u8; 1],
}
pub type PEmfPlusCustomStartCapData = *mut EmfPlusCustomStartCapData;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusCustomEndCapData {
    pub CustomEndCapSize: u32,
    pub data: [u8; 1],
}
pub type PEmfPlusCustomEndCapData = *mut EmfPlusCustomEndCapData;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusPenData {
    pub PenDataFlags: u32,
    pub PenUnit: u32,
    pub PenWidth: f32,
    pub OptionalData: [u8; 1],
}
pub type PEmfPlusPenData = *mut EmfPlusPenData;

pub const BrushDataPath: u32 = 1 << 0;
pub const BrushDataTransform: u32 = 1 << 1;
pub const BrushDataPresetColors: u32 = 1 << 2;
pub const BrushDataBlendFactorsH: u32 = 1 << 3;
pub const BrushDataBlendFactorsV: u32 = 1 << 4;
pub const BrushDataFocusScales: u32 = 1 << 6;
pub const BrushDataIsGammaCorrected: u32 = 1 << 7;
pub const BrushDataDoNotTransform: u32 = 1 << 8;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusSolidBrushData {
    pub SolidColor: EmfPlusARGB,
}
pub type PEmfPlusSolidBrushData = *mut EmfPlusSolidBrushData;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusHatchBrushData {
    pub HatchStyle: u32,
    pub ForeColor: EmfPlusARGB,
    pub BackColor: EmfPlusARGB,
}
pub type PEmfPlusHatchBrushData = *mut EmfPlusHatchBrushData;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusTextureBrushData {
    pub BrushDataFlags: u32,
    pub WrapMode: i32,
    pub OptionalData: [u8; 1],
}
pub type PEmfPlusTextureBrushData = *mut EmfPlusTextureBrushData;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusRectF {
    pub X: f32,
    pub Y: f32,
    pub Width: f32,
    pub Height: f32,
}
pub type PEmfPlusRectF = *mut EmfPlusRectF;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusLinearGradientBrushData {
    pub BrushDataFlags: u32,
    pub WrapMode: i32,
    pub RectF: EmfPlusRectF,
    pub StartColor: EmfPlusARGB,
    pub EndColor: EmfPlusARGB,
    pub Reserved1: u32,
    pub Reserved2: u32,
    pub OptionalData: [u8; 1],
}
pub type PEmfPlusLinearGradientBrushData = *mut EmfPlusLinearGradientBrushData;

#[repr(C)]
#[derive(Clone, Copy)]
pub union EmfPlusBrushBrushData {
    pub solid: EmfPlusSolidBrushData,
    pub hatch: EmfPlusHatchBrushData,
    pub texture: EmfPlusTextureBrushData,
    pub lineargradient: EmfPlusLinearGradientBrushData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusBrush {
    pub Version: u32,
    pub Type: u32,
    pub BrushData: EmfPlusBrushBrushData,
}
pub type PEmfPlusBrush = *mut EmfPlusBrush;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusCustomLineCapArrowData {
    pub Width: f32,
    pub Height: f32,
    pub MiddleInset: f32,
    pub FillState: i32,
    pub LineStartCap: u32,
    pub LineEndCap: u32,
    pub LineJoin: u32,
    pub LineMiterLimit: f32,
    pub WidthScale: f32,
    pub FillHotSpot: EmfPlusPointF,
    pub LineHotSpot: EmfPlusPointF,
}
pub type PEmfPlusCustomLineCapArrowData = *mut EmfPlusCustomLineCapArrowData;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusPath {
    pub Version: u32,
    pub PathPointCount: u32,
    pub PathPointFlags: u32,
    pub data: [u8; 1],
}
pub type PEmfPlusPath = *mut EmfPlusPath;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusCustomLineCapDataFillPath {
    pub FillPathLength: i32,
    pub FillPath: [u8; 1],
}
pub type PEmfPlusCustomLineCapDataFillPath = *mut EmfPlusCustomLineCapDataFillPath;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusCustomLineCapDataLinePath {
    pub LinePathLength: i32,
    pub LinePath: [u8; 1],
}
pub type PEmfPlusCustomLineCapDataLinePath = *mut EmfPlusCustomLineCapDataLinePath;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusCustomLineCapData {
    pub CustomLineCapDataFlags: u32,
    pub BaseCap: u32,
    pub BaseInset: f32,
    pub StrokeStartCap: u32,
    pub StrokeEndCap: u32,
    pub StrokeJoin: u32,
    pub StrokeMiterLimit: f32,
    pub WidthScale: f32,
    pub FillHotSpot: EmfPlusPointF,
    pub LineHotSpot: EmfPlusPointF,
    pub OptionalData: [u8; 1],
}
pub type PEmfPlusCustomLineCapData = *mut EmfPlusCustomLineCapData;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusCustomLineCap {
    pub Version: u32,
    pub Type: u32,
    pub CustomLineCapData: [u8; 1],
}
pub type PEmfPlusCustomLineCap = *mut EmfPlusCustomLineCap;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusPen {
    pub Version: u32,
    pub Type: u32,
    pub data: [u8; 1],
}
pub type PEmfPlusPen = *mut EmfPlusPen;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusRegionNodePath {
    pub RegionNodePathLength: u32,
    pub RegionNodePath: EmfPlusPath,
}
pub type PEmfPlusRegionNodePath = *mut EmfPlusRegionNodePath;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusRegion {
    pub Version: u32,
    pub RegionNodeCount: u32,
    pub RegionNode: [u8; 1],
}
pub type PEmfPlusRegion = *mut EmfPlusRegion;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusPalette {
    pub PaletteStyleFlags: u32,
    pub PaletteCount: u32,
    pub PaletteEntries: [u8; 1],
}
pub type PEmfPlusPalette = *mut EmfPlusPalette;

pub const BitmapDataTypePixel: i32 = 0;
pub const BitmapDataTypeCompressed: i32 = 1;
pub type BitmapDataType = i32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusBitmap {
    pub Width: u32,
    pub Height: u32,
    pub Stride: u32,
    pub PixelFormat: u32,
    pub Type: u32,
    pub BitmapData: [u8; 1],
}
pub type PEmfPlusBitmap = *mut EmfPlusBitmap;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusMetafile {
    pub Type: u32,
    pub MetafileDataSize: u32,
    pub MetafileData: [u8; 1],
}
pub type PEmfPlusMetafile = *mut EmfPlusMetafile;

pub const ImageDataTypeUnknown: i32 = 0;
pub const ImageDataTypeBitmap: i32 = 1;
pub const ImageDataTypeMetafile: i32 = 2;
pub type ImageDataType = i32;

#[repr(C)]
#[derive(Clone, Copy)]
pub union EmfPlusImageImageData {
    pub bitmap: EmfPlusBitmap,
    pub metafile: EmfPlusMetafile,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusImage {
    pub Version: u32,
    pub Type: ImageDataType,
    pub ImageData: EmfPlusImageImageData,
}
pub type PEmfPlusImage = *mut EmfPlusImage;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusImageAttributes {
    pub Version: u32,
    pub Reserved1: u32,
    pub WrapMode: u32,
    pub ClampColor: EmfPlusARGB,
    pub ObjectClamp: u32,
    pub Reserved2: u32,
}
pub type PEmfPlusImageAttributes = *mut EmfPlusImageAttributes;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusFont {
    pub Version: u32,
    pub EmSize: f32,
    pub SizeUnit: u32,
    pub FontStyleFlags: u32,
    pub Reserved: u32,
    pub Length: u32,
    pub FamilyName: [u16; 1],
}
pub type PEmfPlusFont = *mut EmfPlusFont;

#[repr(C)]
#[derive(Clone, Copy)]
pub union EmfPlusObjectObjectData {
    pub brush: EmfPlusBrush,
    pub pen: EmfPlusPen,
    pub path: EmfPlusPath,
    pub region: EmfPlusRegion,
    pub image: EmfPlusImage,
    pub image_attributes: EmfPlusImageAttributes,
    pub font: EmfPlusFont,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusObject {
    pub Header: EmfPlusRecordHeader,
    pub ObjectData: EmfPlusObjectObjectData,
}
pub type PEmfPlusObject = *mut EmfPlusObject;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusPointR7 {
    pub X: u8,
    pub Y: u8,
}
pub type PEmfPlusPointR7 = *mut EmfPlusPointR7;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusPoint {
    pub X: i16,
    pub Y: i16,
}
pub type PEmfPlusPoint = *mut EmfPlusPoint;

#[repr(C)]
#[derive(Clone, Copy)]
pub union EmfPlusDrawImageRectData {
    pub rect: EmfPlusRect,
    pub rectF: EmfPlusRectF,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusDrawImage {
    pub Header: EmfPlusRecordHeader,
    pub ImageAttributesID: u32,
    pub SrcUnit: u32,
    pub SrcRect: EmfPlusRectF,
    pub RectData: EmfPlusDrawImageRectData,
}
pub type PEmfPlusDrawImage = *mut EmfPlusDrawImage;

#[repr(C)]
#[derive(Clone, Copy)]
pub union EmfPlusDrawImagePointsPointData {
    pub pointsR: [EmfPlusPointR7; 3],
    pub points: [EmfPlusPoint; 3],
    pub pointsF: [EmfPlusPointF; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusDrawImagePoints {
    pub Header: EmfPlusRecordHeader,
    pub ImageAttributesID: u32,
    pub SrcUnit: u32,
    pub SrcRect: EmfPlusRectF,
    pub count: u32,
    pub PointData: EmfPlusDrawImagePointsPointData,
}
pub type PEmfPlusDrawImagePoints = *mut EmfPlusDrawImagePoints;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusDrawPath {
    pub Header: EmfPlusRecordHeader,
    pub PenId: u32,
}
pub type PEmfPlusDrawPath = *mut EmfPlusDrawPath;

#[repr(C)]
#[derive(Clone, Copy)]
pub union EmfPlusDrawArcRectData {
    pub rect: EmfPlusRect,
    pub rectF: EmfPlusRectF,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusDrawArc {
    pub Header: EmfPlusRecordHeader,
    pub StartAngle: f32,
    pub SweepAngle: f32,
    pub RectData: EmfPlusDrawArcRectData,
}
pub type PEmfPlusDrawArc = *mut EmfPlusDrawArc;

#[repr(C)]
#[derive(Clone, Copy)]
pub union EmfPlusDrawEllipseRectData {
    pub rect: EmfPlusRect,
    pub rectF: EmfPlusRectF,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusDrawEllipse {
    pub Header: EmfPlusRecordHeader,
    pub RectData: EmfPlusDrawEllipseRectData,
}
pub type PEmfPlusDrawEllipse = *mut EmfPlusDrawEllipse;

#[repr(C)]
#[derive(Clone, Copy)]
pub union EmfPlusDrawPieRectData {
    pub rect: EmfPlusRect,
    pub rectF: EmfPlusRectF,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusDrawPie {
    pub Header: EmfPlusRecordHeader,
    pub StartAngle: f32,
    pub SweepAngle: f32,
    pub RectData: EmfPlusDrawPieRectData,
}
pub type PEmfPlusDrawPie = *mut EmfPlusDrawPie;

#[repr(C)]
#[derive(Clone, Copy)]
pub union EmfPlusDrawRectsRectData {
    pub rect: [EmfPlusRect; 1],
    pub rectF: [EmfPlusRectF; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusDrawRects {
    pub Header: EmfPlusRecordHeader,
    pub Count: u32,
    pub RectData: EmfPlusDrawRectsRectData,
}
pub type PEmfPlusDrawRects = *mut EmfPlusDrawRects;

#[repr(C)]
#[derive(Clone, Copy)]
pub union EmfPlusFillPathData {
    pub BrushId: u32,
    pub Color: EmfPlusARGB,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusFillPath {
    pub Header: EmfPlusRecordHeader,
    pub data: EmfPlusFillPathData,
}
pub type PEmfPlusFillPath = *mut EmfPlusFillPath;

#[repr(C)]
#[derive(Clone, Copy)]
pub union EmfPlusFillClosedCurvePointData {
    pub pointsR: [EmfPlusPointR7; 1],
    pub points: [EmfPlusPoint; 1],
    pub pointsF: [EmfPlusPointF; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusFillClosedCurve {
    pub Header: EmfPlusRecordHeader,
    pub BrushId: u32,
    pub Tension: f32,
    pub Count: u32,
    pub PointData: EmfPlusFillClosedCurvePointData,
}
pub type PEmfPlusFillClosedCurve = *mut EmfPlusFillClosedCurve;

#[repr(C)]
#[derive(Clone, Copy)]
pub union EmfPlusFillEllipseRectData {
    pub rect: EmfPlusRect,
    pub rectF: EmfPlusRectF,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusFillEllipse {
    pub Header: EmfPlusRecordHeader,
    pub BrushId: u32,
    pub RectData: EmfPlusFillEllipseRectData,
}
pub type PEmfPlusFillEllipse = *mut EmfPlusFillEllipse;

#[repr(C)]
#[derive(Clone, Copy)]
pub union EmfPlusFillPieRectData {
    pub rect: EmfPlusRect,
    pub rectF: EmfPlusRectF,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusFillPie {
    pub Header: EmfPlusRecordHeader,
    pub BrushId: u32,
    pub StartAngle: f32,
    pub SweepAngle: f32,
    pub RectData: EmfPlusFillPieRectData,
}
pub type PEmfPlusFillPie = *mut EmfPlusFillPie;

#[repr(C)]
#[derive(Clone, Copy)]
pub union EmfPlusDrawDriverStringBrush {
    pub BrushId: u32,
    pub Color: ARGB,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusDrawDriverString {
    pub Header: EmfPlusRecordHeader,
    pub brush: EmfPlusDrawDriverStringBrush,
    pub DriverStringOptionsFlags: u32,
    pub MatrixPresent: u32,
    pub GlyphCount: u32,
    pub VariableData: [u8; 1],
}
pub type PEmfPlusDrawDriverString = *mut EmfPlusDrawDriverString;

#[repr(C)]
#[derive(Clone, Copy)]
pub union EmfPlusFillRegionData {
    pub BrushId: u32,
    pub Color: EmfPlusARGB,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusFillRegion {
    pub Header: EmfPlusRecordHeader,
    pub data: EmfPlusFillRegionData,
}
pub type PEmfPlusFillRegion = *mut EmfPlusFillRegion;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusOffsetClip {
    pub Header: EmfPlusRecordHeader,
    pub dx: f32,
    pub dy: f32,
}
pub type PEmfPlusOffsetClip = *mut EmfPlusOffsetClip;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmfPlusSetRenderingOrigin {
    pub Header: EmfPlusRecordHeader,
    pub x: i32,
    pub y: i32,
}
pub type PEmfPlusSetRenderingOrigin = *mut EmfPlusSetRenderingOrigin;

#[repr(C)]
pub struct enum_metafile_data {
    pub callback: EnumerateMetafileProc,
    pub callback_data: *mut core::ffi::c_void,
    pub metafile: *mut GpMetafile,
}

// Status NotImplemented is 6; this read 5, InsufficientBuffer (metafile winetest lines 1056/1972..).
const NotImplemented: GpStatus = Status_NotImplemented;

unsafe extern "C" fn metafile_free_object_table_entry(metafile: *mut GpMetafile, id: BYTE) {
    let object: *mut emfplus_object = &raw mut (*metafile).objtable[id as usize];

    match (*object).type_ {
        ObjectTypeInvalid => {}
        ObjectTypeBrush => {
            GdipDeleteBrush((*object).u.brush);
        }
        ObjectTypePen => {
            GdipDeletePen((*object).u.pen);
        }
        ObjectTypePath => {
            GdipDeletePath((*object).u.path);
        }
        ObjectTypeRegion => {
            GdipDeleteRegion((*object).u.region);
        }
        ObjectTypeImage => {
            GdipDisposeImage((*object).u.image);
        }
        ObjectTypeFont => {
            GdipDeleteFont((*object).u.font);
        }
        ObjectTypeImageAttributes => {
            GdipDisposeImageAttributes((*object).u.image_attributes);
        }
        _ => {
            FIXME!("not implemented for object type %u.\n", (*object).type_ as u32);
            return;
        }
    }

    (*object).type_ = ObjectTypeInvalid;
    (*object).u.object = core::ptr::null_mut();
}
#[no_mangle]
pub unsafe extern "C" fn METAFILE_Free(metafile: *mut GpMetafile) {
    let mut i: ::core::ffi::c_uint;

    free((*metafile).comment_data as *mut ::core::ffi::c_void);
    DeleteEnhMetaFile(CloseEnhMetaFile((*metafile).record_dc));
    if (*metafile).preserve_hemf == 0 {
        DeleteEnhMetaFile((*metafile).hemf);
    }
    if !(*metafile).record_graphics.is_null() {
        WARN!("metafile closed while recording\n");
        /* not sure what to do here; for now just prevent the graphics from functioning or using this object */
        (*(*metafile).record_graphics).image = core::ptr::null_mut::<GpImage>();
        (*(*metafile).record_graphics).busy = TRUE as BOOL;
    }

    if !(*metafile).record_stream.is_null() {
        IStream_Release((*metafile).record_stream);
    }

    i = 0 as ::core::ffi::c_uint;
    while (i as usize) < ARRAY_SIZE!((*metafile).objtable) as usize {
        metafile_free_object_table_entry(metafile, i as BYTE);
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn METAFILE_AddObjectId(metafile: *mut GpMetafile) -> DWORD {
    let fresh16 = (*metafile).next_object_id;
    (*metafile).next_object_id = (*metafile).next_object_id.wrapping_add(1);
    return fresh16 % (EmfPlusObjectTableSize as DWORD);
}

unsafe extern "C" fn METAFILE_AllocateRecord(
    mut metafile: *mut GpMetafile,
    mut record_type: EmfPlusRecordType,
    mut size: DWORD,
    mut result: *mut *mut core::ffi::c_void,
) -> GpStatus {
    let mut size_needed: DWORD;
    let mut record: *mut EmfPlusRecordHeader;
    if (*metafile).comment_data_size == 0 {
        let mut data_size: DWORD = max!(
            256 as DWORD,
            size.wrapping_mul(2 as DWORD).wrapping_add(4 as DWORD),
        );
        (*metafile).comment_data = calloc(
            1 as size_t,
            data_size as size_t,
        ) as *mut BYTE;

        if (*metafile).comment_data.is_null() {
            return OutOfMemory;
        }

        memcpy(
            (*metafile).comment_data as *mut core::ffi::c_void,
            b"EMF+\0".as_ptr() as *const core::ffi::c_void,
            4 as size_t,
        );

        (*metafile).comment_data_size = data_size;
        (*metafile).comment_data_length = 4 as DWORD;
    }

    size_needed = size.wrapping_add((*metafile).comment_data_length);

    if size_needed > (*metafile).comment_data_size {
        let mut data_size_0: DWORD = size_needed.wrapping_mul(2 as DWORD);
        let mut new_data: *mut BYTE = calloc(
            1 as size_t,
            data_size_0 as size_t,
        ) as *mut BYTE;

        if new_data.is_null() {
            return OutOfMemory;
        }

        memcpy(
            new_data as *mut core::ffi::c_void,
            (*metafile).comment_data as *const core::ffi::c_void,
            (*metafile).comment_data_length as size_t,
        );

        (*metafile).comment_data_size = data_size_0;
        free((*metafile).comment_data as *mut core::ffi::c_void);
        (*metafile).comment_data = new_data;
    }

    *result = (*metafile)
        .comment_data
        .offset((*metafile).comment_data_length as isize) as *mut core::ffi::c_void;
    (*metafile).comment_data_length = (*metafile).comment_data_length.wrapping_add(size);

    record = *result as *mut EmfPlusRecordHeader;
    (*record).Type = record_type as WORD;
    (*record).Flags = 0 as WORD;
    (*record).Size = size;
    (*record).DataSize = (size as usize)
        .wrapping_sub(core::mem::size_of::<EmfPlusRecordHeader>())
        as DWORD;

    return Ok_0;
}

unsafe extern "C" fn METAFILE_RemoveLastRecord(mut metafile: *mut GpMetafile, mut record: *mut EmfPlusRecordHeader) {
    let Cond: bool = (*metafile).comment_data.offset((*metafile).comment_data_length as isize) == (record as *mut BYTE).offset((*record).Size as isize);
    // C metafile.c:766 `assert(...)`: the failing expression is the condition itself.
    assert!(Cond, "dll/win32/gdiplus/metafile.c:766: metafile->comment_data + metafile->comment_data_length == (BYTE*)record + record->Size");
    (*metafile).comment_data_length = (*metafile).comment_data_length.wrapping_sub((*record).Size);
}

unsafe extern "C" fn METAFILE_WriteRecords(metafile: *mut GpMetafile) {
    if (*metafile).comment_data_length > 4 {
        GdiComment(
            (*metafile).record_dc,
            (*metafile).comment_data_length as UINT,
            (*metafile).comment_data,
        );
        (*metafile).comment_data_length = 4;
    }
}

unsafe extern "C" fn METAFILE_WriteHeader(mut metafile: *mut GpMetafile, mut hdc: HDC) -> GpStatus {
    let mut stat: GpStatus = Ok_0;
    if (*metafile).metafile_type as ::core::ffi::c_uint
        == MetafileTypeEmfPlusOnly as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*metafile).metafile_type as ::core::ffi::c_uint
            == MetafileTypeEmfPlusDual as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut header: *mut EmfPlusHeader = ::core::ptr::null_mut::<EmfPlusHeader>();
        stat = METAFILE_AllocateRecord(
            metafile,
            EmfPlusRecordTypeHeader,
            ::core::mem::size_of::<EmfPlusHeader>() as DWORD,
            &raw mut header as *mut *mut ::core::ffi::c_void,
        );
        if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            return stat;
        }
        if (*metafile).metafile_type as ::core::ffi::c_uint
            == MetafileTypeEmfPlusDual as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            (*header).Header.Flags = 1 as WORD;
        }
        (*header).Version = VERSION_MAGIC2 as DWORD;
        if GetDeviceCaps(hdc, TECHNOLOGY) == DT_RASDISPLAY {
            (*header).EmfPlusFlags = 1 as DWORD;
        } else {
            (*header).EmfPlusFlags = 0 as DWORD;
        }
        (*header).LogicalDpiX = GetDeviceCaps(hdc, LOGPIXELSX) as DWORD;
        (*header).LogicalDpiY = GetDeviceCaps(hdc, LOGPIXELSY) as DWORD;
        METAFILE_WriteRecords(metafile);
    }
    return Ok_0;
}

unsafe extern "C" fn METAFILE_WriteEndOfFile(metafile: *mut GpMetafile) -> GpStatus {
    let mut stat: GpStatus;

    if (*metafile).metafile_type == MetafileTypeEmfPlusOnly || (*metafile).metafile_type == MetafileTypeEmfPlusDual {
        let mut record: *mut EmfPlusRecordHeader = core::ptr::null_mut();

        stat = METAFILE_AllocateRecord(
            metafile,
            EmfPlusRecordTypeEndOfFile,
            core::mem::size_of::<EmfPlusRecordHeader>() as DWORD,
            &raw mut record as *mut *mut core::ffi::c_void,
        );
        if stat != Ok_0 {
            return stat;
        }

        METAFILE_WriteRecords(metafile);
    }

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipRecordMetafile(
    hdc: HDC,
    type_0: EmfType,
    frameRect: *const GpRectF,
    frameUnit: MetafileFrameUnit,
    desc: *const WCHAR,
    metafile: *mut *mut GpMetafile,
) -> GpStatus {
    WINE_TRACE!("(%p %d %s %d %p %p)\n", hdc, type_0 as u32, debugstr_rectf(frameRect as *const RectF), frameUnit as u32, desc, metafile);
    return GdipRecordMetafileFileName(
        core::ptr::null_mut(),
        hdc,
        type_0,
        frameRect,
        frameUnit,
        desc,
        metafile,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipRecordMetafileI(
    hdc: HDC,
    type_0: EmfType,
    frameRect: *const GpRect,
    frameUnit: MetafileFrameUnit,
    desc: *const WCHAR,
    metafile: *mut *mut GpMetafile,
) -> GpStatus {
    let mut frameRectF: GpRectF = RectF {
        X: 0.,
        Y: 0.,
        Width: 0.,
        Height: 0.,
    };
    let mut pFrameRectF: *mut GpRectF = core::ptr::null_mut::<GpRectF>();
    WINE_TRACE!("(%p %d %p %d %p %p)\n", hdc, type_0 as u32, frameRect, frameUnit as u32, desc, metafile);
    if !frameRect.is_null() {
        set_rect(
            core::ptr::addr_of_mut!(frameRectF),
            (*frameRect).X as REAL,
            (*frameRect).Y as REAL,
            (*frameRect).Width as REAL,
            (*frameRect).Height as REAL,
        );
        pFrameRectF = core::ptr::addr_of_mut!(frameRectF);
    } else {
        pFrameRectF = core::ptr::null_mut::<GpRectF>();
    }
    return GdipRecordMetafile(hdc, type_0, pFrameRectF, frameUnit, desc, metafile);
}

#[no_mangle]
pub unsafe extern "system" fn GdipRecordMetafileStreamI(stream: *mut IStream, hdc: HDC, type_0: EmfType, frameRect: *const GpRect, frameUnit: MetafileFrameUnit, desc: *const WCHAR, metafile: *mut *mut GpMetafile) -> GpStatus {
    let mut frameRectF: GpRectF = core::mem::zeroed();
    let mut pFrameRectF: *mut GpRectF;
    if !frameRect.is_null() {
        set_rect(
            core::ptr::addr_of_mut!(frameRectF),
            (*frameRect).X as REAL,
            (*frameRect).Y as REAL,
            (*frameRect).Width as REAL,
            (*frameRect).Height as REAL,
        );
        pFrameRectF = core::ptr::addr_of_mut!(frameRectF);
    } else {
        pFrameRectF = core::ptr::null_mut();
    }
    return GdipRecordMetafileStream(stream, hdc, type_0, pFrameRectF, frameUnit, desc, metafile);
}

#[no_mangle]
pub unsafe extern "system" fn GdipRecordMetafileStream(stream: *mut IStream, hdc: HDC, type_: EmfType, frameRect: *const GpRectF, frameUnit: MetafileFrameUnit, desc: *const WCHAR, metafile: *mut *mut GpMetafile) -> GpStatus {
    let mut stat: GpStatus;

    if stream.is_null() {
        return InvalidParameter;
    }

    stat = GdipRecordMetafile(hdc, type_, frameRect, frameUnit, desc, metafile);

    if stat == Ok_0 {
        (**metafile).record_stream = stream;
        IStream_AddRef(stream);
    }

    return stat;
}

unsafe extern "C" fn METAFILE_AdjustFrame(
    mut metafile: *mut GpMetafile,
    mut points: *const GpPointF,
    mut num_points: UINT,
) {
    let mut i: ::core::ffi::c_int = 0;
    if (*metafile).auto_frame == 0 || num_points == 0 {
        return;
    }
    if (*metafile).auto_frame_max.X < (*metafile).auto_frame_min.X {
        (*metafile).auto_frame_min = *points.offset((0) as isize);
        (*metafile).auto_frame_max = (*metafile).auto_frame_min;
    }
    i = (0) as ::core::ffi::c_int;
    while (i as UINT) < num_points {
        if (*points.offset(i as isize)).X < (*metafile).auto_frame_min.X {
            (*metafile).auto_frame_min.X = (*points.offset(i as isize)).X;
        }
        if (*points.offset(i as isize)).X > (*metafile).auto_frame_max.X {
            (*metafile).auto_frame_max.X = (*points.offset(i as isize)).X;
        }
        if (*points.offset(i as isize)).Y < (*metafile).auto_frame_min.Y {
            (*metafile).auto_frame_min.Y = (*points.offset(i as isize)).Y;
        }
        if (*points.offset(i as isize)).Y > (*metafile).auto_frame_max.Y {
            (*metafile).auto_frame_max.Y = (*points.offset(i as isize)).Y;
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn METAFILE_GetGraphicsContext(
    mut metafile: *mut GpMetafile,
    mut result: *mut *mut GpGraphics,
) -> GpStatus {
    let mut stat: GpStatus = Ok_0;
    if (*metafile).record_dc.is_null() || !(*metafile).record_graphics.is_null() {
        return InvalidParameter;
    }
    stat = graphics_from_image(
        metafile as *mut GpImage,
        core::ptr::addr_of_mut!((*metafile).record_graphics),
    );
    if stat as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        *result = (*metafile).record_graphics;
        (*(*metafile).record_graphics).xres = (*metafile).logical_dpix;
        (*(*metafile).record_graphics).yres = (*metafile).logical_dpiy;
        (*(*metafile).record_graphics).printer_display = (*metafile).printer_display;
    }
    return stat;
}
#[no_mangle]
pub unsafe extern "C" fn METAFILE_GetDC(metafile: *mut GpMetafile, hdc: *mut HDC) -> GpStatus {
    if (*metafile).metafile_type == MetafileTypeEmfPlusOnly || (*metafile).metafile_type == MetafileTypeEmfPlusDual {
        let mut record: *mut EmfPlusRecordHeader = core::ptr::null_mut();
        let mut stat: GpStatus;

        stat = METAFILE_AllocateRecord(metafile, EmfPlusRecordTypeGetDC, core::mem::size_of::<EmfPlusRecordHeader>() as DWORD, &raw mut record as *mut *mut core::ffi::c_void);
        if stat != Ok_0 {
            return stat;
        }

        METAFILE_WriteRecords(metafile);
    }

    *hdc = (*metafile).record_dc;

    Ok_0
}
#[no_mangle]
pub unsafe extern "C" fn METAFILE_GraphicsClear(
    metafile: *mut GpMetafile,
    color: ARGB,
) -> GpStatus {
    if (*metafile).metafile_type == MetafileTypeEmfPlusOnly
        || (*metafile).metafile_type == MetafileTypeEmfPlusDual
    {
        let mut record: *mut EmfPlusClear = core::ptr::null_mut();
        let mut stat: GpStatus;

        stat = METAFILE_AllocateRecord(
            metafile,
            EmfPlusRecordTypeClear,
            core::mem::size_of::<EmfPlusClear>() as DWORD,
            &raw mut record as *mut *mut core::ffi::c_void,
        );
        if stat != Ok_0 {
            return stat;
        }

        (*record).Color = color;

        METAFILE_WriteRecords(metafile);
    }

    Ok_0
}

unsafe extern "C" fn is_integer_rect(rect: *const GpRectF) -> BOOL {
    let mut x: SHORT;
    let mut y: SHORT;
    let mut width: SHORT;
    let mut height: SHORT;
    x = (*rect).X as SHORT;
    y = (*rect).Y as SHORT;
    width = (*rect).Width as SHORT;
    height = (*rect).Height as SHORT;
    if (*rect).X != x as REAL
        || (*rect).Y != y as REAL
        || (*rect).Width != width as REAL
        || (*rect).Height != height as REAL
    {
        return FALSE;
    }
    return TRUE;
}

unsafe extern "C" fn METAFILE_PrepareBrushData(brush: *const GpBrush, size: *mut DWORD) -> GpStatus {
    match (*brush).bt as u32 {
        // BrushTypeSolidColor
        0 => {
            *size = (core::mem::offset_of!(EmfPlusBrush, BrushData)
                + core::mem::size_of::<EmfPlusSolidBrushData>()) as DWORD;
        }
        // BrushTypeHatchFill
        1 => {
            *size = (core::mem::offset_of!(EmfPlusBrush, BrushData)
                + core::mem::size_of::<EmfPlusHatchBrushData>()) as DWORD;
        }
        // BrushTypeLinearGradient
        4 => {
            let mut ignore_xform: BOOL = 0;
            let gradient: *mut GpLineGradient = brush as *mut GpLineGradient;

            *size = core::mem::offset_of!(EmfPlusBrush, BrushData.lineargradient.OptionalData) as DWORD;

            GdipIsMatrixIdentity(
                core::ptr::addr_of_mut!((*gradient).transform),
                core::ptr::addr_of_mut!(ignore_xform),
            );
            if ignore_xform == 0 {
                *size += core::mem::size_of::<GpMatrix>() as DWORD;
            }

            if (*gradient).pblendcount > 1
                && !(*gradient).pblendcolor.is_null()
                && !(*gradient).pblendpos.is_null()
            {
                *size += (core::mem::size_of::<DWORD>()
                    + ((*gradient).pblendcount as usize)
                        * (core::mem::size_of::<ARGB>() + core::mem::size_of::<REAL>()))
                    as DWORD;
            } else if (*gradient).blendcount > 1
                && !(*gradient).blendfac.is_null()
                && !(*gradient).blendpos.is_null()
            {
                *size += (core::mem::size_of::<DWORD>()
                    + ((*gradient).blendcount as usize)
                        * (core::mem::size_of::<REAL>() + core::mem::size_of::<REAL>()))
                    as DWORD;
            }

            // break;
        }
        _ => {
            FIXME!("unsupported brush type: %d\n", (*brush).bt);
            return NotImplemented;
        }
    }

    return Ok_0;
}

unsafe extern "C" fn METAFILE_FillBrushData(brush: *const GpBrush, data: *mut EmfPlusBrush) {
    (*data).Version = VERSION_MAGIC2 as DWORD;
    (*data).Type = (*brush).bt as DWORD;

    match (*brush).bt as ::core::ffi::c_uint {
        // BrushTypeSolidColor
        0 => {
            let solid: *const GpSolidFill = brush as *const GpSolidFill;
            (*data).BrushData.solid.SolidColor = (*solid).color as EmfPlusARGB;
        }
        // BrushTypeHatchFill
        1 => {
            let hatch: *const GpHatch = brush as *const GpHatch;
            (*data).BrushData.hatch.HatchStyle = (*hatch).hatchstyle as DWORD;
            (*data).BrushData.hatch.ForeColor = (*hatch).forecol as EmfPlusARGB;
            (*data).BrushData.hatch.BackColor = (*hatch).backcol as EmfPlusARGB;
        }
        // BrushTypeLinearGradient
        4 => {
            let mut cursor: *mut BYTE = core::ptr::null_mut::<BYTE>();
            let mut ignore_xform: BOOL = 0;
            let gradient: *const GpLineGradient = brush as *const GpLineGradient;

            (*data).BrushData.lineargradient.BrushDataFlags = 0 as DWORD;
            (*data).BrushData.lineargradient.WrapMode = (*gradient).wrap as INT;
            (*data).BrushData.lineargradient.RectF.X = (*gradient).rect.X as ::core::ffi::c_float;
            (*data).BrushData.lineargradient.RectF.Y = (*gradient).rect.Y as ::core::ffi::c_float;
            (*data).BrushData.lineargradient.RectF.Width =
                (*gradient).rect.Width as ::core::ffi::c_float;
            (*data).BrushData.lineargradient.RectF.Height =
                (*gradient).rect.Height as ::core::ffi::c_float;
            (*data).BrushData.lineargradient.StartColor = (*gradient).startcolor as EmfPlusARGB;
            (*data).BrushData.lineargradient.EndColor = (*gradient).endcolor as EmfPlusARGB;
            (*data).BrushData.lineargradient.Reserved1 = (*gradient).startcolor as DWORD;
            (*data).BrushData.lineargradient.Reserved2 = (*gradient).endcolor as DWORD;

            if (*gradient).gamma != 0 {
                (*data).BrushData.lineargradient.BrushDataFlags |=
                    BrushDataIsGammaCorrected as ::core::ffi::c_int as DWORD;
            }

            cursor = (core::ptr::addr_of_mut!((*data).BrushData.lineargradient.OptionalData)
                as *mut BYTE)
                .offset(0 as isize) as *mut BYTE;

            GdipIsMatrixIdentity(
                core::ptr::addr_of!((*gradient).transform) as *mut GpMatrix,
                &raw mut ignore_xform,
            );
            if ignore_xform == 0 {
                (*data).BrushData.lineargradient.BrushDataFlags |=
                    BrushDataTransform as ::core::ffi::c_int as DWORD;
                memcpy(
                    cursor as *mut ::core::ffi::c_void,
                    core::ptr::addr_of!((*gradient).transform) as *const ::core::ffi::c_void,
                    core::mem::size_of::<GpMatrix>() as usize,
                );
                cursor = cursor.offset(core::mem::size_of::<GpMatrix>() as usize as isize);
            }

            if (*gradient).pblendcount > 1 as ::core::ffi::c_int
                && !(*gradient).pblendcolor.is_null()
                && !(*gradient).pblendpos.is_null()
            {
                let count: DWORD = (*gradient).pblendcount as DWORD;

                (*data).BrushData.lineargradient.BrushDataFlags |=
                    BrushDataPresetColors as ::core::ffi::c_int as DWORD;

                memcpy(
                    cursor as *mut ::core::ffi::c_void,
                    &raw const count as *const ::core::ffi::c_void,
                    core::mem::size_of::<DWORD>() as usize,
                );
                cursor = cursor.offset(core::mem::size_of::<DWORD>() as usize as isize);

                memcpy(
                    cursor as *mut ::core::ffi::c_void,
                    (*gradient).pblendpos as *const ::core::ffi::c_void,
                    (count as usize).wrapping_mul(core::mem::size_of::<REAL>() as usize),
                );
                cursor = cursor.offset(
                    (count as usize).wrapping_mul(core::mem::size_of::<REAL>() as usize) as isize,
                );

                memcpy(
                    cursor as *mut ::core::ffi::c_void,
                    (*gradient).pblendcolor as *const ::core::ffi::c_void,
                    (count as usize).wrapping_mul(core::mem::size_of::<ARGB>() as usize),
                );
            } else if (*gradient).blendcount > 1 as ::core::ffi::c_int
                && !(*gradient).blendfac.is_null()
                && !(*gradient).blendpos.is_null()
            {
                let count: DWORD = (*gradient).blendcount as DWORD;

                (*data).BrushData.lineargradient.BrushDataFlags |=
                    BrushDataBlendFactorsH as ::core::ffi::c_int as DWORD;

                memcpy(
                    cursor as *mut ::core::ffi::c_void,
                    &raw const count as *const ::core::ffi::c_void,
                    core::mem::size_of::<DWORD>() as usize,
                );
                cursor = cursor.offset(core::mem::size_of::<DWORD>() as usize as isize);

                memcpy(
                    cursor as *mut ::core::ffi::c_void,
                    (*gradient).blendpos as *const ::core::ffi::c_void,
                    (count as usize).wrapping_mul(core::mem::size_of::<REAL>() as usize),
                );
                cursor = cursor.offset(
                    (count as usize).wrapping_mul(core::mem::size_of::<REAL>() as usize) as isize,
                );

                memcpy(
                    cursor as *mut ::core::ffi::c_void,
                    (*gradient).blendfac as *const ::core::ffi::c_void,
                    (count as usize).wrapping_mul(core::mem::size_of::<REAL>() as usize),
                );
            }
        }
        _ => {
            FIXME!("unsupported brush type: %d\n", (*brush).bt);
        }
    }
}

unsafe extern "C" fn METAFILE_PrepareCustomLineCapData(
    cap: *const GpCustomLineCap,
    ret_cap_size: *mut DWORD,
    ret_cap_data_size: *mut DWORD,
    ret_path_size: *mut DWORD,
) {
    let mut cap_size: DWORD;
    let mut path_size: DWORD = 0;

    /* EmfPlusCustomStartCapData */
    cap_size = core::mem::offset_of!(EmfPlusCustomStartCapData, data) as DWORD;
    /*   -> EmfPlusCustomLineCap */
    cap_size = cap_size.wrapping_add(core::mem::offset_of!(EmfPlusCustomLineCap, CustomLineCapData) as DWORD);
    /*      -> EmfPlusCustomLineCapArrowData */
    if (*cap).type_ == CustomLineCapTypeAdjustableArrow as _ {
        cap_size = cap_size.wrapping_add(core::mem::size_of::<EmfPlusCustomLineCapArrowData>() as DWORD);
    }
    /*      -> EmfPlusCustomLineCapData */
    else {
        /*     -> EmfPlusCustomLineCapOptionalData */
        cap_size = cap_size.wrapping_add(core::mem::offset_of!(EmfPlusCustomLineCapData, OptionalData) as DWORD);
        if (*cap).fill != 0 {
            /*    -> EmfPlusCustomLineCapDataFillPath */
            cap_size = cap_size.wrapping_add(core::mem::offset_of!(EmfPlusCustomLineCapDataFillPath, FillPath) as DWORD);
        } else {
            /*    -> EmfPlusCustomLineCapDataLinePath */
            cap_size = cap_size.wrapping_add(core::mem::offset_of!(EmfPlusCustomLineCapDataLinePath, LinePath) as DWORD);
        }

        /*           -> EmfPlusPath in EmfPlusCustomLineCapDataFillPath and EmfPlusCustomLineCapDataLinePath */
        path_size = core::mem::offset_of!(EmfPlusPath, data) as DWORD;
        path_size = path_size.wrapping_add(
            (core::mem::size_of::<PointF>() as DWORD).wrapping_mul((*cap).pathdata.Count as DWORD),
        );
        path_size = path_size.wrapping_add(
            (core::mem::size_of::<BYTE>() as DWORD).wrapping_mul((*cap).pathdata.Count as DWORD),
        );
        path_size = (path_size.wrapping_add(3)) & !3;

        cap_size = cap_size.wrapping_add(path_size);
    }

    *ret_cap_size = cap_size;
    *ret_cap_data_size = cap_size.wrapping_sub(core::mem::offset_of!(EmfPlusCustomStartCapData, data) as DWORD);
    *ret_path_size = path_size;
}

unsafe extern "C" fn METAFILE_FillCustomLineCapData(
    cap: *const GpCustomLineCap,
    ptr: *mut BYTE,
    line_miter_limit: REAL,
    data_size: DWORD,
    path_size: DWORD,
) {
    let mut cap_data: *mut EmfPlusCustomStartCapData =
        ::core::ptr::null_mut::<EmfPlusCustomStartCapData>();
    let mut line_cap: *mut EmfPlusCustomLineCap = ::core::ptr::null_mut::<EmfPlusCustomLineCap>();
    let mut i: DWORD = 0;

    cap_data = ptr as *mut EmfPlusCustomStartCapData;
    (*cap_data).CustomStartCapSize = data_size;
    i = FIELD_OFFSET!(EmfPlusCustomStartCapData, data) as DWORD;

    line_cap = ptr.offset(i as isize) as *mut EmfPlusCustomLineCap;
    (*line_cap).Version = VERSION_MAGIC2 as DWORD;
    (*line_cap).Type = (*cap).type_ as DWORD;
    i = i.wrapping_add(FIELD_OFFSET!(EmfPlusCustomLineCap, CustomLineCapData) as DWORD);

    if (*cap).type_ as ::core::ffi::c_uint
        == CustomLineCapTypeAdjustableArrow as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut arrow_data: *mut EmfPlusCustomLineCapArrowData =
            ::core::ptr::null_mut::<EmfPlusCustomLineCapArrowData>();
        let mut arrow_cap: *mut GpAdjustableArrowCap =
            ::core::ptr::null_mut::<GpAdjustableArrowCap>();

        arrow_data = ptr.offset(i as isize) as *mut EmfPlusCustomLineCapArrowData;
        arrow_cap = cap as *mut GpAdjustableArrowCap;
        (*arrow_data).Width = (*arrow_cap).width;
        (*arrow_data).Height = (*arrow_cap).height;
        (*arrow_data).MiddleInset = (*arrow_cap).middle_inset;
        (*arrow_data).FillState = (*arrow_cap).cap.fill;
        (*arrow_data).LineStartCap = (*arrow_cap).cap.strokeStartCap as DWORD;
        (*arrow_data).LineEndCap = (*arrow_cap).cap.strokeEndCap as DWORD;
        (*arrow_data).LineJoin = (*arrow_cap).cap.join as DWORD;
        (*arrow_data).LineMiterLimit = line_miter_limit;
        (*arrow_data).WidthScale = (*arrow_cap).cap.scale;
        (*arrow_data).FillHotSpot.X = 0.0;
        (*arrow_data).FillHotSpot.Y = 0.0;
        (*arrow_data).LineHotSpot.X = 0.0;
        (*arrow_data).LineHotSpot.Y = 0.0;
    } else {
        let mut line_cap_data: *mut EmfPlusCustomLineCapData =
            ptr.offset(i as isize) as *mut EmfPlusCustomLineCapData;
        let mut path: *mut EmfPlusPath = ::core::ptr::null_mut::<EmfPlusPath>();

        if (*cap).fill != 0 {
            (*line_cap_data).CustomLineCapDataFlags =
                CustomLineCapDataFillPath as ::core::ffi::c_int as DWORD;
        } else {
            (*line_cap_data).CustomLineCapDataFlags =
                CustomLineCapDataLinePath as ::core::ffi::c_int as DWORD;
        }
        (*line_cap_data).BaseCap = (*cap).basecap as DWORD;
        (*line_cap_data).BaseInset = (*cap).inset;
        (*line_cap_data).StrokeStartCap = (*cap).strokeStartCap as DWORD;
        (*line_cap_data).StrokeEndCap = (*cap).strokeEndCap as DWORD;
        (*line_cap_data).StrokeJoin = (*cap).join as DWORD;
        (*line_cap_data).StrokeMiterLimit = line_miter_limit;
        (*line_cap_data).WidthScale = (*cap).scale;
        (*line_cap_data).FillHotSpot.X = 0.0;
        (*line_cap_data).FillHotSpot.Y = 0.0;
        (*line_cap_data).LineHotSpot.X = 0.0;
        (*line_cap_data).LineHotSpot.Y = 0.0;
        i = i.wrapping_add(FIELD_OFFSET!(EmfPlusCustomLineCapData, OptionalData) as DWORD);

        if (*cap).fill != 0 {
            let mut fill_path: *mut EmfPlusCustomLineCapDataFillPath =
                ptr.offset(i as isize) as *mut EmfPlusCustomLineCapDataFillPath;
            (*fill_path).FillPathLength = path_size as INT;
            i = i.wrapping_add(FIELD_OFFSET!(EmfPlusCustomLineCapDataFillPath, FillPath) as DWORD);
        } else {
            let mut line_path: *mut EmfPlusCustomLineCapDataLinePath =
                ptr.offset(i as isize) as *mut EmfPlusCustomLineCapDataLinePath;
            (*line_path).LinePathLength = path_size as INT;
            i = i.wrapping_add(FIELD_OFFSET!(EmfPlusCustomLineCapDataLinePath, LinePath) as DWORD);
        }

        path = ptr.offset(i as isize) as *mut EmfPlusPath;
        (*path).Version = VERSION_MAGIC2 as DWORD;
        (*path).PathPointCount = (*cap).pathdata.Count as DWORD;
        (*path).PathPointFlags = 0;
        i = i.wrapping_add(FIELD_OFFSET!(EmfPlusPath, data) as DWORD);

        memcpy(
            ptr.offset(i as isize) as *mut ::core::ffi::c_void,
            (*cap).pathdata.Points as *const ::core::ffi::c_void,
            ((*cap).pathdata.Count as size_t)
                .wrapping_mul(::core::mem::size_of::<PointF>() as size_t),
        );
        i = (i as ::core::ffi::c_ulonglong).wrapping_add(
            ((*cap).pathdata.Count as usize).wrapping_mul(::core::mem::size_of::<PointF>() as usize)
                as ::core::ffi::c_ulonglong,
        ) as DWORD as DWORD;
        memcpy(
            ptr.offset(i as isize) as *mut ::core::ffi::c_void,
            (*cap).pathdata.Types as *const ::core::ffi::c_void,
            ((*cap).pathdata.Count as size_t)
                .wrapping_mul(::core::mem::size_of::<BYTE>() as size_t),
        );
    }
}

unsafe extern "C" fn METAFILE_AddBrushObject(metafile: *mut GpMetafile, brush: *const GpBrush, id: *mut DWORD) -> GpStatus {
    let mut object_record: *mut EmfPlusObject = core::ptr::null_mut();
    let mut stat: GpStatus;
    let mut size: DWORD = 0;

    *id = (-1i32) as DWORD;
    if (*metafile).metafile_type as core::ffi::c_uint != MetafileTypeEmfPlusOnly as core::ffi::c_int as core::ffi::c_uint
        && (*metafile).metafile_type as core::ffi::c_uint != MetafileTypeEmfPlusDual as core::ffi::c_int as core::ffi::c_uint
    {
        return Ok_0;
    }

    stat = METAFILE_PrepareBrushData(brush, core::ptr::addr_of_mut!(size));
    if stat as core::ffi::c_uint != Ok_0 as core::ffi::c_int as core::ffi::c_uint {
        return stat;
    }

    stat = METAFILE_AllocateRecord(
        metafile,
        EmfPlusRecordTypeObject,
        (core::mem::offset_of!(EmfPlusObject, ObjectData) as DWORD).wrapping_add(size),
        core::ptr::addr_of_mut!(object_record) as *mut *mut core::ffi::c_void,
    );
    if stat as core::ffi::c_uint != Ok_0 as core::ffi::c_int as core::ffi::c_uint {
        return stat;
    }

    *id = METAFILE_AddObjectId(metafile);
    (*object_record).Header.Flags = (*id | ((ObjectTypeBrush as DWORD) << 8)) as WORD;
    METAFILE_FillBrushData(brush, core::ptr::addr_of_mut!((*object_record).ObjectData.brush));
    return Ok_0;
}
#[no_mangle]
pub unsafe extern "C" fn METAFILE_FillRectangles(
    mut metafile: *mut GpMetafile,
    mut brush: *mut GpBrush,
    mut rects: *const GpRectF,
    mut count: INT,
) -> GpStatus {
    if (*metafile).metafile_type as ::core::ffi::c_uint
        == MetafileTypeEmfPlusOnly as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*metafile).metafile_type as ::core::ffi::c_uint
            == MetafileTypeEmfPlusDual as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut record: *mut EmfPlusFillRects = ::core::ptr::null_mut::<EmfPlusFillRects>();
        let mut stat: GpStatus = Ok_0;
        let mut integer_rects: BOOL = TRUE;
        let mut i: ::core::ffi::c_int = 0;
        let mut brushid: DWORD = 0;
        let mut flags: ::core::ffi::c_int = 0;
        if (*brush).bt as ::core::ffi::c_uint
            == BrushTypeSolidColor as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            flags |= 0x8000;
            brushid = (*(brush as *mut GpSolidFill)).color as DWORD;
        } else {
            stat = METAFILE_AddBrushObject(
                metafile,
                brush,
                core::ptr::addr_of_mut!(brushid),
            );
            if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
                return stat;
            }
        }
        i = 0;
        while i < count {
            if is_integer_rect(rects.offset(i as isize) as *const GpRectF) == 0 {
                integer_rects = FALSE;
                break;
            } else {
                i += 1;
            }
        }
        if integer_rects != 0 {
            flags |= 0x4000;
        }
        stat = METAFILE_AllocateRecord(
            metafile,
            EmfPlusRecordTypeFillRects,
            ((::core::mem::size_of::<EmfPlusFillRects>() as usize).wrapping_add(
                (count as usize).wrapping_mul(
                    if integer_rects != 0 {
                        ::core::mem::size_of::<EmfPlusRect>() as usize
                    } else {
                        ::core::mem::size_of::<GpRectF>() as usize
                    },
                ),
            )) as DWORD,
            core::ptr::addr_of_mut!(record) as *mut *mut ::core::ffi::c_void,
        );
        if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            return stat;
        }
        (*record).Header.Flags = flags as WORD;
        (*record).BrushID = brushid;
        (*record).Count = count as DWORD;
        if integer_rects != 0 {
            let mut record_rects: *mut EmfPlusRect =
                record.offset(1 as isize) as *mut EmfPlusRect;
            i = 0;
            while i < count {
                (*record_rects.offset(i as isize)).X = (*rects.offset(i as isize)).X as SHORT;
                (*record_rects.offset(i as isize)).Y = (*rects.offset(i as isize)).Y as SHORT;
                (*record_rects.offset(i as isize)).Width =
                    (*rects.offset(i as isize)).Width as SHORT;
                (*record_rects.offset(i as isize)).Height =
                    (*rects.offset(i as isize)).Height as SHORT;
                i += 1;
            }
        } else {
            memcpy(
                record.offset(1 as isize) as *mut ::core::ffi::c_void,
                rects as *const ::core::ffi::c_void,
                (::core::mem::size_of::<GpRectF>() as size_t).wrapping_mul(count as size_t),
            );
        }
        METAFILE_WriteRecords(metafile);
    }
    if (*metafile).auto_frame != 0 {
        let mut corners: [GpPointF; 4] =
            [GpPointF { X: 0.0, Y: 0.0 }; 4];
        let mut i_0: ::core::ffi::c_int = 0;
        i_0 = 0;
        while i_0 < count {
            corners[0 as usize].X = (*rects.offset(i_0 as isize)).X;
            corners[0 as usize].Y = (*rects.offset(i_0 as isize)).Y;
            corners[1 as usize].X =
                (*rects.offset(i_0 as isize)).X + (*rects.offset(i_0 as isize)).Width;
            corners[1 as usize].Y = (*rects.offset(i_0 as isize)).Y;
            corners[2 as usize].X = (*rects.offset(i_0 as isize)).X;
            corners[2 as usize].Y =
                (*rects.offset(i_0 as isize)).Y + (*rects.offset(i_0 as isize)).Height;
            corners[3 as usize].X =
                (*rects.offset(i_0 as isize)).X + (*rects.offset(i_0 as isize)).Width;
            corners[3 as usize].Y =
                (*rects.offset(i_0 as isize)).Y + (*rects.offset(i_0 as isize)).Height;
            GdipTransformPoints(
                (*metafile).record_graphics,
                CoordinateSpaceDevice,
                CoordinateSpaceWorld,
                core::ptr::addr_of_mut!(corners) as *mut GpPointF,
                4,
            );
            METAFILE_AdjustFrame(
                metafile,
                core::ptr::addr_of_mut!(corners) as *mut GpPointF,
                4 as UINT,
            );
            i_0 += 1;
        }
    }
    return Ok_0;
}
#[no_mangle]
pub unsafe extern "C" fn METAFILE_SetClipRect(metafile: *mut GpMetafile, x: REAL, y: REAL, width: REAL, height: REAL, mode: CombineMode) -> GpStatus {
    if (*metafile).metafile_type == MetafileTypeEmfPlusOnly || (*metafile).metafile_type == MetafileTypeEmfPlusDual {
        let mut record: *mut EmfPlusSetClipRect = core::ptr::null_mut();
        let mut stat: GpStatus;

        stat = METAFILE_AllocateRecord(metafile, EmfPlusRecordTypeSetClipRect,
                core::mem::size_of::<EmfPlusSetClipRect>() as DWORD,
                core::ptr::addr_of_mut!(record) as *mut *mut ::core::ffi::c_void);
        if stat != Ok_0 {
            return stat;
        }

        (*record).Header.Flags = ((((mode as ::core::ffi::c_uint) & 0xf) << 8) as WORD);
        (*record).ClipRect.X = x;
        (*record).ClipRect.Y = y;
        (*record).ClipRect.Width = width;
        (*record).ClipRect.Height = height;

        METAFILE_WriteRecords(metafile);
    }

    return Ok_0;
}

unsafe extern "C" fn METAFILE_AddRegionObject(
    mut metafile: *mut GpMetafile,
    mut region: *mut GpRegion,
    mut id: *mut DWORD,
) -> GpStatus {
    let mut object_record: *mut EmfPlusObject = core::ptr::null_mut::<EmfPlusObject>();
    let mut size: DWORD = 0;
    let mut stat: GpStatus = Ok_0;
    *id = (-(1 as ::core::ffi::c_int)) as DWORD;
    if (*metafile).metafile_type as ::core::ffi::c_uint
        != MetafileTypeEmfPlusOnly as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*metafile).metafile_type as ::core::ffi::c_uint
            != MetafileTypeEmfPlusDual as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return Ok_0;
    }
    size = write_region_data(region, core::ptr::null_mut());
    stat = METAFILE_AllocateRecord(
        metafile,
        EmfPlusRecordTypeObject,
        (core::mem::offset_of!(EmfPlusObject, ObjectData.region) as DWORD).wrapping_add(size),
        &raw mut object_record as *mut *mut ::core::ffi::c_void,
    );
    if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        return stat;
    }
    *id = METAFILE_AddObjectId(metafile);
    (*object_record).Header.Flags = (*id
        | ((ObjectTypeRegion as ::core::ffi::c_int) << 8) as DWORD)
        as WORD;
    write_region_data(
        region,
        &raw mut (*object_record).ObjectData.region as *mut ::core::ffi::c_void,
    );
    return Ok_0;
}
#[no_mangle]
pub unsafe extern "C" fn METAFILE_SetClipRegion(
    mut metafile: *mut GpMetafile,
    mut region: *mut GpRegion,
    mut mode: CombineMode,
) -> GpStatus {
    let mut record: *mut EmfPlusRecordHeader = core::ptr::null_mut();
    let mut region_id: DWORD = 0;
    let mut stat: GpStatus;

    if (*metafile).metafile_type == MetafileTypeEmf {
        FIXME!("stub!\n");
        return NotImplemented;
    }

    stat = METAFILE_AddRegionObject(metafile, region, core::ptr::addr_of_mut!(region_id));
    if stat != Ok_0 {
        return stat;
    }

    stat = METAFILE_AllocateRecord(
        metafile,
        EmfPlusRecordTypeSetClipRegion,
        core::mem::size_of::<EmfPlusRecordHeader>() as DWORD,
        core::ptr::addr_of_mut!(record) as *mut *mut core::ffi::c_void,
    );
    if stat != Ok_0 {
        return stat;
    }

    (*record).Flags = (region_id | (mode as DWORD) << 8) as WORD;

    METAFILE_WriteRecords(metafile);
    return Ok_0;
}
#[no_mangle]
pub unsafe extern "C" fn METAFILE_SetPageTransform(
    metafile: *mut GpMetafile,
    unit: GpUnit,
    scale: REAL,
) -> GpStatus {
    if (*metafile).metafile_type as ::core::ffi::c_uint
        == MetafileTypeEmfPlusOnly as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*metafile).metafile_type as ::core::ffi::c_uint
            == MetafileTypeEmfPlusDual as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut record: *mut EmfPlusSetPageTransform = core::ptr::null_mut();
        let mut stat: GpStatus;
        stat = METAFILE_AllocateRecord(
            metafile,
            EmfPlusRecordTypeSetPageTransform,
            core::mem::size_of::<EmfPlusSetPageTransform>() as DWORD,
            &raw mut record as *mut *mut core::ffi::c_void,
        );
        if stat != Ok_0 {
            return stat;
        }
        (*record).Header.Flags = unit as WORD;
        (*record).PageScale = scale;

        METAFILE_WriteRecords(metafile);
    }

    return Ok_0;
}
#[no_mangle]
pub unsafe extern "C" fn METAFILE_SetWorldTransform(
    mut metafile: *mut GpMetafile,
    mut transform: *const GpMatrix,
) -> GpStatus {
    if (*metafile).metafile_type as ::core::ffi::c_uint
        == MetafileTypeEmfPlusOnly as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*metafile).metafile_type as ::core::ffi::c_uint
            == MetafileTypeEmfPlusDual as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut record: *mut EmfPlusSetWorldTransform =
            ::core::ptr::null_mut::<EmfPlusSetWorldTransform>();
        let mut stat: GpStatus = Ok_0;
        stat = METAFILE_AllocateRecord(
            metafile,
            EmfPlusRecordTypeSetWorldTransform,
            ::core::mem::size_of::<EmfPlusSetWorldTransform>() as DWORD,
            &raw mut record as *mut *mut ::core::ffi::c_void,
        );
        if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            return stat;
        }
        memcpy(
            &raw mut (*record).MatrixData as *mut REAL as *mut ::core::ffi::c_void,
            &raw const (*transform).matrix as *const REAL as *const ::core::ffi::c_void,
            ::core::mem::size_of::<[REAL; 6]>() as size_t,
        );
        METAFILE_WriteRecords(metafile);
    }
    return Ok_0;
}
#[no_mangle]
pub unsafe extern "C" fn METAFILE_ScaleWorldTransform(
    mut metafile: *mut GpMetafile,
    mut sx: REAL,
    mut sy: REAL,
    mut order: MatrixOrder,
) -> GpStatus {
    if (*metafile).metafile_type as ::core::ffi::c_uint
        == MetafileTypeEmfPlusOnly as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*metafile).metafile_type as ::core::ffi::c_uint
            == MetafileTypeEmfPlusDual as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut record: *mut EmfPlusScaleWorldTransform =
            ::core::ptr::null_mut::<EmfPlusScaleWorldTransform>();
        let mut stat: GpStatus = Ok_0;
        stat = METAFILE_AllocateRecord(
            metafile,
            EmfPlusRecordTypeScaleWorldTransform,
            ::core::mem::size_of::<EmfPlusScaleWorldTransform>() as DWORD,
            core::ptr::addr_of_mut!(record) as *mut *mut ::core::ffi::c_void,
        );
        if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            return stat;
        }
        (*record).Header.Flags = (if order as ::core::ffi::c_uint
            == MatrixOrderAppend as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            0x2000
        } else {
            0
        }) as WORD;
        (*record).Sx = sx;
        (*record).Sy = sy;
        METAFILE_WriteRecords(metafile);
    }
    return Ok_0;
}
#[no_mangle]
pub unsafe extern "C" fn METAFILE_MultiplyWorldTransform(
    mut metafile: *mut GpMetafile,
    mut matrix: *const GpMatrix,
    mut order: MatrixOrder,
) -> GpStatus {
    if (*metafile).metafile_type as ::core::ffi::c_uint
        == MetafileTypeEmfPlusOnly as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*metafile).metafile_type as ::core::ffi::c_uint
            == MetafileTypeEmfPlusDual as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut record: *mut EmfPlusMultiplyWorldTransform =
            ::core::ptr::null_mut::<EmfPlusMultiplyWorldTransform>();
        let mut stat: GpStatus = Ok_0;
        stat = METAFILE_AllocateRecord(
            metafile,
            EmfPlusRecordTypeMultiplyWorldTransform,
            ::core::mem::size_of::<EmfPlusMultiplyWorldTransform>() as DWORD,
            &raw mut record as *mut *mut ::core::ffi::c_void,
        );
        if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            return stat;
        }
        (*record).Header.Flags = (if order as ::core::ffi::c_uint
            == MatrixOrderAppend as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            0x2000
        } else {
            0
        }) as WORD;
        memcpy(
            &raw mut (*record).MatrixData as *mut REAL as *mut ::core::ffi::c_void,
            &raw const (*matrix).matrix as *const REAL as *const ::core::ffi::c_void,
            ::core::mem::size_of::<[REAL; 6]>() as size_t,
        );
        METAFILE_WriteRecords(metafile);
    }
    return Ok_0;
}
#[no_mangle]
pub unsafe extern "C" fn METAFILE_RotateWorldTransform(
    mut metafile: *mut GpMetafile,
    mut angle: REAL,
    mut order: MatrixOrder,
) -> GpStatus {
    if (*metafile).metafile_type == MetafileTypeEmfPlusOnly
        || (*metafile).metafile_type == MetafileTypeEmfPlusDual
    {
        let mut record: *mut EmfPlusRotateWorldTransform = core::ptr::null_mut();
        let mut stat: GpStatus = Ok_0;
        stat = METAFILE_AllocateRecord(
            metafile,
            EmfPlusRecordTypeRotateWorldTransform,
            core::mem::size_of::<EmfPlusRotateWorldTransform>() as DWORD,
            core::ptr::addr_of_mut!(record) as *mut *mut core::ffi::c_void,
        );
        if stat != Ok_0 {
            return stat;
        }
        (*record).Header.Flags = (if order == MatrixOrderAppend {
            0x2000
        } else {
            0
        }) as WORD;
        (*record).Angle = angle;

        METAFILE_WriteRecords(metafile);
    }

    return Ok_0;
}
#[no_mangle]
pub unsafe extern "C" fn METAFILE_TranslateWorldTransform(
    metafile: *mut GpMetafile,
    dx: REAL,
    dy: REAL,
    order: MatrixOrder,
) -> GpStatus {
    if (*metafile).metafile_type as ::core::ffi::c_uint
        == MetafileTypeEmfPlusOnly as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*metafile).metafile_type as ::core::ffi::c_uint
            == MetafileTypeEmfPlusDual as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut record: *mut EmfPlusTranslateWorldTransform =
            ::core::ptr::null_mut::<EmfPlusTranslateWorldTransform>();
        let mut stat: GpStatus = Ok_0;
        stat = METAFILE_AllocateRecord(
            metafile,
            EmfPlusRecordTypeTranslateWorldTransform,
            ::core::mem::size_of::<EmfPlusTranslateWorldTransform>() as DWORD,
            core::ptr::addr_of_mut!(record) as *mut *mut ::core::ffi::c_void,
        );
        if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            return stat;
        }
        (*record).Header.Flags = (if order as ::core::ffi::c_uint
            == MatrixOrderAppend as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            0x2000
        } else {
            0
        }) as WORD;
        (*record).dx = dx;
        (*record).dy = dy;
        METAFILE_WriteRecords(metafile);
    }
    return Ok_0;
}
#[no_mangle]
pub unsafe extern "C" fn METAFILE_ResetWorldTransform(metafile: *mut GpMetafile) -> GpStatus {
    if (*metafile).metafile_type == MetafileTypeEmfPlusOnly || (*metafile).metafile_type == MetafileTypeEmfPlusDual {
        let mut record: *mut EmfPlusRecordHeader = core::ptr::null_mut();
        let mut stat: GpStatus;

        stat = METAFILE_AllocateRecord(metafile, EmfPlusRecordTypeResetWorldTransform,
            core::mem::size_of::<EmfPlusRecordHeader>() as DWORD,
            &mut record as *mut *mut EmfPlusRecordHeader as *mut *mut core::ffi::c_void);
        if stat != Ok_0 {
            return stat;
        }

        METAFILE_WriteRecords(metafile);
    }

    return Ok_0;
}
#[no_mangle]
pub unsafe extern "C" fn METAFILE_BeginContainer(metafile: *mut GpMetafile, dstrect: *const GpRectF, srcrect: *const GpRectF, unit: GpUnit, StackIndex: DWORD) -> GpStatus {
    if (*metafile).metafile_type == MetafileTypeEmfPlusOnly || (*metafile).metafile_type == MetafileTypeEmfPlusDual {
        let mut record: *mut EmfPlusBeginContainer = core::ptr::null_mut();
        let mut stat: GpStatus;

        stat = METAFILE_AllocateRecord(metafile, EmfPlusRecordTypeBeginContainer, core::mem::size_of::<EmfPlusBeginContainer>() as DWORD, core::ptr::addr_of_mut!(record) as *mut *mut core::ffi::c_void);
        if stat != Ok_0 {
            return stat;
        }

        (*record).Header.Flags = (((unit as u32) & 0xff) as WORD);
        (*record).DestRect = *dstrect;
        (*record).SrcRect = *srcrect;
        (*record).StackIndex = StackIndex;

        METAFILE_WriteRecords(metafile);
    }

    return Ok_0;
}
#[no_mangle]
pub unsafe extern "C" fn METAFILE_BeginContainerNoParams(metafile: *mut GpMetafile, StackIndex: DWORD) -> GpStatus {
    if (*metafile).metafile_type == MetafileTypeEmfPlusOnly || (*metafile).metafile_type == MetafileTypeEmfPlusDual {
        let mut record: *mut EmfPlusContainerRecord = core::ptr::null_mut();
        let mut stat: GpStatus;

        stat = METAFILE_AllocateRecord(metafile, EmfPlusRecordTypeBeginContainerNoParams,
            core::mem::size_of::<EmfPlusContainerRecord>() as DWORD, &raw mut record as *mut *mut core::ffi::c_void);
        if stat != Ok_0 {
            return stat;
        }

        (*record).StackIndex = StackIndex;

        METAFILE_WriteRecords(metafile);
    }

    Ok_0
}
#[no_mangle]
pub unsafe extern "C" fn METAFILE_EndContainer(metafile: *mut GpMetafile, StackIndex: DWORD) -> GpStatus {
    if (*metafile).metafile_type == MetafileTypeEmfPlusOnly || (*metafile).metafile_type == MetafileTypeEmfPlusDual {
        let mut record: *mut EmfPlusContainerRecord = core::ptr::null_mut();
        let mut stat: GpStatus;

        stat = METAFILE_AllocateRecord(
            metafile,
            EmfPlusRecordTypeEndContainer,
            core::mem::size_of::<EmfPlusContainerRecord>() as DWORD,
            &raw mut record as *mut *mut core::ffi::c_void,
        );
        if stat != Ok_0 {
            return stat;
        }

        (*record).StackIndex = StackIndex;

        METAFILE_WriteRecords(metafile);
    }

    return Ok_0;
}
#[no_mangle]
pub unsafe extern "C" fn METAFILE_SaveGraphics(metafile: *mut GpMetafile, StackIndex: DWORD) -> GpStatus {
    if (*metafile).metafile_type == MetafileTypeEmfPlusOnly || (*metafile).metafile_type == MetafileTypeEmfPlusDual {
        let mut record: *mut EmfPlusContainerRecord = core::ptr::null_mut();
        let mut stat: GpStatus;

        stat = METAFILE_AllocateRecord(metafile, EmfPlusRecordTypeSave,
            core::mem::size_of::<EmfPlusContainerRecord>() as DWORD,
            &raw mut record as *mut *mut core::ffi::c_void);
        if stat != Ok_0 {
            return stat;
        }

        (*record).StackIndex = StackIndex;

        METAFILE_WriteRecords(metafile);
    }

    Ok_0
}
#[no_mangle]
pub unsafe extern "C" fn METAFILE_RestoreGraphics(metafile: *mut GpMetafile, StackIndex: DWORD) -> GpStatus {
    if (*metafile).metafile_type == MetafileTypeEmfPlusOnly || (*metafile).metafile_type == MetafileTypeEmfPlusDual {
        let mut record: *mut EmfPlusContainerRecord = core::ptr::null_mut();
        let mut stat: GpStatus;

        stat = METAFILE_AllocateRecord(
            metafile,
            EmfPlusRecordTypeRestore,
            core::mem::size_of::<EmfPlusContainerRecord>() as DWORD,
            &raw mut record as *mut *mut core::ffi::c_void,
        );
        if stat != Ok_0 {
            return stat;
        }

        (*record).StackIndex = StackIndex;

        METAFILE_WriteRecords(metafile);
    }

    return Ok_0;
}
#[no_mangle]
pub unsafe extern "C" fn METAFILE_ReleaseDC(metafile: *mut GpMetafile, hdc: HDC) -> GpStatus {
    if hdc != (*metafile).record_dc {
        return InvalidParameter;
    }

    return Ok_0;
}
#[no_mangle]
pub unsafe extern "C" fn METAFILE_GraphicsDeleted(metafile: *mut GpMetafile) -> GpStatus {
    let mut stat: GpStatus;

    stat = METAFILE_WriteEndOfFile(metafile);
    (*metafile).record_graphics = core::ptr::null_mut();

    (*metafile).hemf = CloseEnhMetaFile((*metafile).record_dc);
    (*metafile).record_dc = core::ptr::null_mut();

    free((*metafile).comment_data as *mut core::ffi::c_void);
    (*metafile).comment_data = core::ptr::null_mut();
    (*metafile).comment_data_size = 0;

    if stat == Ok_0 {
        let mut header: MetafileHeader = core::mem::zeroed();

        stat = GdipGetMetafileHeaderFromEmf((*metafile).hemf, core::ptr::addr_of_mut!(header));
        if stat == Ok_0
            && (*metafile).auto_frame != 0
            && (*metafile).auto_frame_max.X >= (*metafile).auto_frame_min.X
        {
            let mut bounds_rc: RECTL = core::mem::zeroed();
            let mut gdi_bounds_rc: RECTL = core::mem::zeroed();
            let x_scale: REAL = (2540.0f64 / header.DpiX as core::ffi::c_double) as REAL;
            let y_scale: REAL = (2540.0f64 / header.DpiY as core::ffi::c_double) as REAL;
            let mut buffer: *mut BYTE = core::ptr::null_mut();
            let mut buffer_size: UINT = 0;

            gdi_bounds_rc = header.__bindgen_anon_1.EmfHeader.rclBounds;
            if gdi_bounds_rc.right > gdi_bounds_rc.left && gdi_bounds_rc.bottom > gdi_bounds_rc.top
            {
                let af_min: *mut GpPointF = core::ptr::addr_of_mut!((*metafile).auto_frame_min);
                let af_max: *mut GpPointF = core::ptr::addr_of_mut!((*metafile).auto_frame_max);

                (*af_min).X = fmin(
                    (*af_min).X as core::ffi::c_double,
                    gdi_bounds_rc.left as core::ffi::c_double,
                ) as REAL;
                (*af_min).Y = fmin(
                    (*af_min).Y as core::ffi::c_double,
                    gdi_bounds_rc.top as core::ffi::c_double,
                ) as REAL;
                (*af_max).X = fmax(
                    (*af_max).X as core::ffi::c_double,
                    gdi_bounds_rc.right as core::ffi::c_double,
                ) as REAL;
                (*af_max).Y = fmax(
                    (*af_max).Y as core::ffi::c_double,
                    gdi_bounds_rc.bottom as core::ffi::c_double,
                ) as REAL;
            }

            bounds_rc.left = floorf(
                (*metafile).auto_frame_min.X as core::ffi::c_float * x_scale as core::ffi::c_float,
            ) as LONG;
            bounds_rc.top = floorf(
                (*metafile).auto_frame_min.Y as core::ffi::c_float * y_scale as core::ffi::c_float,
            ) as LONG;
            bounds_rc.right = ceilf(
                (*metafile).auto_frame_max.X as core::ffi::c_float * x_scale as core::ffi::c_float,
            ) as LONG;
            bounds_rc.bottom = ceilf(
                (*metafile).auto_frame_max.Y as core::ffi::c_float * y_scale as core::ffi::c_float,
            ) as LONG;

            buffer_size = GetEnhMetaFileBits(
                (*metafile).hemf,
                0,
                core::ptr::null_mut(),
            );
            buffer = malloc(buffer_size as size_t) as *mut BYTE;
            if !buffer.is_null() {
                let mut new_hemf: HENHMETAFILE = core::ptr::null_mut();

                GetEnhMetaFileBits((*metafile).hemf, buffer_size, buffer as LPBYTE);

                (*(buffer as *mut ENHMETAHEADER)).rclFrame = bounds_rc;

                new_hemf = SetEnhMetaFileBits(buffer_size, buffer);

                if !new_hemf.is_null() {
                    DeleteEnhMetaFile((*metafile).hemf);
                    (*metafile).hemf = new_hemf;
                } else {
                    stat = OutOfMemory;
                }

                free(buffer as *mut core::ffi::c_void);
            } else {
                stat = OutOfMemory;
            }

            if stat == Ok_0 {
                stat = GdipGetMetafileHeaderFromEmf(
                    (*metafile).hemf,
                    core::ptr::addr_of_mut!(header),
                );
            }
        }
        if stat == Ok_0 {
            (*metafile).bounds.X = header.X as REAL;
            (*metafile).bounds.Y = header.Y as REAL;
            (*metafile).bounds.Width = header.Width as REAL;
            (*metafile).bounds.Height = header.Height as REAL;
        }
    }

    if stat == Ok_0 && !(*metafile).record_stream.is_null() {
        let mut buffer_0: *mut BYTE = core::ptr::null_mut();
        let mut buffer_size_0: UINT = 0;

        buffer_size_0 = GetEnhMetaFileBits(
            (*metafile).hemf,
            0,
            core::ptr::null_mut(),
        );

        buffer_0 = malloc(buffer_size_0 as size_t) as *mut BYTE;
        if !buffer_0.is_null() {
            let mut hr: HRESULT;

            GetEnhMetaFileBits((*metafile).hemf, buffer_size_0, buffer_0 as LPBYTE);

            hr = IStream_Write(
                (*metafile).record_stream,
                buffer_0 as *const core::ffi::c_void,
                buffer_size_0 as ULONG,
                core::ptr::null_mut(),
            );

            if hr < 0 {
                stat = hresult_to_status(hr);
            }

            free(buffer_0 as *mut core::ffi::c_void);
        } else {
            stat = OutOfMemory;
        }
    }

    if !(*metafile).record_stream.is_null() {
        IStream_Release((*metafile).record_stream);
        (*metafile).record_stream = core::ptr::null_mut();
    }

    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetHemfFromMetafile(metafile: *mut GpMetafile, hEmf: *mut HENHMETAFILE) -> GpStatus {
    TRACE!("(%p,%p)\n", metafile, hEmf);
    if metafile.is_null() || hEmf.is_null() || (*metafile).hemf.is_null() {
        return 2; // InvalidParameter
    }
    *hEmf = (*metafile).hemf;
    (*metafile).hemf = core::ptr::null_mut();
    return 0; // Ok_0
}

unsafe extern "C" fn METAFILE_PlaybackGetDC(metafile: *mut GpMetafile) -> GpStatus {
    let mut stat: GpStatus = Ok_0;
    stat = GdipGetDC(
        (*metafile).playback_graphics,
        core::ptr::addr_of_mut!((*metafile).playback_dc),
    );
    return stat;
}

unsafe extern "C" fn METAFILE_PlaybackReleaseDC(metafile: *mut GpMetafile) {
    if !(*metafile).playback_dc.is_null() {
        GdipReleaseDC((*metafile).playback_graphics, (*metafile).playback_dc);
        (*metafile).playback_dc = core::ptr::null_mut();
    }
}

unsafe extern "C" fn METAFILE_PlaybackUpdateClip(metafile: *mut GpMetafile) -> GpStatus {
    let mut stat: GpStatus;
    stat = GdipCombineRegionRegion((*(*metafile).playback_graphics).clip, (*metafile).base_clip, CombineModeReplace);
    if stat == Ok_0 {
        stat = GdipCombineRegionRegion((*(*metafile).playback_graphics).clip, (*metafile).clip, CombineModeIntersect);
    }
    return stat;
}

unsafe extern "C" fn METAFILE_PlaybackUpdateWorldTransform(metafile: *mut GpMetafile) -> GpStatus {
    let mut real_transform: *mut GpMatrix = core::ptr::null_mut();
    let mut stat: GpStatus;

    stat = GdipCreateMatrix3(
        core::ptr::addr_of_mut!((*metafile).src_rect),
        core::ptr::addr_of_mut!((*metafile).playback_points) as *mut GpPointF,
        core::ptr::addr_of_mut!(real_transform),
    );

    if stat as u32 == Ok_0 as i32 as u32 {
        let mut scale_x: REAL = units_to_pixels(
            1.0f32,
            (*metafile).page_unit,
            (*metafile).logical_dpix,
            (*metafile).printer_display,
        );
        let mut scale_y: REAL = units_to_pixels(
            1.0f32,
            (*metafile).page_unit,
            (*metafile).logical_dpiy,
            (*metafile).printer_display,
        );

        if (*metafile).page_unit as u32 != UnitDisplay as i32 as u32 {
            scale_x *= (*metafile).page_scale;
            scale_y *= (*metafile).page_scale;
        }

        stat = GdipScaleMatrix(real_transform, scale_x, scale_y, MatrixOrderPrepend);

        if stat as u32 == Ok_0 as i32 as u32 {
            stat = GdipMultiplyMatrix(
                real_transform,
                (*metafile).world_transform,
                MatrixOrderPrepend,
            );
        }

        if stat as u32 == Ok_0 as i32 as u32 {
            stat = GdipSetWorldTransform((*metafile).playback_graphics, real_transform);
        }

        GdipDeleteMatrix(real_transform);
    }

    return stat;
}

unsafe extern "C" fn metafile_set_object_table_entry(
    metafile: *mut GpMetafile,
    id: BYTE,
    type_: BYTE,
    object: *mut core::ffi::c_void,
) {
    metafile_free_object_table_entry(metafile, id);
    (*metafile).objtable[id as usize].type_ = type_ as EmfPlusObjectType;
    (*metafile).objtable[id as usize].u.object = object;
}

unsafe extern "C" fn metafile_deserialize_image(
    record_data: *const BYTE,
    mut data_size: UINT,
    image: *mut *mut GpImage,
) -> GpStatus {
    let data: *mut EmfPlusImage = record_data as *mut EmfPlusImage;
    let mut status: GpStatus = Ok_0;

    *image = core::ptr::null_mut();

    if data_size < core::mem::offset_of!(EmfPlusImage, ImageData) as UINT {
        return InvalidParameter;
    }
    data_size -= core::mem::offset_of!(EmfPlusImage, ImageData) as UINT;

    match (*data).Type {
        ImageDataTypeBitmap => {
            let bitmapdata: *mut EmfPlusBitmap = core::ptr::addr_of_mut!((*data).ImageData.bitmap);

            if data_size <= core::mem::offset_of!(EmfPlusBitmap, BitmapData) as UINT {
                return InvalidParameter;
            }
            data_size -= core::mem::offset_of!(EmfPlusBitmap, BitmapData) as UINT;

            match (*bitmapdata).Type as INT {
                BitmapDataTypePixel => {
                    let mut palette: *mut ColorPalette;
                    let mut scan0: *mut BYTE;

                    if ((*bitmapdata).PixelFormat & PixelFormatIndexed as UINT) != 0 {
                        let palette_obj: *mut EmfPlusPalette =
                            core::ptr::addr_of_mut!((*bitmapdata).BitmapData) as *mut BYTE
                                as *mut EmfPlusPalette;
                        let mut palette_size: UINT =
                            core::mem::offset_of!(EmfPlusPalette, PaletteEntries) as UINT;

                        if data_size <= palette_size {
                            return InvalidParameter;
                        }
                        palette_size = palette_size.wrapping_add(
                            (*palette_obj)
                                .PaletteCount
                                .wrapping_mul(core::mem::size_of::<EmfPlusARGB>() as UINT),
                        );

                        if data_size < palette_size {
                            return InvalidParameter;
                        }
                        data_size -= palette_size;

                        palette = core::ptr::addr_of_mut!((*bitmapdata).BitmapData) as *mut BYTE
                            as *mut ColorPalette;
                        scan0 = (core::ptr::addr_of_mut!((*bitmapdata).BitmapData) as *mut BYTE)
                            .add(palette_size as usize);
                    } else {
                        palette = core::ptr::null_mut();
                        scan0 = core::ptr::addr_of_mut!((*bitmapdata).BitmapData) as *mut BYTE;
                    }

                    if data_size < (*bitmapdata).Height.wrapping_mul((*bitmapdata).Stride) {
                        return InvalidParameter;
                    }

                    status = GdipCreateBitmapFromScan0(
                        (*bitmapdata).Width as INT,
                        (*bitmapdata).Height as INT,
                        (*bitmapdata).Stride as INT,
                        (*bitmapdata).PixelFormat as PixelFormat,
                        scan0,
                        image as *mut *mut GpBitmap,
                    );
                    if status == Ok_0 && !palette.is_null() {
                        status = GdipSetImagePalette(*image, palette);
                        if status != Ok_0 {
                            GdipDisposeImage(*image);
                            *image = core::ptr::null_mut();
                        }
                    }
                }
                BitmapDataTypeCompressed => {
                    let mut factory: *mut IWICImagingFactory = core::ptr::null_mut();
                    let mut stream: *mut IWICStream = core::ptr::null_mut();
                    let mut hr: HRESULT;

                    if WICCreateImagingFactory_Proxy(
                        WINCODEC_SDK_VERSION as UINT,
                        core::ptr::addr_of_mut!(factory),
                    ) != S_OK
                    {
                        return GenericError;
                    }

                    hr = IWICImagingFactory_CreateStream(factory, core::ptr::addr_of_mut!(stream));
                    IWICImagingFactory_Release(factory);
                    if hr != S_OK {
                        return GenericError;
                    }

                    if IWICStream_InitializeFromMemory(
                        stream,
                        core::ptr::addr_of_mut!((*bitmapdata).BitmapData) as *mut BYTE,
                        data_size as DWORD,
                    ) == S_OK
                    {
                        status = GdipCreateBitmapFromStream(
                            stream as *mut IStream,
                            image as *mut *mut GpBitmap,
                        );
                    } else {
                        status = GenericError;
                    }

                    IWICStream_Release(stream);
                }
                _ => {
                    WARN!("Invalid bitmap type %ld.\n", (*bitmapdata).Type);
                    return InvalidParameter;
                }
            }
        }
        ImageDataTypeMetafile => {
            let metafiledata: *mut EmfPlusMetafile =
                core::ptr::addr_of_mut!((*data).ImageData.metafile);

            if data_size <= core::mem::offset_of!(EmfPlusMetafile, MetafileData) as UINT {
                return InvalidParameter;
            }
            data_size -= core::mem::offset_of!(EmfPlusMetafile, MetafileData) as UINT;

            match (*metafiledata).Type {
                MetafileTypeEmf | MetafileTypeEmfPlusOnly | MetafileTypeEmfPlusDual => {
                    let mut hemf: HENHMETAFILE = core::ptr::null_mut();

                    hemf = SetEnhMetaFileBits(
                        data_size,
                        core::ptr::addr_of_mut!((*metafiledata).MetafileData) as *mut BYTE,
                    );

                    if hemf.is_null() {
                        return GenericError;
                    }

                    status = GdipCreateMetafileFromEmf(
                        hemf,
                        TRUE,
                        image as *mut *mut GpMetafile,
                    );

                    if status != Ok_0 {
                        DeleteEnhMetaFile(hemf);
                    }
                }
                _ => {
                    FIXME!("metafile type %ld not supported.\n", (*metafiledata).Type);
                    return NotImplemented;
                }
            }
        }
        _ => {
            FIXME!("image type %d not supported.\n", (*data).Type);
            return NotImplemented;
        }
    }

    return status;
}

unsafe extern "C" fn metafile_deserialize_path(
    record_data: *const BYTE,
    mut data_size: UINT,
    path: *mut *mut GpPath,
) -> GpStatus {
    let data: *mut EmfPlusPath = record_data as *mut EmfPlusPath;
    let mut types: *mut BYTE = core::ptr::null_mut::<BYTE>();
    let mut size: UINT = 0;
    let mut i: DWORD = 0;

    *path = core::ptr::null_mut::<GpPath>();

    if data_size <= core::mem::offset_of!(EmfPlusPath, data) as UINT {
        return InvalidParameter;
    }
    data_size = data_size.wrapping_sub(core::mem::offset_of!(EmfPlusPath, data) as UINT);

    if (*data).PathPointFlags & 0x800 != 0 {
        /* R */
        WINE_FIXME!("RLE encoded path data is not supported.\n");
        return NotImplemented;
    } else {
        if (*data).PathPointFlags & 0x4000 != 0 {
            /* C */
            size = core::mem::size_of::<EmfPlusPoint>() as UINT;
        } else {
            size = core::mem::size_of::<EmfPlusPointF>() as UINT;
        }
        size = (size as core::ffi::c_ulonglong)
            .wrapping_add(core::mem::size_of::<BYTE>() as usize as core::ffi::c_ulonglong)
            as UINT;
        size = (size as core::ffi::c_uint)
            .wrapping_mul((*data).PathPointCount as core::ffi::c_uint) as UINT;
    }

    if data_size < size {
        return InvalidParameter;
    }

    if (*data).PathPointCount != 0 {
        if (*data).PathPointFlags & 0x4000 != 0 {
            /* C */
            let points: *mut EmfPlusPoint =
                core::ptr::addr_of_mut!((*data).data) as *mut BYTE as *mut EmfPlusPoint;
            let temp: *mut GpPointF = malloc(
                (core::mem::size_of::<GpPointF>() as size_t)
                    .wrapping_mul((*data).PathPointCount as size_t),
            ) as *mut GpPointF;

            i = 0 as DWORD;
            while i < (*data).PathPointCount {
                (*temp.offset(i as isize)).X = (*points.offset(i as isize)).X as REAL;
                (*temp.offset(i as isize)).Y = (*points.offset(i as isize)).Y as REAL;
                i = i.wrapping_add(1);
            }

            types = points.offset(i as isize) as *mut BYTE;
            GdipCreatePath2(
                temp,
                types,
                (*data).PathPointCount as INT,
                FillModeAlternate,
                path,
            );
            free(temp as *mut core::ffi::c_void);
        } else {
            let points_0: *mut EmfPlusPointF =
                core::ptr::addr_of_mut!((*data).data) as *mut BYTE as *mut EmfPlusPointF;
            types = points_0.offset((*data).PathPointCount as isize) as *mut BYTE;
            return GdipCreatePath2(
                points_0 as *mut GpPointF,
                types,
                (*data).PathPointCount as INT,
                FillModeAlternate,
                path,
            );
        }
    } else {
        return GdipCreatePath(FillModeAlternate, path);
    }

    return Ok_0;
}

unsafe extern "C" fn metafile_read_region_node(
    mut mbuf: *mut memory_buffer,
    mut region: *mut GpRegion,
    mut node: *mut region_element,
    mut count: *mut UINT,
) -> GpStatus {
    let mut type_0: *const DWORD = ::core::ptr::null::<DWORD>();
    let mut status: GpStatus = Ok_0;
    type_0 = buffer_read(mbuf, ::core::mem::size_of::<DWORD>() as INT) as *const DWORD;
    if type_0.is_null() {
        return Ok_0;
    }
    (*node).type_ = *type_0;
    match (*node).type_ {
        0 | 1 | 2 | 3 | 4 | 5 => {
            // CombineModeReplace..CombineModeComplement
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
            status = metafile_read_region_node(mbuf, region, left, count);
            if status as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
                status = metafile_read_region_node(mbuf, region, right, count);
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
        268435456 => {
            // RegionDataRect
            let mut rect: *const EmfPlusRectF = ::core::ptr::null::<EmfPlusRectF>();
            rect = buffer_read(mbuf, ::core::mem::size_of::<EmfPlusRectF>() as INT)
                as *const EmfPlusRectF;
            if rect.is_null() {
                return InvalidParameter;
            }
            memcpy(
                &raw mut (*node).elementdata.rect as *mut ::core::ffi::c_void,
                rect as *const ::core::ffi::c_void,
                ::core::mem::size_of::<EmfPlusRectF>() as size_t,
            );
            *count = (*count).wrapping_add(1 as UINT);
            return Ok_0;
        }
        268435457 => {
            // RegionDataPath
            let mut path_data: *const BYTE = ::core::ptr::null::<BYTE>();
            let mut data_size: *const UINT = ::core::ptr::null::<UINT>();
            let mut path: *mut GpPath = ::core::ptr::null_mut::<GpPath>();
            data_size = buffer_read(
                mbuf,
                FIELD_OFFSET!(EmfPlusRegionNodePath, RegionNodePath) as INT,
            ) as *const UINT;
            if data_size.is_null() {
                return InvalidParameter;
            }
            path_data = buffer_read(mbuf, *data_size as INT) as *const BYTE;
            if path_data.is_null() {
                return InvalidParameter;
            }
            status = metafile_deserialize_path(path_data, *data_size, &raw mut path);
            if status as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
                (*node).elementdata.path = path;
                *count = (*count).wrapping_add(1 as UINT);
            }
            return Ok_0;
        }
        268435458 | 268435459 => {
            // RegionDataEmptyRect, RegionDataInfiniteRect
            *count = (*count).wrapping_add(1 as UINT);
            return Ok_0;
        }
        _ => {
            FIXME!("element type %#lx is not supported\n", *type_0);
        }
    }
    return InvalidParameter;
}

unsafe extern "C" fn metafile_deserialize_region(record_data: *const BYTE, data_size: UINT, region: *mut *mut GpRegion) -> GpStatus {
    let mut mbuf: memory_buffer = memory_buffer {
        buffer: core::ptr::null::<BYTE>(),
        size: 0,
        pos: 0,
    };
    let mut status: GpStatus;
    let mut count: UINT;

    *region = core::ptr::null_mut();

    init_memory_buffer(core::ptr::addr_of_mut!(mbuf), record_data, data_size as INT);

    if buffer_read(core::ptr::addr_of_mut!(mbuf), core::mem::offset_of!(EmfPlusRegion, RegionNode) as INT).is_null() {
        return InvalidParameter;
    }

    status = GdipCreateRegion(region);
    if status != Ok_0 {
        return status;
    }

    count = 0;
    status = metafile_read_region_node(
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
        *region = core::ptr::null_mut();
    }

    return status;
}

unsafe extern "C" fn metafile_deserialize_brush(record_data: *const BYTE, data_size: UINT, brush: *mut *mut GpBrush) -> GpStatus {
    const header_size: UINT = core::mem::offset_of!(EmfPlusBrush, BrushData) as UINT;
    let data: *mut EmfPlusBrush = record_data as *mut EmfPlusBrush;
    let mut transform: *mut EmfPlusTransformMatrix = core::ptr::null_mut();
    let mut brushflags: DWORD;
    let mut status: GpStatus = Ok_0;
    let mut offset: UINT;

    *brush = core::ptr::null_mut();

    if data_size < header_size {
        return InvalidParameter;
    }

    match (*data).Type {
        // BrushTypeSolidColor
        0 => {
            if data_size != header_size + core::mem::size_of::<EmfPlusSolidBrushData>() as UINT {
                return InvalidParameter;
            }

            status = GdipCreateSolidFill((*data).BrushData.solid.SolidColor, brush as *mut *mut GpSolidFill);
        }
        // BrushTypeHatchFill
        1 => {
            if data_size != header_size + core::mem::size_of::<EmfPlusHatchBrushData>() as UINT {
                return InvalidParameter;
            }

            status = GdipCreateHatchBrush(
                (*data).BrushData.hatch.HatchStyle,
                (*data).BrushData.hatch.ForeColor,
                (*data).BrushData.hatch.BackColor,
                brush as *mut *mut GpHatch,
            );
        }
        // BrushTypeTextureFill
        2 => {
            let mut image: *mut GpImage = core::ptr::null_mut();

            offset = header_size + core::mem::offset_of!(EmfPlusTextureBrushData, OptionalData) as UINT;
            if data_size <= offset {
                return InvalidParameter;
            }

            brushflags = (*data).BrushData.texture.BrushDataFlags;
            if brushflags & BrushDataTransform != 0 {
                if data_size <= offset + core::mem::size_of::<EmfPlusTransformMatrix>() as UINT {
                    return InvalidParameter;
                }
                transform = record_data.add(offset as usize) as *mut EmfPlusTransformMatrix;
                offset += core::mem::size_of::<EmfPlusTransformMatrix>() as UINT;
            }

            status = metafile_deserialize_image(
                record_data.add(offset as usize),
                data_size - offset,
                core::ptr::addr_of_mut!(image),
            );
            if status != Ok_0 {
                return status;
            }

            status = GdipCreateTexture(
                image,
                (*data).BrushData.texture.WrapMode as GpWrapMode,
                brush as *mut *mut GpTexture,
            );
            if status == Ok_0 && !transform.is_null() && (brushflags & BrushDataDoNotTransform) == 0 {
                GdipSetTextureTransform(*brush as *mut GpTexture, transform as *const GpMatrix);
            }

            GdipDisposeImage(image);
            // C `break;` ends the case; a Rust match arm ends by falling through, so nothing is emitted.
        }
        // BrushTypeLinearGradient
        4 => {
            let mut gradient: *mut GpLineGradient = core::ptr::null_mut();
            let mut rect: GpRectF = RectF {
                X: 0.0,
                Y: 0.0,
                Width: 0.0,
                Height: 0.0,
            };
            let mut position_count: UINT = 0;

            offset = header_size + core::mem::offset_of!(EmfPlusLinearGradientBrushData, OptionalData) as UINT;
            if data_size < offset {
                return InvalidParameter;
            }

            brushflags = (*data).BrushData.lineargradient.BrushDataFlags;
            if (brushflags & BrushDataPresetColors) != 0
                && (brushflags & (BrushDataBlendFactorsH | BrushDataBlendFactorsV)) != 0
            {
                return InvalidParameter;
            }

            if brushflags & BrushDataTransform != 0 {
                if data_size < offset + core::mem::size_of::<EmfPlusTransformMatrix>() as UINT {
                    return InvalidParameter;
                }
                transform = record_data.add(offset as usize) as *mut EmfPlusTransformMatrix;
                offset += core::mem::size_of::<EmfPlusTransformMatrix>() as UINT;
            }

            if (brushflags & (BrushDataPresetColors | BrushDataBlendFactorsH | BrushDataBlendFactorsV)) != 0 {
                // Number of factors/preset colors.
                if data_size <= offset + core::mem::size_of::<DWORD>() as UINT {
                    return InvalidParameter;
                }
                position_count = *(record_data.add(offset as usize) as *const DWORD);
                offset += core::mem::size_of::<DWORD>() as UINT;
            }

            if brushflags & BrushDataPresetColors != 0 {
                if data_size
                    != offset
                        + position_count
                            * (core::mem::size_of::<f32>() as UINT + core::mem::size_of::<EmfPlusARGB>() as UINT)
                {
                    return InvalidParameter;
                }
            } else if brushflags & BrushDataBlendFactorsH != 0 {
                if data_size != offset + position_count * 2 * core::mem::size_of::<f32>() as UINT {
                    return InvalidParameter;
                }
            }

            rect.X = (*data).BrushData.lineargradient.RectF.X;
            rect.Y = (*data).BrushData.lineargradient.RectF.Y;
            rect.Width = (*data).BrushData.lineargradient.RectF.Width;
            rect.Height = (*data).BrushData.lineargradient.RectF.Height;

            status = GdipCreateLineBrushFromRect(
                core::ptr::addr_of_mut!(rect),
                (*data).BrushData.lineargradient.StartColor,
                (*data).BrushData.lineargradient.EndColor,
                LinearGradientModeHorizontal,
                (*data).BrushData.lineargradient.WrapMode as GpWrapMode,
                core::ptr::addr_of_mut!(gradient),
            );
            if status == Ok_0 {
                if !transform.is_null() {
                    status = GdipSetLineTransform(gradient, transform as *const GpMatrix);
                }

                if status == Ok_0 {
                    if brushflags & BrushDataPresetColors != 0 {
                        status = GdipSetLinePresetBlend(
                            gradient,
                            (record_data.add(offset as usize)
                                .add(position_count as usize * core::mem::size_of::<REAL>())) as *mut ARGB,
                            record_data.add(offset as usize) as *mut REAL,
                            position_count as INT,
                        );
                    } else if brushflags & BrushDataBlendFactorsH != 0 {
                        status = GdipSetLineBlend(
                            gradient,
                            (record_data.add(offset as usize)
                                .add(position_count as usize * core::mem::size_of::<REAL>())) as *mut REAL,
                            record_data.add(offset as usize) as *mut REAL,
                            position_count as INT,
                        );
                    }

                    if brushflags & BrushDataIsGammaCorrected != 0 {
                        FIXME!("BrushDataIsGammaCorrected is not handled.\n");
                    }
                }
            }

            if status == Ok_0 {
                *brush = gradient as *mut GpBrush;
            } else {
                GdipDeleteBrush(gradient as *mut GpBrush);
            }

            // C break: ends the switch arm; a Rust match arm that falls through continues after the match, the same place.
        }
        _ => {
            FIXME!("brush type %lu is not supported.\n", (*data).Type);
            return NotImplemented;
        }
    }

    return status;
}

unsafe extern "C" fn metafile_deserialize_custom_line_cap(
    record_data: *const BYTE,
    data_size: UINT,
    cap: *mut *mut GpCustomLineCap,
) -> GpStatus {
    let custom_cap_data: *mut EmfPlusCustomStartCapData =
        record_data as *mut EmfPlusCustomStartCapData;
    let mut line_cap: *mut EmfPlusCustomLineCap = core::ptr::null_mut();
    let mut status: GpStatus = Ok_0;
    let mut offset: UINT = 0;

    *cap = core::ptr::null_mut();

    if data_size < core::mem::offset_of!(EmfPlusCustomStartCapData, data) as UINT {
        return InvalidParameter;
    }
    if data_size
        < (core::mem::offset_of!(EmfPlusCustomStartCapData, data) as UINT)
            .wrapping_add((*custom_cap_data).CustomStartCapSize)
    {
        return InvalidParameter;
    }
    offset = core::mem::offset_of!(EmfPlusCustomStartCapData, data) as UINT;
    line_cap = record_data.add(offset as usize) as *mut EmfPlusCustomLineCap;

    if data_size
        < offset.wrapping_add(core::mem::offset_of!(EmfPlusCustomLineCap, CustomLineCapData) as UINT)
    {
        return InvalidParameter;
    }
    offset = offset
        .wrapping_add(core::mem::offset_of!(EmfPlusCustomLineCap, CustomLineCapData) as UINT);

    if (*line_cap).Type == CustomLineCapTypeAdjustableArrow as DWORD {
        let arrow_data: *mut EmfPlusCustomLineCapArrowData =
            record_data.add(offset as usize) as *mut EmfPlusCustomLineCapArrowData;
        let mut arrow_cap: *mut GpAdjustableArrowCap = core::ptr::null_mut();

        if data_size
            < offset.wrapping_add(core::mem::size_of::<EmfPlusCustomLineCapArrowData>() as UINT)
        {
            return InvalidParameter;
        }

        status = GdipCreateAdjustableArrowCap(
            (*arrow_data).Height,
            (*arrow_data).Width,
            (*arrow_data).FillState,
            core::ptr::addr_of_mut!(arrow_cap),
        );
        if status as u64 != 0 {
            return status;
        }

        'arrow_cap_failed: {
            status = GdipSetAdjustableArrowCapMiddleInset(arrow_cap, (*arrow_data).MiddleInset);
            if status as u64 != 0 {
                break 'arrow_cap_failed;
            }
            status = GdipSetCustomLineCapStrokeCaps(
                arrow_cap as *mut GpCustomLineCap,
                (*arrow_data).LineStartCap as GpLineCap,
                (*arrow_data).LineEndCap as GpLineCap,
            );
            if status as u64 != 0 {
                break 'arrow_cap_failed;
            }
            status = GdipSetCustomLineCapStrokeJoin(
                arrow_cap as *mut GpCustomLineCap,
                (*arrow_data).LineJoin as GpLineJoin,
            );
            if status as u64 != 0 {
                break 'arrow_cap_failed;
            }
            status = GdipSetCustomLineCapWidthScale(
                arrow_cap as *mut GpCustomLineCap,
                (*arrow_data).WidthScale,
            );
            if status as u64 != 0 {
                break 'arrow_cap_failed;
            }

            *cap = arrow_cap as *mut GpCustomLineCap;
            return Ok_0;
        }
        GdipDeleteCustomLineCap(arrow_cap as *mut GpCustomLineCap);
        return status;
    } else {
        let mut path: *mut GpPath = core::ptr::null_mut();
        let mut fill_path: *mut GpPath = core::ptr::null_mut();
        let mut stroke_path: *mut GpPath = core::ptr::null_mut();
        let line_cap_data: *mut EmfPlusCustomLineCapData =
            record_data.add(offset as usize) as *mut EmfPlusCustomLineCapData;
        let mut line_cap_0: *mut GpCustomLineCap = core::ptr::null_mut();
        let mut status_0: GpStatus = Ok_0;

        if data_size
            < offset.wrapping_add(
                core::mem::offset_of!(EmfPlusCustomLineCapData, OptionalData) as UINT,
            )
        {
            return InvalidParameter;
        }
        offset = offset.wrapping_add(
            core::mem::offset_of!(EmfPlusCustomLineCapData, OptionalData) as UINT,
        );

        if (*line_cap_data).CustomLineCapDataFlags == CustomLineCapDataFillPath as DWORD {
            let fill_path_0: *mut EmfPlusCustomLineCapDataFillPath =
                record_data.add(offset as usize) as *mut EmfPlusCustomLineCapDataFillPath;

            if data_size
                < offset.wrapping_add(
                    core::mem::offset_of!(EmfPlusCustomLineCapDataFillPath, FillPath) as UINT,
                )
            {
                return InvalidParameter;
            }
            if data_size < offset.wrapping_add((*fill_path_0).FillPathLength as UINT) {
                return InvalidParameter;
            }

            offset = offset.wrapping_add(
                core::mem::offset_of!(EmfPlusCustomLineCapDataFillPath, FillPath) as UINT,
            );
        } else {
            let line_path: *mut EmfPlusCustomLineCapDataLinePath =
                record_data.add(offset as usize) as *mut EmfPlusCustomLineCapDataLinePath;

            if data_size
                < offset.wrapping_add(
                    core::mem::offset_of!(EmfPlusCustomLineCapDataLinePath, LinePath) as UINT,
                )
            {
                return InvalidParameter;
            }
            if data_size < offset.wrapping_add((*line_path).LinePathLength as UINT) {
                return InvalidParameter;
            }

            offset = offset.wrapping_add(
                core::mem::offset_of!(EmfPlusCustomLineCapDataLinePath, LinePath) as UINT,
            );
        }

        status_0 = metafile_deserialize_path(
            record_data.add(offset as usize),
            data_size.wrapping_sub(offset),
            core::ptr::addr_of_mut!(path),
        );
        if status_0 as u64 != 0 {
            return status_0;
        }

        if (*line_cap_data).CustomLineCapDataFlags == CustomLineCapDataFillPath as DWORD {
            fill_path = path;
        } else {
            stroke_path = path;
        }

        'default_cap_failed: {
            status_0 = GdipCreateCustomLineCap(
                fill_path,
                stroke_path,
                (*line_cap_data).BaseCap as GpLineCap,
                (*line_cap_data).BaseInset,
                core::ptr::addr_of_mut!(line_cap_0),
            );
            if status_0 as u64 != 0 {
                break 'default_cap_failed;
            }
            status_0 = GdipSetCustomLineCapStrokeCaps(
                line_cap_0,
                (*line_cap_data).StrokeStartCap as GpLineCap,
                (*line_cap_data).StrokeEndCap as GpLineCap,
            );
            if status_0 as u64 != 0 {
                break 'default_cap_failed;
            }
            status_0 = GdipSetCustomLineCapStrokeJoin(
                line_cap_0,
                (*line_cap_data).StrokeJoin as GpLineJoin,
            );
            if status_0 as u64 != 0 {
                break 'default_cap_failed;
            }
            status_0 = GdipSetCustomLineCapWidthScale(line_cap_0, (*line_cap_data).WidthScale);
            if status_0 as u64 != 0 {
                break 'default_cap_failed;
            }

            GdipDeletePath(path);
            *cap = line_cap_0;
            return Ok_0;
        }
        if !line_cap_0.is_null() {
            GdipDeleteCustomLineCap(line_cap_0);
        }
        GdipDeletePath(path);
        return status_0;
    }
}

unsafe extern "C" fn metafile_get_pen_brush_data_offset(
    data: *mut EmfPlusPen,
    data_size: UINT,
    ret: *mut DWORD,
) -> GpStatus {
    let pendata: *mut EmfPlusPenData =
        core::ptr::addr_of_mut!((*data).data) as *mut BYTE as *mut EmfPlusPenData;
    let mut offset: DWORD = core::mem::offset_of!(EmfPlusPen, data) as DWORD;

    if data_size <= offset {
        return InvalidParameter;
    }

    offset = offset.wrapping_add(core::mem::offset_of!(EmfPlusPenData, OptionalData) as DWORD);
    if data_size <= offset {
        return InvalidParameter;
    }

    if (*pendata).PenDataFlags & PenDataTransform as DWORD != 0 {
        offset = offset.wrapping_add(core::mem::size_of::<EmfPlusTransformMatrix>() as DWORD);
    }

    if (*pendata).PenDataFlags & PenDataStartCap as DWORD != 0 {
        offset = offset.wrapping_add(core::mem::size_of::<DWORD>() as DWORD);
    }

    if (*pendata).PenDataFlags & PenDataEndCap as DWORD != 0 {
        offset = offset.wrapping_add(core::mem::size_of::<DWORD>() as DWORD);
    }

    if (*pendata).PenDataFlags & PenDataJoin as DWORD != 0 {
        offset = offset.wrapping_add(core::mem::size_of::<DWORD>() as DWORD);
    }

    if (*pendata).PenDataFlags & PenDataMiterLimit as DWORD != 0 {
        offset = offset.wrapping_add(core::mem::size_of::<REAL>() as DWORD);
    }

    if (*pendata).PenDataFlags & PenDataLineStyle as DWORD != 0 {
        offset = offset.wrapping_add(core::mem::size_of::<DWORD>() as DWORD);
    }

    if (*pendata).PenDataFlags & PenDataDashedLineCap as DWORD != 0 {
        offset = offset.wrapping_add(core::mem::size_of::<DWORD>() as DWORD);
    }

    if (*pendata).PenDataFlags & PenDataDashedLineOffset as DWORD != 0 {
        offset = offset.wrapping_add(core::mem::size_of::<REAL>() as DWORD);
    }

    if (*pendata).PenDataFlags & PenDataDashedLine as DWORD != 0 {
        let dashedline: *mut EmfPlusDashedLineData =
            (data as *mut BYTE).offset(offset as isize) as *mut EmfPlusDashedLineData;

        offset = offset.wrapping_add(core::mem::offset_of!(EmfPlusDashedLineData, data) as DWORD);
        if data_size <= offset {
            return InvalidParameter;
        }

        offset = offset.wrapping_add(
            ((*dashedline).DashedLineDataSize as usize)
                .wrapping_mul(core::mem::size_of::<f32>()) as DWORD,
        );
    }

    if (*pendata).PenDataFlags & PenDataNonCenter as DWORD != 0 {
        offset = offset.wrapping_add(core::mem::size_of::<DWORD>() as DWORD);
    }

    if (*pendata).PenDataFlags & PenDataCompoundLine as DWORD != 0 {
        let compoundline: *mut EmfPlusCompoundLineData =
            (data as *mut BYTE).offset(offset as isize) as *mut EmfPlusCompoundLineData;

        offset = offset.wrapping_add(core::mem::offset_of!(EmfPlusCompoundLineData, data) as DWORD);
        if data_size <= offset {
            return InvalidParameter;
        }

        offset = offset.wrapping_add(
            ((*compoundline).CompoundLineDataSize as usize)
                .wrapping_mul(core::mem::size_of::<f32>()) as DWORD,
        );
    }

    if (*pendata).PenDataFlags & PenDataCustomStartCap as DWORD != 0 {
        let startcap: *mut EmfPlusCustomStartCapData =
            (data as *mut BYTE).offset(offset as isize) as *mut EmfPlusCustomStartCapData;

        offset = offset.wrapping_add(core::mem::offset_of!(EmfPlusCustomStartCapData, data) as DWORD);
        if data_size <= offset {
            return InvalidParameter;
        }

        offset = offset.wrapping_add((*startcap).CustomStartCapSize);
    }

    if (*pendata).PenDataFlags & PenDataCustomEndCap as DWORD != 0 {
        let endcap: *mut EmfPlusCustomEndCapData =
            (data as *mut BYTE).offset(offset as isize) as *mut EmfPlusCustomEndCapData;

        offset = offset.wrapping_add(core::mem::offset_of!(EmfPlusCustomEndCapData, data) as DWORD);
        if data_size <= offset {
            return InvalidParameter;
        }

        offset = offset.wrapping_add((*endcap).CustomEndCapSize);
    }

    *ret = offset;
    return Ok_0;
}

unsafe extern "C" fn METAFILE_PlaybackObject(
    metafile: *mut GpMetafile,
    flags: UINT,
    mut data_size: UINT,
    record_data: *const BYTE,
) -> GpStatus {
    let type_: BYTE = ((flags >> 8) & 0xff) as BYTE;
    let id: BYTE = (flags & 0xff) as BYTE;
    let mut object: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut status: GpStatus = Ok_0;

    if (type_ as i32) > (ObjectTypeMax as i32) || (id as i32) >= (EmfPlusObjectTableSize as i32) {
        return InvalidParameter;
    }

    match type_ as i32 {
        1 => {
            status = metafile_deserialize_brush(
                record_data,
                data_size,
                core::ptr::addr_of_mut!(object) as *mut *mut GpBrush,
            );
        }
        2 => {
            'pen: {
                let data: *mut EmfPlusPen = record_data as *mut EmfPlusPen;
                let pendata: *mut EmfPlusPenData =
                    core::ptr::addr_of_mut!((*data).data) as *mut BYTE as *mut EmfPlusPenData;
                let mut custom_line_cap: *mut GpCustomLineCap = core::ptr::null_mut();
                let mut brush: *mut GpBrush = core::ptr::null_mut();
                let mut offset: DWORD = 0;
                let mut pen: *mut GpPen = core::ptr::null_mut();

                'penfailed: {
                    status = metafile_get_pen_brush_data_offset(
                        data,
                        data_size,
                        core::ptr::addr_of_mut!(offset),
                    );
                    if status != Ok_0 {
                        return status;
                    }

                    status = metafile_deserialize_brush(
                        record_data.add(offset as usize),
                        data_size.wrapping_sub(offset),
                        core::ptr::addr_of_mut!(brush),
                    );
                    if status != Ok_0 {
                        return status;
                    }

                    status = GdipCreatePen2(
                        brush,
                        (*pendata).PenWidth,
                        (*pendata).PenUnit as GpUnit,
                        core::ptr::addr_of_mut!(pen),
                    );
                    GdipDeleteBrush(brush);
                    if status != Ok_0 {
                        return status;
                    }

                    offset = core::mem::offset_of!(EmfPlusPenData, OptionalData) as DWORD;

                    if (*pendata).PenDataFlags & PenDataTransform as DWORD != 0 {
                        FIXME!("PenDataTransform is not supported.\n");
                        offset = offset.wrapping_add(core::mem::size_of::<EmfPlusTransformMatrix>() as DWORD);
                    }

                    if (*pendata).PenDataFlags & PenDataStartCap as DWORD != 0 {
                        status = GdipSetPenStartCap(
                            pen,
                            *((pendata as *mut BYTE).add(offset as usize) as *mut DWORD) as GpLineCap,
                        );
                        if status != Ok_0 {
                            break 'penfailed;
                        }
                        offset = offset.wrapping_add(core::mem::size_of::<DWORD>() as DWORD);
                    }

                    if (*pendata).PenDataFlags & PenDataEndCap as DWORD != 0 {
                        status = GdipSetPenEndCap(
                            pen,
                            *((pendata as *mut BYTE).add(offset as usize) as *mut DWORD) as GpLineCap,
                        );
                        if status != Ok_0 {
                            break 'penfailed;
                        }
                        offset = offset.wrapping_add(core::mem::size_of::<DWORD>() as DWORD);
                    }

                    if (*pendata).PenDataFlags & PenDataJoin as DWORD != 0 {
                        status = GdipSetPenLineJoin(
                            pen,
                            *((pendata as *mut BYTE).add(offset as usize) as *mut DWORD) as GpLineJoin,
                        );
                        if status != Ok_0 {
                            break 'penfailed;
                        }
                        offset = offset.wrapping_add(core::mem::size_of::<DWORD>() as DWORD);
                    }

                    if (*pendata).PenDataFlags & PenDataMiterLimit as DWORD != 0 {
                        status = GdipSetPenMiterLimit(
                            pen,
                            *((pendata as *mut BYTE).add(offset as usize) as *mut REAL),
                        );
                        if status != Ok_0 {
                            break 'penfailed;
                        }
                        offset = offset.wrapping_add(core::mem::size_of::<REAL>() as DWORD);
                    }

                    if (*pendata).PenDataFlags & PenDataLineStyle as DWORD != 0 {
                        status = GdipSetPenDashStyle(
                            pen,
                            *((pendata as *mut BYTE).add(offset as usize) as *mut DWORD) as GpDashStyle,
                        );
                        if status != Ok_0 {
                            break 'penfailed;
                        }
                        offset = offset.wrapping_add(core::mem::size_of::<DWORD>() as DWORD);
                    }

                    if (*pendata).PenDataFlags & PenDataDashedLineCap as DWORD != 0 {
                        FIXME!("PenDataDashedLineCap is not supported.\n");
                        offset = offset.wrapping_add(core::mem::size_of::<DWORD>() as DWORD);
                    }

                    if (*pendata).PenDataFlags & PenDataDashedLineOffset as DWORD != 0 {
                        status = GdipSetPenDashOffset(
                            pen,
                            *((pendata as *mut BYTE).add(offset as usize) as *mut REAL),
                        );
                        if status != Ok_0 {
                            break 'penfailed;
                        }
                        offset = offset.wrapping_add(core::mem::size_of::<REAL>() as DWORD);
                    }

                    if (*pendata).PenDataFlags & PenDataDashedLine as DWORD != 0 {
                        let dashedline: *mut EmfPlusDashedLineData =
                            (pendata as *mut BYTE).add(offset as usize) as *mut EmfPlusDashedLineData;
                        FIXME!("PenDataDashedLine is not supported.\n");
                        offset = (offset as usize).wrapping_add(
                            core::mem::offset_of!(EmfPlusDashedLineData, data).wrapping_add(
                                ((*dashedline).DashedLineDataSize as usize)
                                    .wrapping_mul(core::mem::size_of::<f32>()),
                            ),
                        ) as DWORD;
                    }

                    if (*pendata).PenDataFlags & PenDataNonCenter as DWORD != 0 {
                        FIXME!("PenDataNonCenter is not supported.\n");
                        offset = offset.wrapping_add(core::mem::size_of::<DWORD>() as DWORD);
                    }

                    if (*pendata).PenDataFlags & PenDataCompoundLine as DWORD != 0 {
                        let compoundline: *mut EmfPlusCompoundLineData =
                            (pendata as *mut BYTE).add(offset as usize) as *mut EmfPlusCompoundLineData;
                        FIXME!("PenDataCompoundLine is not supported.\n");
                        offset = (offset as usize).wrapping_add(
                            core::mem::offset_of!(EmfPlusCompoundLineData, data).wrapping_add(
                                ((*compoundline).CompoundLineDataSize as usize)
                                    .wrapping_mul(core::mem::size_of::<f32>()),
                            ),
                        ) as DWORD;
                    }

                    if (*pendata).PenDataFlags & PenDataCustomStartCap as DWORD != 0 {
                        let startcap: *mut EmfPlusCustomStartCapData =
                            (pendata as *mut BYTE).add(offset as usize) as *mut EmfPlusCustomStartCapData;
                        status = metafile_deserialize_custom_line_cap(
                            startcap as *mut BYTE,
                            data_size,
                            core::ptr::addr_of_mut!(custom_line_cap),
                        );
                        if status != Ok_0 {
                            break 'penfailed;
                        }
                        status = GdipSetPenCustomStartCap(pen, custom_line_cap);
                        GdipDeleteCustomLineCap(custom_line_cap);
                        if status != Ok_0 {
                            break 'penfailed;
                        }
                        offset = offset.wrapping_add(
                            (core::mem::offset_of!(EmfPlusCustomStartCapData, data) as DWORD)
                                .wrapping_add((*startcap).CustomStartCapSize),
                        );
                    }

                    if (*pendata).PenDataFlags & PenDataCustomEndCap as DWORD != 0 {
                        let endcap: *mut EmfPlusCustomEndCapData =
                            (pendata as *mut BYTE).add(offset as usize) as *mut EmfPlusCustomEndCapData;
                        status = metafile_deserialize_custom_line_cap(
                            endcap as *mut BYTE,
                            data_size,
                            core::ptr::addr_of_mut!(custom_line_cap),
                        );
                        if status != Ok_0 {
                            break 'penfailed;
                        }
                        status = GdipSetPenCustomEndCap(pen, custom_line_cap);
                        GdipDeleteCustomLineCap(custom_line_cap);
                        if status != Ok_0 {
                            break 'penfailed;
                        }
                        offset = offset.wrapping_add(
                            (core::mem::offset_of!(EmfPlusCustomEndCapData, data) as DWORD)
                                .wrapping_add((*endcap).CustomEndCapSize),
                        );
                    }

                    object = pen as *mut core::ffi::c_void;
                    break 'pen;
                }
                // penfailed:
                GdipDeletePen(pen);
                return status;
            }
        }
        3 => {
            status = metafile_deserialize_path(
                record_data,
                data_size,
                core::ptr::addr_of_mut!(object) as *mut *mut GpPath,
            );
        }
        4 => {
            status = metafile_deserialize_region(
                record_data,
                data_size,
                core::ptr::addr_of_mut!(object) as *mut *mut GpRegion,
            );
        }
        5 => {
            status = metafile_deserialize_image(
                record_data,
                data_size,
                core::ptr::addr_of_mut!(object) as *mut *mut GpImage,
            );
        }
        6 => {
            let data: *mut EmfPlusFont = record_data as *mut EmfPlusFont;
            let mut family: *mut GpFontFamily = core::ptr::null_mut();
            let mut familyname: *mut WCHAR = core::ptr::null_mut();

            if data_size <= core::mem::offset_of!(EmfPlusFont, FamilyName) as UINT {
                return InvalidParameter;
            }
            data_size = data_size.wrapping_sub(core::mem::offset_of!(EmfPlusFont, FamilyName) as UINT);

            if (data_size as usize)
                < ((*data).Length as usize).wrapping_mul(core::mem::size_of::<WCHAR>())
            {
                return InvalidParameter;
            }

            familyname = malloc(
                ((*data).Length.wrapping_add(1 as DWORD) as size_t)
                    .wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
            ) as *mut WCHAR;
            if familyname.is_null() {
                return OutOfMemory;
            }

            memcpy(
                familyname as *mut core::ffi::c_void,
                core::ptr::addr_of_mut!((*data).FamilyName) as *mut WCHAR as *const core::ffi::c_void,
                ((*data).Length as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
            );
            *familyname.add((*data).Length as usize) = 0 as WCHAR;

            status = GdipCreateFontFamilyFromName(
                familyname,
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!(family),
            );
            free(familyname as *mut core::ffi::c_void);

            if status != Ok_0 {
                status = GdipGetGenericFontFamilySansSerif(core::ptr::addr_of_mut!(family));
            }
            if status != Ok_0 {
                return status;
            }

            status = GdipCreateFont(
                family,
                (*data).EmSize as REAL,
                (*data).FontStyleFlags as INT,
                (*data).SizeUnit as GpUnit,
                core::ptr::addr_of_mut!(object) as *mut *mut GpFont,
            );
            GdipDeleteFontFamily(family);
        }
        8 => {
            let data: *mut EmfPlusImageAttributes = record_data as *mut EmfPlusImageAttributes;
            let mut attributes: *mut GpImageAttributes = core::ptr::null_mut();

            if data_size as usize != core::mem::size_of::<EmfPlusImageAttributes>() as usize {
                return InvalidParameter;
            }

            status = GdipCreateImageAttributes(core::ptr::addr_of_mut!(attributes));
            if status != Ok_0 {
                return status;
            }

            status = GdipSetImageAttributesWrapMode(
                attributes,
                (*data).WrapMode as WrapMode,
                *(core::ptr::addr_of!((*data).ClampColor) as *const DWORD),
                ((*data).ObjectClamp != 0) as i32,
            );
            if status == Ok_0 {
                object = attributes as *mut core::ffi::c_void;
            } else {
                GdipDisposeImageAttributes(attributes);
            }
        }
        _ => {
            FIXME!("not implemented for object type %d.\n", type_ as i32);
            return NotImplemented;
        }
    }

    if status == Ok_0 {
        metafile_set_object_table_entry(metafile, id, type_, object);
    }

    return status;
}

unsafe extern "C" fn metafile_set_clip_region(mut metafile: *mut GpMetafile, mut region: *mut GpRegion, mut mode: CombineMode) -> GpStatus {
    let mut world_to_device: GpMatrix = GpMatrix { matrix: [0.; 6] };

    get_graphics_transform((*metafile).playback_graphics, CoordinateSpaceDevice, CoordinateSpaceWorld, core::ptr::addr_of_mut!(world_to_device));

    GdipTransformRegion(region, core::ptr::addr_of_mut!(world_to_device));
    GdipCombineRegionRegion((*metafile).clip, region, mode);

    return METAFILE_PlaybackUpdateClip(metafile);
}

#[no_mangle]
pub unsafe extern "system" fn GdipPlayMetafileRecord(metafile: *const GpMetafile, recordType: EmfPlusRecordType, flags: UINT, mut dataSize: UINT, data: *const BYTE) -> GpStatus {
    let mut stat: GpStatus = Ok_0;
    let mut real_metafile: *mut GpMetafile = metafile as *mut GpMetafile;

    if metafile.is_null() || (dataSize != 0 && data.is_null()) || (*metafile).playback_graphics.is_null() {
        return InvalidParameter;
    }

    if recordType as ::core::ffi::c_uint >= 1 && recordType as ::core::ffi::c_uint <= 0x7a {
        /* regular EMF record */
        if !(*metafile).playback_dc.is_null() {
            let mut record: *mut ENHMETARECORD = calloc(1, dataSize.wrapping_add(8) as size_t) as *mut ENHMETARECORD;

            if !record.is_null() {
                (*record).iType = recordType as DWORD;
                (*record).nSize = dataSize.wrapping_add(8) as DWORD;
                memcpy(core::ptr::addr_of_mut!((*record).dParm) as *mut DWORD as *mut ::core::ffi::c_void, data as *const ::core::ffi::c_void, dataSize as usize);

                if (*record).iType == EMR_BITBLT as UINT || (*record).iType == EMR_STRETCHBLT as UINT {
                    SetStretchBltMode((*metafile).playback_dc, STRETCH_HALFTONE);
                }

                if PlayEnhMetaFileRecord((*metafile).playback_dc, (*metafile).handle_table as LPHANDLETABLE, record, (*metafile).handle_count as UINT) == 0 {
                    ERR!("PlayEnhMetaFileRecord failed\n");
                }

                free(record as *mut ::core::ffi::c_void);
            } else {
                return OutOfMemory;
            }
        }
    } else {
        let mut header: *mut EmfPlusRecordHeader = (data as *mut EmfPlusRecordHeader).offset(-(1 as isize));

        METAFILE_PlaybackReleaseDC(metafile as *mut GpMetafile);

        match recordType as ::core::ffi::c_uint {
            16385 | 16386 => {
                // EmfPlusRecordTypeHeader, EmfPlusRecordTypeEndOfFile
            }
            16388 => {
                // EmfPlusRecordTypeGetDC
                METAFILE_PlaybackGetDC(metafile as *mut GpMetafile);
            }
            16393 => {
                // EmfPlusRecordTypeClear
                let mut record_0: *mut EmfPlusClear = header as *mut EmfPlusClear;
                if dataSize as usize != core::mem::size_of::<DWORD>() {
                    return InvalidParameter;
                }
                return GdipGraphicsClear((*metafile).playback_graphics, (*record_0).Color as ARGB);
            }
            16394 => {
                // EmfPlusRecordTypeFillRects
                let mut record_1: *mut EmfPlusFillRects = header as *mut EmfPlusFillRects;
                let mut brush: *mut GpBrush = core::ptr::null_mut();
                let mut temp_brush: *mut GpBrush = core::ptr::null_mut();
                let mut rects: *mut GpRectF = core::ptr::null_mut();
                let mut temp_rects: *mut GpRectF = core::ptr::null_mut();

                if (dataSize as usize).wrapping_add(core::mem::size_of::<EmfPlusRecordHeader>()) < core::mem::size_of::<EmfPlusFillRects>() {
                    return InvalidParameter;
                }

                if (flags & 0x4000) != 0 {
                    if (dataSize as usize).wrapping_add(core::mem::size_of::<EmfPlusRecordHeader>())
                        < core::mem::size_of::<EmfPlusFillRects>().wrapping_add(core::mem::size_of::<EmfPlusRect>().wrapping_mul((*record_1).Count as usize))
                    {
                        return InvalidParameter;
                    }
                } else {
                    if (dataSize as usize).wrapping_add(core::mem::size_of::<EmfPlusRecordHeader>())
                        < core::mem::size_of::<EmfPlusFillRects>().wrapping_add(core::mem::size_of::<GpRectF>().wrapping_mul((*record_1).Count as usize))
                    {
                        return InvalidParameter;
                    }
                }

                if (flags & 0x8000) != 0 {
                    stat = GdipCreateSolidFill((*record_1).BrushID as ARGB, core::ptr::addr_of_mut!(temp_brush) as *mut *mut GpSolidFill);
                    brush = temp_brush;
                } else {
                    if (*record_1).BrushID >= EmfPlusObjectTableSize as DWORD
                        || (*real_metafile).objtable[(*record_1).BrushID as usize].type_ as ::core::ffi::c_uint != ObjectTypeBrush as ::core::ffi::c_uint
                    {
                        return InvalidParameter;
                    }
                    brush = (*real_metafile).objtable[(*record_1).BrushID as usize].u.brush;
                    stat = Ok_0;
                }

                if stat as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_uint {
                    if (flags & 0x4000) != 0 {
                        let mut int_rects: *mut EmfPlusRect = record_1.offset(1 as isize) as *mut EmfPlusRect;
                        let mut i: ::core::ffi::c_int = 0;

                        temp_rects = calloc((*record_1).Count as usize, core::mem::size_of::<GpRectF>()) as *mut GpRectF;
                        rects = temp_rects;
                        if !rects.is_null() {
                            i = 0;
                            while (i as DWORD) < (*record_1).Count {
                                (*rects.offset(i as isize)).X = (*int_rects.offset(i as isize)).X as REAL;
                                (*rects.offset(i as isize)).Y = (*int_rects.offset(i as isize)).Y as REAL;
                                (*rects.offset(i as isize)).Width = (*int_rects.offset(i as isize)).Width as REAL;
                                (*rects.offset(i as isize)).Height = (*int_rects.offset(i as isize)).Height as REAL;
                                i += 1;
                            }
                        } else {
                            stat = OutOfMemory;
                        }
                    } else {
                        rects = record_1.offset(1 as isize) as *mut GpRectF;
                    }
                }

                if stat as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_uint {
                    stat = GdipFillRectangles((*metafile).playback_graphics, brush, rects, (*record_1).Count as INT);
                }

                GdipDeleteBrush(temp_brush);
                free(temp_rects as *mut ::core::ffi::c_void);

                return stat;
            }
            16434 => {
                // EmfPlusRecordTypeSetClipRect
                let mut record_2: *mut EmfPlusSetClipRect = header as *mut EmfPlusSetClipRect;
                let mut mode: CombineMode = ((flags >> 8) & 0xf) as CombineMode;
                let mut region: *mut GpRegion = core::ptr::null_mut();

                if (dataSize as usize).wrapping_add(core::mem::size_of::<EmfPlusRecordHeader>()) < core::mem::size_of::<EmfPlusSetClipRect>() {
                    return InvalidParameter;
                }

                stat = GdipCreateRegionRect(core::ptr::addr_of_mut!((*record_2).ClipRect), core::ptr::addr_of_mut!(region));

                if stat as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_uint {
                    stat = metafile_set_clip_region(real_metafile, region, mode);
                    GdipDeleteRegion(region);
                }

                return stat;
            }
            16436 => {
                // EmfPlusRecordTypeSetClipRegion
                let mut mode_0: CombineMode = ((flags >> 8) & 0xf) as CombineMode;
                let mut regionid: BYTE = (flags & 0xff) as BYTE;
                let mut region_0: *mut GpRegion = core::ptr::null_mut();

                if dataSize != 0 {
                    return InvalidParameter;
                }

                if regionid as ::core::ffi::c_int >= EmfPlusObjectTableSize
                    || (*real_metafile).objtable[regionid as usize].type_ as ::core::ffi::c_uint != ObjectTypeRegion as ::core::ffi::c_uint
                {
                    return InvalidParameter;
                }

                stat = GdipCloneRegion((*real_metafile).objtable[regionid as usize].u.region, core::ptr::addr_of_mut!(region_0));
                if stat as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_uint {
                    stat = metafile_set_clip_region(real_metafile, region_0, mode_0);
                    GdipDeleteRegion(region_0);
                }

                return stat;
            }
            16435 => {
                // EmfPlusRecordTypeSetClipPath
                let mut mode_1: CombineMode = ((flags >> 8) & 0xf) as CombineMode;
                let mut pathid: BYTE = (flags & 0xff) as BYTE;
                let mut region_1: *mut GpRegion = core::ptr::null_mut();

                if dataSize != 0 {
                    return InvalidParameter;
                }

                if pathid as ::core::ffi::c_int >= EmfPlusObjectTableSize
                    || (*real_metafile).objtable[pathid as usize].type_ as ::core::ffi::c_uint != ObjectTypePath as ::core::ffi::c_uint
                {
                    return InvalidParameter;
                }

                stat = GdipCreateRegionPath((*real_metafile).objtable[pathid as usize].u.path, core::ptr::addr_of_mut!(region_1));
                if stat as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_uint {
                    stat = metafile_set_clip_region(real_metafile, region_1, mode_1);
                    GdipDeleteRegion(region_1);
                }

                return stat;
            }
            16432 => {
                // EmfPlusRecordTypeSetPageTransform
                let mut record_3: *mut EmfPlusSetPageTransform = header as *mut EmfPlusSetPageTransform;
                let mut unit: GpUnit = flags as GpUnit;

                if (dataSize as usize).wrapping_add(core::mem::size_of::<EmfPlusRecordHeader>()) < core::mem::size_of::<EmfPlusSetPageTransform>() {
                    return InvalidParameter;
                }

                (*real_metafile).page_unit = unit;
                (*real_metafile).page_scale = (*record_3).PageScale;

                return METAFILE_PlaybackUpdateWorldTransform(real_metafile);
            }
            16426 => {
                // EmfPlusRecordTypeSetWorldTransform
                let mut record_4: *mut EmfPlusSetWorldTransform = header as *mut EmfPlusSetWorldTransform;

                if (dataSize as usize).wrapping_add(core::mem::size_of::<EmfPlusRecordHeader>()) < core::mem::size_of::<EmfPlusSetWorldTransform>() {
                    return InvalidParameter;
                }

                memcpy(
                    core::ptr::addr_of_mut!((*(*real_metafile).world_transform).matrix) as *mut REAL as *mut ::core::ffi::c_void,
                    core::ptr::addr_of_mut!((*record_4).MatrixData) as *mut REAL as *const ::core::ffi::c_void,
                    core::mem::size_of::<[REAL; 6]>() as size_t,
                );

                return METAFILE_PlaybackUpdateWorldTransform(real_metafile);
            }
            16430 => {
                // EmfPlusRecordTypeScaleWorldTransform
                let mut record_5: *mut EmfPlusScaleWorldTransform = header as *mut EmfPlusScaleWorldTransform;
                let mut order: MatrixOrder = (if (flags & 0x2000) != 0 {
                    MatrixOrderAppend as ::core::ffi::c_int
                } else {
                    MatrixOrderPrepend as ::core::ffi::c_int
                }) as MatrixOrder;

                if (dataSize as usize).wrapping_add(core::mem::size_of::<EmfPlusRecordHeader>()) < core::mem::size_of::<EmfPlusScaleWorldTransform>() {
                    return InvalidParameter;
                }

                GdipScaleMatrix((*real_metafile).world_transform, (*record_5).Sx, (*record_5).Sy, order as GpMatrixOrder);

                return METAFILE_PlaybackUpdateWorldTransform(real_metafile);
            }
            16428 => {
                // EmfPlusRecordTypeMultiplyWorldTransform
                let mut record_6: *mut EmfPlusMultiplyWorldTransform = header as *mut EmfPlusMultiplyWorldTransform;
                let mut order_0: MatrixOrder = (if (flags & 0x2000) != 0 {
                    MatrixOrderAppend as ::core::ffi::c_int
                } else {
                    MatrixOrderPrepend as ::core::ffi::c_int
                }) as MatrixOrder;
                let mut matrix: GpMatrix = GpMatrix { matrix: [0.0; 6] };

                if (dataSize as usize).wrapping_add(core::mem::size_of::<EmfPlusRecordHeader>()) < core::mem::size_of::<EmfPlusMultiplyWorldTransform>() {
                    return InvalidParameter;
                }

                memcpy(
                    core::ptr::addr_of_mut!(matrix.matrix) as *mut REAL as *mut ::core::ffi::c_void,
                    core::ptr::addr_of_mut!((*record_6).MatrixData) as *mut REAL as *const ::core::ffi::c_void,
                    core::mem::size_of::<[REAL; 6]>() as size_t,
                );

                GdipMultiplyMatrix((*real_metafile).world_transform, core::ptr::addr_of_mut!(matrix), order_0 as GpMatrixOrder);

                return METAFILE_PlaybackUpdateWorldTransform(real_metafile);
            }
            16431 => {
                // EmfPlusRecordTypeRotateWorldTransform
                let mut record_7: *mut EmfPlusRotateWorldTransform = header as *mut EmfPlusRotateWorldTransform;
                let mut order_1: MatrixOrder = (if (flags & 0x2000) != 0 {
                    MatrixOrderAppend as ::core::ffi::c_int
                } else {
                    MatrixOrderPrepend as ::core::ffi::c_int
                }) as MatrixOrder;

                if (dataSize as usize).wrapping_add(core::mem::size_of::<EmfPlusRecordHeader>()) < core::mem::size_of::<EmfPlusRotateWorldTransform>() {
                    return InvalidParameter;
                }

                GdipRotateMatrix((*real_metafile).world_transform, (*record_7).Angle, order_1 as GpMatrixOrder);

                return METAFILE_PlaybackUpdateWorldTransform(real_metafile);
            }
            16429 => {
                // EmfPlusRecordTypeTranslateWorldTransform
                let mut record_8: *mut EmfPlusTranslateWorldTransform = header as *mut EmfPlusTranslateWorldTransform;
                let mut order_2: MatrixOrder = (if (flags & 0x2000) != 0 {
                    MatrixOrderAppend as ::core::ffi::c_int
                } else {
                    MatrixOrderPrepend as ::core::ffi::c_int
                }) as MatrixOrder;

                if (dataSize as usize).wrapping_add(core::mem::size_of::<EmfPlusRecordHeader>()) < core::mem::size_of::<EmfPlusTranslateWorldTransform>() {
                    return InvalidParameter;
                }

                GdipTranslateMatrix((*real_metafile).world_transform, (*record_8).dx, (*record_8).dy, order_2 as GpMatrixOrder);

                return METAFILE_PlaybackUpdateWorldTransform(real_metafile);
            }
            16427 => {
                // EmfPlusRecordTypeResetWorldTransform
                GdipSetMatrixElements((*real_metafile).world_transform, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0);

                return METAFILE_PlaybackUpdateWorldTransform(real_metafile);
            }
            16423 => {
                // EmfPlusRecordTypeBeginContainer
                let mut record_9: *mut EmfPlusBeginContainer = header as *mut EmfPlusBeginContainer;
                let mut cont: *mut container = core::ptr::null_mut();
                let mut unit_0: GpUnit = UnitWorld;
                let mut scale_x: REAL = 0.0;
                let mut scale_y: REAL = 0.0;
                let mut scaled_srcrect: GpRectF = GpRectF { X: 0.0, Y: 0.0, Width: 0.0, Height: 0.0 };
                let mut transform: GpMatrix = GpMatrix { matrix: [0.0; 6] };

                cont = calloc(1, core::mem::size_of::<container>()) as *mut container;
                if cont.is_null() {
                    return OutOfMemory;
                }

                stat = GdipCloneRegion((*metafile).clip, core::ptr::addr_of_mut!((*cont).clip));
                if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_uint {
                    free(cont as *mut ::core::ffi::c_void);
                    return stat;
                }

                stat = GdipBeginContainer2((*metafile).playback_graphics, core::ptr::addr_of_mut!((*cont).state));

                if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_uint {
                    GdipDeleteRegion((*cont).clip);
                    free(cont as *mut ::core::ffi::c_void);
                    return stat;
                }

                (*cont).id = (*record_9).StackIndex;
                (*cont).type_ = BEGIN_CONTAINER;
                (*cont).world_transform = *(*metafile).world_transform;
                (*cont).page_unit = (*metafile).page_unit;
                (*cont).page_scale = (*metafile).page_scale;
                list_add_head(core::ptr::addr_of_mut!((*real_metafile).containers), core::ptr::addr_of_mut!((*cont).entry));

                unit_0 = ((*record_9).Header.Flags & 0xff) as GpUnit;

                scale_x = units_to_pixels(1.0, unit_0, (*metafile).image.xres, (*metafile).printer_display);
                scale_y = units_to_pixels(1.0, unit_0, (*metafile).image.yres, (*metafile).printer_display);

                scaled_srcrect.X = scale_x * (*record_9).SrcRect.X;
                scaled_srcrect.Y = scale_y * (*record_9).SrcRect.Y;
                scaled_srcrect.Width = scale_x * (*record_9).SrcRect.Width;
                scaled_srcrect.Height = scale_y * (*record_9).SrcRect.Height;

                transform.matrix[0] = (*record_9).DestRect.Width / scaled_srcrect.Width;
                transform.matrix[1] = 0.0;
                transform.matrix[2] = 0.0;
                transform.matrix[3] = (*record_9).DestRect.Height / scaled_srcrect.Height;
                transform.matrix[4] = (*record_9).DestRect.X - scaled_srcrect.X;
                transform.matrix[5] = (*record_9).DestRect.Y - scaled_srcrect.Y;

                GdipMultiplyMatrix((*real_metafile).world_transform, core::ptr::addr_of_mut!(transform), MatrixOrderPrepend);

                return METAFILE_PlaybackUpdateWorldTransform(real_metafile);
            }
            16424 | 16421 => {
                // EmfPlusRecordTypeBeginContainerNoParams, EmfPlusRecordTypeSave
                let mut record_10: *mut EmfPlusContainerRecord = header as *mut EmfPlusContainerRecord;
                let mut cont_0: *mut container = core::ptr::null_mut();

                cont_0 = calloc(1, core::mem::size_of::<container>()) as *mut container;
                if cont_0.is_null() {
                    return OutOfMemory;
                }

                stat = GdipCloneRegion((*metafile).clip, core::ptr::addr_of_mut!((*cont_0).clip));
                if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_uint {
                    free(cont_0 as *mut ::core::ffi::c_void);
                    return stat;
                }

                if recordType as ::core::ffi::c_uint == EmfPlusRecordTypeBeginContainerNoParams as ::core::ffi::c_uint {
                    stat = GdipBeginContainer2((*metafile).playback_graphics, core::ptr::addr_of_mut!((*cont_0).state));
                } else {
                    stat = GdipSaveGraphics((*metafile).playback_graphics, core::ptr::addr_of_mut!((*cont_0).state));
                }

                if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_uint {
                    GdipDeleteRegion((*cont_0).clip);
                    free(cont_0 as *mut ::core::ffi::c_void);
                    return stat;
                }

                (*cont_0).id = (*record_10).StackIndex;
                if recordType as ::core::ffi::c_uint == EmfPlusRecordTypeBeginContainerNoParams as ::core::ffi::c_uint {
                    (*cont_0).type_ = BEGIN_CONTAINER;
                } else {
                    (*cont_0).type_ = SAVE_GRAPHICS;
                }
                (*cont_0).world_transform = *(*metafile).world_transform;
                (*cont_0).page_unit = (*metafile).page_unit;
                (*cont_0).page_scale = (*metafile).page_scale;
                list_add_head(core::ptr::addr_of_mut!((*real_metafile).containers), core::ptr::addr_of_mut!((*cont_0).entry));

                // break;
            }
            16425 | 16422 => {
                // EmfPlusRecordTypeEndContainer, EmfPlusRecordTypeRestore
                let mut record_11: *mut EmfPlusContainerRecord = header as *mut EmfPlusContainerRecord;
                let mut cont_1: *mut container = core::ptr::null_mut();
                let mut type_0: container_type;
                let mut found: BOOL = FALSE;

                if recordType as ::core::ffi::c_uint == EmfPlusRecordTypeEndContainer as ::core::ffi::c_uint {
                    type_0 = BEGIN_CONTAINER;
                } else {
                    type_0 = SAVE_GRAPHICS;
                }

                cont_1 = ((*real_metafile).containers.next as *mut ::core::ffi::c_char)
                    .offset(-(core::mem::offset_of!(container, entry) as isize)) as *mut container;
                while core::ptr::addr_of_mut!((*cont_1).entry) != core::ptr::addr_of_mut!((*real_metafile).containers) {
                    if (*cont_1).id == (*record_11).StackIndex && (*cont_1).type_ as ::core::ffi::c_uint == type_0 as ::core::ffi::c_uint {
                        found = TRUE;
                        break;
                    } else {
                        cont_1 = ((*cont_1).entry.next as *mut ::core::ffi::c_char)
                            .offset(-(core::mem::offset_of!(container, entry) as isize)) as *mut container;
                    }
                }

                if found != 0 {
                    let mut cont2: *mut container = core::ptr::null_mut();

                    /* pop any newer items on the stack */
                    loop {
                        cont2 = (list_head(core::ptr::addr_of_mut!((*real_metafile).containers)) as *mut ::core::ffi::c_char)
                            .offset(-(core::mem::offset_of!(container, entry) as isize)) as *mut container;
                        if !(cont2 != cont_1) {
                            break;
                        }
                        list_remove(core::ptr::addr_of_mut!((*cont2).entry));
                        GdipDeleteRegion((*cont2).clip);
                        free(cont2 as *mut ::core::ffi::c_void);
                    }

                    if type_0 == BEGIN_CONTAINER {
                        GdipEndContainer((*real_metafile).playback_graphics, (*cont_1).state);
                    } else {
                        GdipRestoreGraphics((*real_metafile).playback_graphics, (*cont_1).state);
                    }

                    *(*real_metafile).world_transform = (*cont_1).world_transform;
                    (*real_metafile).page_unit = (*cont_1).page_unit;
                    (*real_metafile).page_scale = (*cont_1).page_scale;
                    GdipCombineRegionRegion((*real_metafile).clip, (*cont_1).clip, CombineModeReplace);

                    list_remove(core::ptr::addr_of_mut!((*cont_1).entry));
                    GdipDeleteRegion((*cont_1).clip);
                    free(cont_1 as *mut ::core::ffi::c_void);
                }

                // break;
            }
            16418 => {
                // EmfPlusRecordTypeSetPixelOffsetMode
                return GdipSetPixelOffsetMode((*real_metafile).playback_graphics, flags as INT & 0xff);
            }
            16420 => {
                // EmfPlusRecordTypeSetCompositingQuality
                return GdipSetCompositingQuality((*real_metafile).playback_graphics, flags as INT & 0xff);
            }
            16417 => {
                // EmfPlusRecordTypeSetInterpolationMode
                return GdipSetInterpolationMode((*real_metafile).playback_graphics, flags as INT & 0xff);
            }
            16415 => {
                // EmfPlusRecordTypeSetTextRenderingHint
                return GdipSetTextRenderingHint((*real_metafile).playback_graphics, flags & 0xff);
            }
            16414 => {
                // EmfPlusRecordTypeSetAntiAliasMode
                return GdipSetSmoothingMode((*real_metafile).playback_graphics, ((flags >> 1) & 0xff) as SmoothingMode);
            }
            16419 => {
                // EmfPlusRecordTypeSetCompositingMode
                return GdipSetCompositingMode((*real_metafile).playback_graphics, flags & 0xff);
            }
            16392 => {
                // EmfPlusRecordTypeObject
                return METAFILE_PlaybackObject(real_metafile, flags, dataSize, data);
            }
            16410 => {
                // EmfPlusRecordTypeDrawImage
                let mut draw: *mut EmfPlusDrawImage = header as *mut EmfPlusDrawImage;
                let mut image: BYTE = (flags & 0xff) as BYTE;
                let mut points: [GpPointF; 3] = core::mem::zeroed();

                if image as ::core::ffi::c_int >= EmfPlusObjectTableSize
                    || (*real_metafile).objtable[image as usize].type_ as ::core::ffi::c_uint != ObjectTypeImage as ::core::ffi::c_uint
                {
                    return InvalidParameter;
                }

                if (dataSize as usize)
                    != (core::mem::offset_of!(EmfPlusDrawImage, RectData) - core::mem::size_of::<EmfPlusRecordHeader>())
                        .wrapping_add(if (flags & 0x4000) != 0 {
                            core::mem::size_of::<EmfPlusRect>()
                        } else {
                            core::mem::size_of::<EmfPlusRectF>()
                        })
                {
                    return InvalidParameter;
                }

                if (*draw).ImageAttributesID >= EmfPlusObjectTableSize as DWORD
                    || (*real_metafile).objtable[(*draw).ImageAttributesID as usize].type_ as ::core::ffi::c_uint != ObjectTypeImageAttributes as ::core::ffi::c_uint
                {
                    return InvalidParameter;
                }

                if (flags & 0x4000) != 0 {
                    /* C */
                    points[0].X = (*draw).RectData.rect.X as REAL;
                    points[0].Y = (*draw).RectData.rect.Y as REAL;
                    points[1].X = points[0].X + (*draw).RectData.rect.Width as REAL;
                    points[1].Y = points[0].Y;
                    points[2].X = points[1].X;
                    points[2].Y = points[1].Y + (*draw).RectData.rect.Height as REAL;
                } else {
                    points[0].X = (*draw).RectData.rectF.X;
                    points[0].Y = (*draw).RectData.rectF.Y;
                    points[1].X = points[0].X + (*draw).RectData.rectF.Width;
                    points[1].Y = points[0].Y;
                    points[2].X = points[1].X;
                    points[2].Y = points[1].Y + (*draw).RectData.rectF.Height;
                }

                return GdipDrawImagePointsRect(
                    (*real_metafile).playback_graphics,
                    (*real_metafile).objtable[image as usize].u.image,
                    core::ptr::addr_of_mut!(points) as *mut GpPointF,
                    3,
                    (*draw).SrcRect.X,
                    (*draw).SrcRect.Y,
                    (*draw).SrcRect.Width,
                    (*draw).SrcRect.Height,
                    (*draw).SrcUnit as GpUnit,
                    (*real_metafile).objtable[(*draw).ImageAttributesID as usize].u.image_attributes,
                    None,
                    core::ptr::null_mut(),
                );
            }
            16411 => {
                // EmfPlusRecordTypeDrawImagePoints
                let mut draw_0: *mut EmfPlusDrawImagePoints = header as *mut EmfPlusDrawImagePoints;
                const fixed_part_size: UINT = (core::mem::offset_of!(EmfPlusDrawImagePoints, PointData)
                    - core::mem::offset_of!(EmfPlusDrawImagePoints, ImageAttributesID)) as UINT;
                let mut image_0: BYTE = (flags & 0xff) as BYTE;
                let mut points_0: [GpPointF; 3] = core::mem::zeroed();
                let mut i_0: ::core::ffi::c_uint = 0;
                let mut size: UINT = 0;

                if image_0 as ::core::ffi::c_int >= EmfPlusObjectTableSize
                    || (*real_metafile).objtable[image_0 as usize].type_ as ::core::ffi::c_uint != ObjectTypeImage as ::core::ffi::c_uint
                {
                    return InvalidParameter;
                }

                if dataSize <= fixed_part_size {
                    return InvalidParameter;
                }
                dataSize = dataSize.wrapping_sub(fixed_part_size);

                if (*draw_0).ImageAttributesID >= EmfPlusObjectTableSize as DWORD
                    || (*real_metafile).objtable[(*draw_0).ImageAttributesID as usize].type_ as ::core::ffi::c_uint != ObjectTypeImageAttributes as ::core::ffi::c_uint
                {
                    return InvalidParameter;
                }

                if (*draw_0).count != 3 {
                    return InvalidParameter;
                }

                if ((flags >> 13) & 1) != 0 {
                    /* E */
                    FIXME!("image effects are not supported.\n");
                }

                if ((flags >> 11) & 1) != 0 {
                    /* P */
                    size = (core::mem::size_of::<EmfPlusPointR7>() as UINT).wrapping_mul((*draw_0).count);
                } else if ((flags >> 14) & 1) != 0 {
                    /* C */
                    size = (core::mem::size_of::<EmfPlusPoint>() as UINT).wrapping_mul((*draw_0).count);
                } else {
                    size = (core::mem::size_of::<EmfPlusPointF>() as UINT).wrapping_mul((*draw_0).count);
                }

                if dataSize != size {
                    return InvalidParameter;
                }

                if ((flags >> 11) & 1) != 0 {
                    /* P */
                    points_0[0].X = (*draw_0).PointData.pointsR[0].X as REAL;
                    points_0[0].Y = (*draw_0).PointData.pointsR[0].Y as REAL;
                    i_0 = 1;
                    while i_0 < 3 {
                        points_0[i_0 as usize].X = points_0[i_0.wrapping_sub(1) as usize].X
                            + (*draw_0).PointData.pointsR[i_0 as usize].X as ::core::ffi::c_int as REAL;
                        points_0[i_0 as usize].Y = points_0[i_0.wrapping_sub(1) as usize].Y
                            + (*draw_0).PointData.pointsR[i_0 as usize].Y as ::core::ffi::c_int as REAL;
                        i_0 = i_0.wrapping_add(1);
                    }
                } else if ((flags >> 14) & 1) != 0 {
                    /* C */
                    i_0 = 0;
                    while i_0 < 3 {
                        points_0[i_0 as usize].X = (*draw_0).PointData.points[i_0 as usize].X as REAL;
                        points_0[i_0 as usize].Y = (*draw_0).PointData.points[i_0 as usize].Y as REAL;
                        i_0 = i_0.wrapping_add(1);
                    }
                } else {
                    memcpy(
                        core::ptr::addr_of_mut!(points_0) as *mut GpPointF as *mut ::core::ffi::c_void,
                        core::ptr::addr_of_mut!((*draw_0).PointData.pointsF) as *const ::core::ffi::c_void,
                        core::mem::size_of::<[GpPointF; 3]>() as size_t,
                    );
                }

                return GdipDrawImagePointsRect(
                    (*real_metafile).playback_graphics,
                    (*real_metafile).objtable[image_0 as usize].u.image,
                    core::ptr::addr_of_mut!(points_0) as *mut GpPointF,
                    3,
                    (*draw_0).SrcRect.X,
                    (*draw_0).SrcRect.Y,
                    (*draw_0).SrcRect.Width,
                    (*draw_0).SrcRect.Height,
                    (*draw_0).SrcUnit as GpUnit,
                    (*real_metafile).objtable[(*draw_0).ImageAttributesID as usize].u.image_attributes,
                    None,
                    core::ptr::null_mut(),
                );
            }
            16404 => {
                // EmfPlusRecordTypeFillPath
                let mut fill: *mut EmfPlusFillPath = header as *mut EmfPlusFillPath;
                let mut solidfill: *mut GpSolidFill = core::ptr::null_mut();
                let mut path: BYTE = (flags & 0xff) as BYTE;
                let mut brush_0: *mut GpBrush = core::ptr::null_mut();

                if path as ::core::ffi::c_int >= EmfPlusObjectTableSize
                    || (*real_metafile).objtable[path as usize].type_ as ::core::ffi::c_uint != ObjectTypePath as ::core::ffi::c_uint
                {
                    return InvalidParameter;
                }

                if dataSize as usize != core::mem::size_of::<DWORD>() {
                    return InvalidParameter;
                }

                if (flags & 0x8000) != 0 {
                    stat = GdipCreateSolidFill((*fill).data.Color as ARGB, core::ptr::addr_of_mut!(solidfill));
                    if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_uint {
                        return stat;
                    }
                    brush_0 = solidfill as *mut GpBrush;
                } else {
                    if (*fill).data.BrushId >= EmfPlusObjectTableSize as DWORD
                        || (*real_metafile).objtable[(*fill).data.BrushId as usize].type_ as ::core::ffi::c_uint != ObjectTypeBrush as ::core::ffi::c_uint
                    {
                        return InvalidParameter;
                    }
                    brush_0 = (*real_metafile).objtable[(*fill).data.BrushId as usize].u.brush;
                }

                stat = GdipFillPath((*real_metafile).playback_graphics, brush_0, (*real_metafile).objtable[path as usize].u.path);
                GdipDeleteBrush(solidfill as *mut GpBrush);
                return stat;
            }
            16406 => {
                // EmfPlusRecordTypeFillClosedCurve
                const fixed_part_size: UINT = (core::mem::offset_of!(EmfPlusFillClosedCurve, PointData)
                    - core::mem::size_of::<EmfPlusRecordHeader>()) as UINT;
                let mut fill_0: *mut EmfPlusFillClosedCurve = header as *mut EmfPlusFillClosedCurve;
                let mut solidfill_0: *mut GpSolidFill = core::ptr::null_mut();
                let mut mode_2: GpFillMode = FillModeAlternate;
                let mut brush_1: *mut GpBrush = core::ptr::null_mut();
                let mut size_0: UINT = 0;
                let mut i_1: UINT = 0;

                if dataSize <= fixed_part_size {
                    return InvalidParameter;
                }

                if (*fill_0).Count == 0 {
                    return InvalidParameter;
                }

                if (flags & 0x800) != 0 {
                    /* P */
                    size_0 = (((fixed_part_size as usize)
                        .wrapping_add(core::mem::size_of::<EmfPlusPointR7>().wrapping_mul((*fill_0).Count as usize))
                        .wrapping_add(3 as usize))
                        & !(3 as usize)) as UINT;
                } else if (flags & 0x4000) != 0 {
                    /* C */
                    size_0 = (fixed_part_size as usize).wrapping_add(core::mem::size_of::<EmfPlusPoint>().wrapping_mul((*fill_0).Count as usize)) as UINT;
                } else {
                    size_0 = (fixed_part_size as usize).wrapping_add(core::mem::size_of::<EmfPlusPointF>().wrapping_mul((*fill_0).Count as usize)) as UINT;
                }

                if dataSize != size_0 {
                    return InvalidParameter;
                }

                mode_2 = (if (flags & 0x200) != 0 {
                    FillModeWinding as ::core::ffi::c_int
                } else {
                    FillModeAlternate as ::core::ffi::c_int
                }) as GpFillMode; /* W */

                if (flags & 0x8000) != 0 {
                    /* S */
                    stat = GdipCreateSolidFill((*fill_0).BrushId as ARGB, core::ptr::addr_of_mut!(solidfill_0));
                    if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_uint {
                        return stat;
                    }
                    brush_1 = solidfill_0 as *mut GpBrush;
                } else {
                    if (*fill_0).BrushId >= EmfPlusObjectTableSize as DWORD
                        || (*real_metafile).objtable[(*fill_0).BrushId as usize].type_ as ::core::ffi::c_uint != ObjectTypeBrush as ::core::ffi::c_uint
                    {
                        return InvalidParameter;
                    }
                    brush_1 = (*real_metafile).objtable[(*fill_0).BrushId as usize].u.brush;
                }

                if (flags & (0x800 | 0x4000)) != 0 {
                    let mut points_1: *mut GpPointF = malloc(((*fill_0).Count as usize).wrapping_mul(core::mem::size_of::<GpPointF>())) as *mut GpPointF;
                    if !points_1.is_null() {
                        if (flags & 0x800) != 0 {
                            /* P */
                            (*points_1.offset(0 as isize)).X = 0 as REAL;
                            (*points_1.offset(0 as isize)).Y = 0 as REAL;
                            i_1 = 1;
                            while i_1 < (*fill_0).Count {
                                (*points_1.offset(i_1 as isize)).X = (*points_1.offset(i_1.wrapping_sub(1) as isize)).X
                                    + (*core::ptr::addr_of!((*fill_0).PointData.pointsR[0]).add(i_1 as usize)).X as ::core::ffi::c_int as REAL;
                                (*points_1.offset(i_1 as isize)).Y = (*points_1.offset(i_1.wrapping_sub(1) as isize)).Y
                                    + (*core::ptr::addr_of!((*fill_0).PointData.pointsR[0]).add(i_1 as usize)).Y as ::core::ffi::c_int as REAL;
                                i_1 = i_1.wrapping_add(1);
                            }
                        } else {
                            i_1 = 0;
                            while i_1 < (*fill_0).Count {
                                (*points_1.offset(i_1 as isize)).X = (*core::ptr::addr_of!((*fill_0).PointData.points[0]).add(i_1 as usize)).X as REAL;
                                (*points_1.offset(i_1 as isize)).Y = (*core::ptr::addr_of!((*fill_0).PointData.points[0]).add(i_1 as usize)).Y as REAL;
                                i_1 = i_1.wrapping_add(1);
                            }
                        }

                        stat = GdipFillClosedCurve2(
                            (*real_metafile).playback_graphics,
                            brush_1,
                            points_1,
                            (*fill_0).Count as INT,
                            (*fill_0).Tension as REAL,
                            mode_2,
                        );
                        free(points_1 as *mut ::core::ffi::c_void);
                    } else {
                        stat = OutOfMemory;
                    }
                } else {
                    stat = GdipFillClosedCurve2(
                        (*real_metafile).playback_graphics,
                        brush_1,
                        core::ptr::addr_of_mut!((*fill_0).PointData.pointsF) as *mut EmfPlusPointF as *const GpPointF,
                        (*fill_0).Count as INT,
                        (*fill_0).Tension as REAL,
                        mode_2,
                    );
                }

                GdipDeleteBrush(solidfill_0 as *mut GpBrush);
                return stat;
            }
            16398 => {
                // EmfPlusRecordTypeFillEllipse
                let mut fill_1: *mut EmfPlusFillEllipse = header as *mut EmfPlusFillEllipse;
                let mut solidfill_1: *mut GpSolidFill = core::ptr::null_mut();
                let mut brush_2: *mut GpBrush = core::ptr::null_mut();

                if (dataSize as usize)
                    <= core::mem::offset_of!(EmfPlusFillEllipse, RectData) - core::mem::size_of::<EmfPlusRecordHeader>()
                {
                    return InvalidParameter;
                }
                dataSize = dataSize.wrapping_sub((core::mem::offset_of!(EmfPlusFillEllipse, RectData) - core::mem::size_of::<EmfPlusRecordHeader>()) as UINT);

                if (dataSize as usize)
                    != (if (flags & 0x4000) != 0 {
                        core::mem::size_of::<EmfPlusRect>()
                    } else {
                        core::mem::size_of::<EmfPlusRectF>()
                    })
                {
                    return InvalidParameter;
                }

                if (flags & 0x8000) != 0 {
                    stat = GdipCreateSolidFill((*fill_1).BrushId as ARGB, core::ptr::addr_of_mut!(solidfill_1));
                    if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_uint {
                        return stat;
                    }
                    brush_2 = solidfill_1 as *mut GpBrush;
                } else {
                    if (*fill_1).BrushId >= EmfPlusObjectTableSize as DWORD
                        || (*real_metafile).objtable[(*fill_1).BrushId as usize].type_ as ::core::ffi::c_uint != ObjectTypeBrush as ::core::ffi::c_uint
                    {
                        return InvalidParameter;
                    }
                    brush_2 = (*real_metafile).objtable[(*fill_1).BrushId as usize].u.brush;
                }

                if (flags & 0x4000) != 0 {
                    stat = GdipFillEllipseI(
                        (*real_metafile).playback_graphics,
                        brush_2,
                        (*fill_1).RectData.rect.X as INT,
                        (*fill_1).RectData.rect.Y as INT,
                        (*fill_1).RectData.rect.Width as INT,
                        (*fill_1).RectData.rect.Height as INT,
                    );
                } else {
                    stat = GdipFillEllipse(
                        (*real_metafile).playback_graphics,
                        brush_2,
                        (*fill_1).RectData.rectF.X as REAL,
                        (*fill_1).RectData.rectF.Y as REAL,
                        (*fill_1).RectData.rectF.Width as REAL,
                        (*fill_1).RectData.rectF.Height as REAL,
                    );
                }

                GdipDeleteBrush(solidfill_1 as *mut GpBrush);
                return stat;
            }
            16400 => {
                // EmfPlusRecordTypeFillPie
                let mut fill_2: *mut EmfPlusFillPie = header as *mut EmfPlusFillPie;
                let mut solidfill_2: *mut GpSolidFill = core::ptr::null_mut();
                let mut brush_3: *mut GpBrush = core::ptr::null_mut();

                if (dataSize as usize)
                    <= core::mem::offset_of!(EmfPlusFillPie, RectData) - core::mem::size_of::<EmfPlusRecordHeader>()
                {
                    return InvalidParameter;
                }
                dataSize = dataSize.wrapping_sub((core::mem::offset_of!(EmfPlusFillPie, RectData) - core::mem::size_of::<EmfPlusRecordHeader>()) as UINT);

                if (dataSize as usize)
                    != (if (flags & 0x4000) != 0 {
                        core::mem::size_of::<EmfPlusRect>()
                    } else {
                        core::mem::size_of::<EmfPlusRectF>()
                    })
                {
                    return InvalidParameter;
                }

                if (flags & 0x8000) != 0 {
                    /* S */
                    stat = GdipCreateSolidFill((*fill_2).BrushId as ARGB, core::ptr::addr_of_mut!(solidfill_2));
                    if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_uint {
                        return stat;
                    }
                    brush_3 = solidfill_2 as *mut GpBrush;
                } else {
                    if (*fill_2).BrushId >= EmfPlusObjectTableSize as DWORD
                        || (*real_metafile).objtable[(*fill_2).BrushId as usize].type_ as ::core::ffi::c_uint != ObjectTypeBrush as ::core::ffi::c_uint
                    {
                        return InvalidParameter;
                    }
                    brush_3 = (*real_metafile).objtable[(*fill_2).BrushId as usize].u.brush;
                }

                if (flags & 0x4000) != 0 {
                    /* C */
                    stat = GdipFillPieI(
                        (*real_metafile).playback_graphics,
                        brush_3,
                        (*fill_2).RectData.rect.X as INT,
                        (*fill_2).RectData.rect.Y as INT,
                        (*fill_2).RectData.rect.Width as INT,
                        (*fill_2).RectData.rect.Height as INT,
                        (*fill_2).StartAngle as REAL,
                        (*fill_2).SweepAngle as REAL,
                    );
                } else {
                    stat = GdipFillPie(
                        (*real_metafile).playback_graphics,
                        brush_3,
                        (*fill_2).RectData.rectF.X as REAL,
                        (*fill_2).RectData.rectF.Y as REAL,
                        (*fill_2).RectData.rectF.Width as REAL,
                        (*fill_2).RectData.rectF.Height as REAL,
                        (*fill_2).StartAngle as REAL,
                        (*fill_2).SweepAngle as REAL,
                    );
                }

                GdipDeleteBrush(solidfill_2 as *mut GpBrush);
                return stat;
            }
            16405 => {
                // EmfPlusRecordTypeDrawPath
                let mut draw_1: *mut EmfPlusDrawPath = header as *mut EmfPlusDrawPath;
                let mut path_0: BYTE = (flags & 0xff) as BYTE;

                if dataSize as usize != core::mem::size_of::<DWORD>() {
                    return InvalidParameter;
                }

                if path_0 as ::core::ffi::c_int >= EmfPlusObjectTableSize || (*draw_1).PenId >= EmfPlusObjectTableSize as DWORD {
                    return InvalidParameter;
                }

                if (*real_metafile).objtable[path_0 as usize].type_ as ::core::ffi::c_uint != ObjectTypePath as ::core::ffi::c_uint
                    || (*real_metafile).objtable[(*draw_1).PenId as usize].type_ as ::core::ffi::c_uint != ObjectTypePen as ::core::ffi::c_uint
                {
                    return InvalidParameter;
                }

                return GdipDrawPath(
                    (*real_metafile).playback_graphics,
                    (*real_metafile).objtable[(*draw_1).PenId as usize].u.pen,
                    (*real_metafile).objtable[path_0 as usize].u.path,
                );
            }
            16402 => {
                // EmfPlusRecordTypeDrawArc
                let mut draw_2: *mut EmfPlusDrawArc = header as *mut EmfPlusDrawArc;
                let mut pen: BYTE = (flags & 0xff) as BYTE;

                if pen as ::core::ffi::c_int >= EmfPlusObjectTableSize
                    || (*real_metafile).objtable[pen as usize].type_ as ::core::ffi::c_uint != ObjectTypePen as ::core::ffi::c_uint
                {
                    return InvalidParameter;
                }

                if (dataSize as usize)
                    != (core::mem::offset_of!(EmfPlusDrawArc, RectData) - core::mem::size_of::<EmfPlusRecordHeader>()).wrapping_add(
                        if (flags & 0x4000) != 0 {
                            core::mem::size_of::<EmfPlusRect>()
                        } else {
                            core::mem::size_of::<EmfPlusRectF>()
                        },
                    )
                {
                    return InvalidParameter;
                }

                if (flags & 0x4000) != 0 {
                    /* C */
                    return GdipDrawArcI(
                        (*real_metafile).playback_graphics,
                        (*real_metafile).objtable[pen as usize].u.pen,
                        (*draw_2).RectData.rect.X as INT,
                        (*draw_2).RectData.rect.Y as INT,
                        (*draw_2).RectData.rect.Width as INT,
                        (*draw_2).RectData.rect.Height as INT,
                        (*draw_2).StartAngle as REAL,
                        (*draw_2).SweepAngle as REAL,
                    );
                } else {
                    return GdipDrawArc(
                        (*real_metafile).playback_graphics,
                        (*real_metafile).objtable[pen as usize].u.pen,
                        (*draw_2).RectData.rectF.X as REAL,
                        (*draw_2).RectData.rectF.Y as REAL,
                        (*draw_2).RectData.rectF.Width as REAL,
                        (*draw_2).RectData.rectF.Height as REAL,
                        (*draw_2).StartAngle as REAL,
                        (*draw_2).SweepAngle as REAL,
                    );
                }
            }
            16399 => {
                // EmfPlusRecordTypeDrawEllipse
                let mut draw_3: *mut EmfPlusDrawEllipse = header as *mut EmfPlusDrawEllipse;
                let mut pen_0: BYTE = (flags & 0xff) as BYTE;

                if pen_0 as ::core::ffi::c_int >= EmfPlusObjectTableSize
                    || (*real_metafile).objtable[pen_0 as usize].type_ as ::core::ffi::c_uint != ObjectTypePen as ::core::ffi::c_uint
                {
                    return InvalidParameter;
                }

                if (dataSize as usize)
                    != (if (flags & 0x4000) != 0 {
                        core::mem::size_of::<EmfPlusRect>()
                    } else {
                        core::mem::size_of::<EmfPlusRectF>()
                    })
                {
                    return InvalidParameter;
                }

                if (flags & 0x4000) != 0 {
                    /* C */
                    return GdipDrawEllipseI(
                        (*real_metafile).playback_graphics,
                        (*real_metafile).objtable[pen_0 as usize].u.pen,
                        (*draw_3).RectData.rect.X as INT,
                        (*draw_3).RectData.rect.Y as INT,
                        (*draw_3).RectData.rect.Width as INT,
                        (*draw_3).RectData.rect.Height as INT,
                    );
                } else {
                    return GdipDrawEllipse(
                        (*real_metafile).playback_graphics,
                        (*real_metafile).objtable[pen_0 as usize].u.pen,
                        (*draw_3).RectData.rectF.X as REAL,
                        (*draw_3).RectData.rectF.Y as REAL,
                        (*draw_3).RectData.rectF.Width as REAL,
                        (*draw_3).RectData.rectF.Height as REAL,
                    );
                }
            }
            16401 => {
                // EmfPlusRecordTypeDrawPie
                let mut draw_4: *mut EmfPlusDrawPie = header as *mut EmfPlusDrawPie;
                let mut pen_1: BYTE = (flags & 0xff) as BYTE;

                if pen_1 as ::core::ffi::c_int >= EmfPlusObjectTableSize
                    || (*real_metafile).objtable[pen_1 as usize].type_ as ::core::ffi::c_uint != ObjectTypePen as ::core::ffi::c_uint
                {
                    return InvalidParameter;
                }

                if (dataSize as usize)
                    != (core::mem::offset_of!(EmfPlusDrawPie, RectData) - core::mem::size_of::<EmfPlusRecordHeader>()).wrapping_add(
                        if (flags & 0x4000) != 0 {
                            core::mem::size_of::<EmfPlusRect>()
                        } else {
                            core::mem::size_of::<EmfPlusRectF>()
                        },
                    )
                {
                    return InvalidParameter;
                }

                if (flags & 0x4000) != 0 {
                    /* C */
                    return GdipDrawPieI(
                        (*real_metafile).playback_graphics,
                        (*real_metafile).objtable[pen_1 as usize].u.pen,
                        (*draw_4).RectData.rect.X as INT,
                        (*draw_4).RectData.rect.Y as INT,
                        (*draw_4).RectData.rect.Width as INT,
                        (*draw_4).RectData.rect.Height as INT,
                        (*draw_4).StartAngle as REAL,
                        (*draw_4).SweepAngle as REAL,
                    );
                } else {
                    return GdipDrawPie(
                        (*real_metafile).playback_graphics,
                        (*real_metafile).objtable[pen_1 as usize].u.pen,
                        (*draw_4).RectData.rectF.X as REAL,
                        (*draw_4).RectData.rectF.Y as REAL,
                        (*draw_4).RectData.rectF.Width as REAL,
                        (*draw_4).RectData.rectF.Height as REAL,
                        (*draw_4).StartAngle as REAL,
                        (*draw_4).SweepAngle as REAL,
                    );
                }
            }
            16395 => {
                // EmfPlusRecordTypeDrawRects
                let mut draw_5: *mut EmfPlusDrawRects = header as *mut EmfPlusDrawRects;
                let mut pen_2: BYTE = (flags & 0xff) as BYTE;
                let mut rects_0: *mut GpRectF = core::ptr::null_mut();

                if pen_2 as ::core::ffi::c_int >= EmfPlusObjectTableSize
                    || (*real_metafile).objtable[pen_2 as usize].type_ as ::core::ffi::c_uint != ObjectTypePen as ::core::ffi::c_uint
                {
                    return InvalidParameter;
                }

                if (dataSize as usize)
                    <= core::mem::offset_of!(EmfPlusDrawRects, RectData) - core::mem::size_of::<EmfPlusRecordHeader>()
                {
                    return InvalidParameter;
                }
                dataSize = dataSize.wrapping_sub((core::mem::offset_of!(EmfPlusDrawRects, RectData) - core::mem::size_of::<EmfPlusRecordHeader>()) as UINT);

                if (dataSize as usize)
                    != ((*draw_5).Count as usize).wrapping_mul(if (flags & 0x4000) != 0 {
                        core::mem::size_of::<EmfPlusRect>()
                    } else {
                        core::mem::size_of::<EmfPlusRectF>()
                    })
                {
                    return InvalidParameter;
                }

                if (flags & 0x4000) != 0 {
                    let mut i_2: DWORD = 0;

                    rects_0 = malloc(((*draw_5).Count as usize).wrapping_mul(core::mem::size_of::<GpRectF>())) as *mut GpRectF;
                    if rects_0.is_null() {
                        return OutOfMemory;
                    }

                    i_2 = 0;
                    while i_2 < (*draw_5).Count {
                        (*rects_0.offset(i_2 as isize)).X = (*core::ptr::addr_of!((*draw_5).RectData.rect[0]).add(i_2 as usize)).X as REAL;
                        (*rects_0.offset(i_2 as isize)).Y = (*core::ptr::addr_of!((*draw_5).RectData.rect[0]).add(i_2 as usize)).Y as REAL;
                        (*rects_0.offset(i_2 as isize)).Width = (*core::ptr::addr_of!((*draw_5).RectData.rect[0]).add(i_2 as usize)).Width as REAL;
                        (*rects_0.offset(i_2 as isize)).Height = (*core::ptr::addr_of!((*draw_5).RectData.rect[0]).add(i_2 as usize)).Height as REAL;
                        i_2 = i_2.wrapping_add(1);
                    }
                }

                stat = GdipDrawRectangles(
                    (*real_metafile).playback_graphics,
                    (*real_metafile).objtable[pen_2 as usize].u.pen,
                    if !rects_0.is_null() {
                        rects_0
                    } else {
                        core::ptr::addr_of_mut!((*draw_5).RectData.rectF) as *mut GpRectF
                    },
                    (*draw_5).Count as INT,
                );
                free(rects_0 as *mut ::core::ffi::c_void);
                return stat;
            }
            16438 => {
                // EmfPlusRecordTypeDrawDriverString
                let mut brush_4: *mut GpBrush = core::ptr::null_mut();
                let mut expected_size: DWORD = 0;
                let mut text: *mut UINT16 = core::ptr::null_mut();
                let mut positions: *mut PointF = core::ptr::null_mut();
                let mut solidfill_3: *mut GpSolidFill = core::ptr::null_mut();
                let mut alignedmem: *mut ::core::ffi::c_void = core::ptr::null_mut();
                let mut matrix_0: *mut GpMatrix = core::ptr::null_mut();
                let mut font: BYTE = (flags & 0xff) as BYTE;
                let mut draw_6: *mut EmfPlusDrawDriverString = header as *mut EmfPlusDrawDriverString;

                if font as ::core::ffi::c_int >= EmfPlusObjectTableSize
                    || (*real_metafile).objtable[font as usize].type_ as ::core::ffi::c_uint != ObjectTypeFont as ::core::ffi::c_uint
                {
                    return InvalidParameter;
                }

                expected_size = (core::mem::offset_of!(EmfPlusDrawDriverString, VariableData) - core::mem::size_of::<EmfPlusRecordHeader>()) as DWORD;
                if dataSize < expected_size || (*draw_6).GlyphCount <= 0 {
                    return InvalidParameter;
                }

                expected_size = expected_size.wrapping_add(
                    ((*draw_6).GlyphCount as usize).wrapping_mul(core::mem::size_of::<UINT16>() + core::mem::size_of::<PointF>()) as DWORD,
                );
                if (*draw_6).MatrixPresent != 0 {
                    expected_size = expected_size.wrapping_add(core::mem::size_of::<GpMatrix>() as DWORD);
                }

                /* Pad expected size to DWORD alignment. */
                expected_size = (expected_size.wrapping_add(3)) & !(3);

                if dataSize != expected_size {
                    return InvalidParameter;
                }

                if (flags & 0x8000) != 0 {
                    stat = GdipCreateSolidFill((*draw_6).brush.Color, core::ptr::addr_of_mut!(solidfill_3));

                    if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_uint {
                        return InvalidParameter;
                    }

                    brush_4 = solidfill_3 as *mut GpBrush;
                } else {
                    if (*draw_6).brush.BrushId >= EmfPlusObjectTableSize as DWORD
                        || (*real_metafile).objtable[(*draw_6).brush.BrushId as usize].type_ as ::core::ffi::c_uint != ObjectTypeBrush as ::core::ffi::c_uint
                    {
                        return InvalidParameter;
                    }

                    brush_4 = (*real_metafile).objtable[(*draw_6).brush.BrushId as usize].u.brush;
                }

                text = core::ptr::addr_of_mut!((*draw_6).VariableData[0]) as *mut UINT16;

                /* If GlyphCount is odd, all subsequent fields will be 2-byte
                   aligned rather than 4-byte aligned, which may lead to access
                   issues. Handle this case by making our own copy of positions. */
                if (*draw_6).GlyphCount % 2 != 0 {
                    let mut alloc_size: SIZE_T = ((*draw_6).GlyphCount as SIZE_T).wrapping_mul(core::mem::size_of::<PointF>() as SIZE_T);

                    if (*draw_6).MatrixPresent != 0 {
                        alloc_size = alloc_size.wrapping_add(core::mem::size_of::<GpMatrix>() as SIZE_T);
                    }

                    positions = malloc(alloc_size as size_t) as *mut PointF;
                    alignedmem = positions as *mut ::core::ffi::c_void;
                    if positions.is_null() {
                        GdipDeleteBrush(solidfill_3 as *mut GpBrush);
                        return OutOfMemory;
                    }

                    memcpy(
                        positions as *mut ::core::ffi::c_void,
                        text.offset((*draw_6).GlyphCount as isize) as *const ::core::ffi::c_void,
                        alloc_size as size_t,
                    );
                } else {
                    positions = text.offset((*draw_6).GlyphCount as isize) as *mut PointF;
                }

                if (*draw_6).MatrixPresent != 0 {
                    matrix_0 = positions.offset((*draw_6).GlyphCount as isize) as *mut GpMatrix;
                }

                stat = GdipDrawDriverString(
                    (*real_metafile).playback_graphics,
                    text,
                    (*draw_6).GlyphCount as INT,
                    (*real_metafile).objtable[font as usize].u.font,
                    brush_4,
                    positions,
                    (*draw_6).DriverStringOptionsFlags as INT,
                    matrix_0,
                );

                GdipDeleteBrush(solidfill_3 as *mut GpBrush);
                free(alignedmem);

                return stat;
            }
            16403 => {
                // EmfPlusRecordTypeFillRegion
                let fill_3: *mut EmfPlusFillRegion = header as *mut EmfPlusFillRegion;
                let mut solidfill_4: *mut GpSolidFill = core::ptr::null_mut();
                let mut brush_5: *mut GpBrush = core::ptr::null_mut();
                let mut region_2: BYTE = (flags & 0xff) as BYTE;

                if (dataSize as usize) != core::mem::size_of::<EmfPlusFillRegion>().wrapping_sub(core::mem::size_of::<EmfPlusRecordHeader>()) {
                    return InvalidParameter;
                }

                if region_2 as ::core::ffi::c_int >= EmfPlusObjectTableSize
                    || (*real_metafile).objtable[region_2 as usize].type_ as ::core::ffi::c_uint != ObjectTypeRegion as ::core::ffi::c_uint
                {
                    return InvalidParameter;
                }

                if (flags & 0x8000) != 0 {
                    stat = GdipCreateSolidFill((*fill_3).data.Color as ARGB, core::ptr::addr_of_mut!(solidfill_4));
                    if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_uint {
                        return stat;
                    }
                    brush_5 = solidfill_4 as *mut GpBrush;
                } else {
                    if (*fill_3).data.BrushId >= EmfPlusObjectTableSize as DWORD
                        || (*real_metafile).objtable[(*fill_3).data.BrushId as usize].type_ as ::core::ffi::c_uint != ObjectTypeBrush as ::core::ffi::c_uint
                    {
                        return InvalidParameter;
                    }
                    brush_5 = (*real_metafile).objtable[(*fill_3).data.BrushId as usize].u.brush;
                }

                stat = GdipFillRegion(
                    (*real_metafile).playback_graphics,
                    brush_5,
                    (*real_metafile).objtable[region_2 as usize].u.region,
                );
                GdipDeleteBrush(solidfill_4 as *mut GpBrush);

                return stat;
            }
            16413 => {
                // EmfPlusRecordTypeSetRenderingOrigin
                let origin: *const EmfPlusSetRenderingOrigin = header as *const EmfPlusSetRenderingOrigin;

                if (dataSize as usize).wrapping_add(core::mem::size_of::<EmfPlusRecordHeader>()) < core::mem::size_of::<EmfPlusSetRenderingOrigin>() {
                    return InvalidParameter;
                }

                return GdipSetRenderingOrigin((*real_metafile).playback_graphics, (*origin).x, (*origin).y);
            }
            _ => {
                if recordType as ::core::ffi::c_uint >= GDIP_EMFPLUS_RECORD_BASE as ::core::ffi::c_uint {
                    FIXME!("Not implemented for EMF+ record type %u\n", (recordType as ::core::ffi::c_uint).wrapping_sub(GDIP_EMFPLUS_RECORD_BASE as ::core::ffi::c_uint));
                } else {
                    FIXME!("Not implemented for record type %x\n", recordType as ::core::ffi::c_uint);
                }
                return NotImplemented;
            }
        }
    }

    return Ok_0;
}
unsafe extern "system" fn enum_metafile_proc(
    mut hDC: HDC,
    mut lpHTable: *mut HANDLETABLE,
    mut lpEMFR: *const ENHMETARECORD,
    mut nObj: ::core::ffi::c_int,
    mut lpData: LPARAM,
) -> ::core::ffi::c_int {
    let mut ret: BOOL = 0;
    let mut data: *mut enum_metafile_data = lpData as *mut enum_metafile_data;
    let mut pStr: *const BYTE = ::core::ptr::null::<BYTE>();
    (*(*data).metafile).handle_table = lpHTable;
    (*(*data).metafile).handle_count = nObj;
    if (*lpEMFR).iType == EMR_GDICOMMENT as DWORD {
        let mut comment: *const EMRGDICOMMENT =
            lpEMFR as *const EMRGDICOMMENT;
        if (*comment).cbData >= 4 as DWORD
            && memcmp(
                &raw const (*comment).Data as *const BYTE as *const ::core::ffi::c_void,
                b"EMF+\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
                4 as size_t,
            ) == 0 as ::core::ffi::c_int
        {
            let mut offset: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
            while (offset as usize)
                .wrapping_add(::core::mem::size_of::<EmfPlusRecordHeader>() as usize)
                <= (*comment).cbData as usize
            {
                let mut record: *const EmfPlusRecordHeader =
                    (&raw const (*comment).Data as *const BYTE).offset(offset as isize)
                        as *const BYTE as *const EmfPlusRecordHeader;
                if (*record).DataSize != 0 {
                    pStr = record.offset(1 as isize) as *const BYTE;
                } else {
                    pStr = ::core::ptr::null::<BYTE>();
                }
                ret = (*data).callback.unwrap_unchecked()(
                    (*record).Type as EmfPlusRecordType,
                    (*record).Flags as UINT,
                    (*record).DataSize as UINT,
                    pStr,
                    (*data).callback_data,
                );
                if ret == 0 {
                    return 0 as ::core::ffi::c_int;
                }
                offset = (offset as DWORD).wrapping_add((*record).Size) as ::core::ffi::c_int
                    as ::core::ffi::c_int;
            }
            return 1 as ::core::ffi::c_int;
        }
    }
    if (*lpEMFR).nSize != 8 as DWORD {
        pStr = &raw const (*lpEMFR).dParm as *const DWORD as *const BYTE;
    } else {
        pStr = ::core::ptr::null::<BYTE>();
    }
    return (*data).callback.unwrap_unchecked()(
        (*lpEMFR).iType as EmfPlusRecordType,
        0 as UINT,
        ((*lpEMFR).nSize as UINT).wrapping_sub(8 as UINT),
        pStr,
        (*data).callback_data,
    ) as ::core::ffi::c_int;
}

#[no_mangle]
pub unsafe extern "system" fn GdipEnumerateMetafileSrcRectDestPoints(
    graphics: *mut GpGraphics,
    metafile: *const GpMetafile,
    destPoints: *const GpPointF,
    count: INT,
    srcRect: *const GpRectF,
    srcUnit: Unit,
    callback: EnumerateMetafileProc,
    callbackData: *mut core::ffi::c_void,
    imageAttributes: *const GpImageAttributes,
) -> GpStatus {
    let mut data: enum_metafile_data = enum_metafile_data {
        callback: None,
        callback_data: core::ptr::null_mut::<core::ffi::c_void>(),
        metafile: core::ptr::null_mut::<GpMetafile>(),
    };
    let mut stat: GpStatus = Ok_0;
    let mut real_metafile: *mut GpMetafile = metafile as *mut GpMetafile;
    let mut state: GraphicsContainer = 0;
    let mut dst_path: *mut GpPath = core::ptr::null_mut::<GpPath>();
    let mut dst_bounds: RECT = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };

    if graphics.is_null()
        || metafile.is_null()
        || destPoints.is_null()
        || count != 3
        || srcRect.is_null()
    {
        return InvalidParameter;
    }

    if (*metafile).hemf.is_null() {
        return InvalidParameter;
    }

    if !(*metafile).playback_graphics.is_null() {
        return ObjectBusy;
    }

    data.callback = callback;
    data.callback_data = callbackData;
    data.metafile = real_metafile;

    (*real_metafile).playback_graphics = graphics;
    (*real_metafile).playback_dc = core::ptr::null_mut::<HDC__>();
    (*real_metafile).src_rect = *srcRect;

    memcpy(
        core::ptr::addr_of_mut!((*real_metafile).playback_points) as *mut core::ffi::c_void,
        destPoints as *const core::ffi::c_void,
        core::mem::size_of::<PointF>() * 3,
    );
    stat = GdipTransformPoints(
        graphics,
        CoordinateSpaceDevice,
        CoordinateSpaceWorld,
        core::ptr::addr_of_mut!((*real_metafile).playback_points) as *mut GpPointF,
        3,
    );

    if stat == Ok_0 {
        stat = GdipBeginContainer2(graphics, core::ptr::addr_of_mut!(state));
    }

    if stat == Ok_0 {
        stat = GdipSetPageScale(graphics, 1.0f32);

        if stat == Ok_0 {
            stat = GdipSetPageUnit(graphics, UnitPixel);
        }

        if stat == Ok_0 {
            stat = GdipResetWorldTransform(graphics);
        }

        if stat == Ok_0 {
            stat = GdipCreateRegion(core::ptr::addr_of_mut!((*real_metafile).base_clip));
        }

        if stat == Ok_0 {
            stat = GdipGetClip(graphics, (*real_metafile).base_clip);
        }

        if stat == Ok_0 {
            stat = GdipCreateRegion(core::ptr::addr_of_mut!((*real_metafile).clip));
        }

        if stat == Ok_0 {
            stat = GdipCreatePath(FillModeAlternate, core::ptr::addr_of_mut!(dst_path));
        }

        if stat == Ok_0 {
            let mut clip_points: [GpPointF; 4] =
                [PointF { X: 0., Y: 0. }; 4];

            clip_points[0] =
                (*real_metafile).playback_points[0];
            clip_points[1] =
                (*real_metafile).playback_points[1];
            clip_points[2].X =
                (*real_metafile).playback_points[1].X
                    + (*real_metafile).playback_points[2].X
                    - (*real_metafile).playback_points[0].X;
            clip_points[2].Y =
                (*real_metafile).playback_points[1].Y
                    + (*real_metafile).playback_points[2].Y
                    - (*real_metafile).playback_points[0].Y;
            clip_points[3] =
                (*real_metafile).playback_points[2];

            stat = GdipAddPathPolygon(
                dst_path,
                core::ptr::addr_of_mut!(clip_points) as *mut GpPointF,
                4,
            );

            if stat == Ok_0 {
                stat = GdipCombineRegionPath(
                    (*real_metafile).base_clip,
                    dst_path,
                    CombineModeIntersect,
                );
            }

            GdipDeletePath(dst_path);
        }

        if stat == Ok_0 {
            stat = GdipCreateMatrix(core::ptr::addr_of_mut!((*real_metafile).world_transform));
        }

        if stat == Ok_0 {
            (*real_metafile).page_unit = UnitDisplay;
            (*real_metafile).page_scale = 1.0f32;
            stat = METAFILE_PlaybackUpdateWorldTransform(real_metafile);
        }

        if stat == Ok_0 {
            stat = METAFILE_PlaybackUpdateClip(real_metafile);
        }

        if stat == Ok_0 {
            stat = METAFILE_PlaybackGetDC(real_metafile);

            dst_bounds.left = (*real_metafile).playback_points[0].X as LONG;
            dst_bounds.right = (*real_metafile).playback_points[1].X as LONG;
            dst_bounds.top = (*real_metafile).playback_points[0].Y as LONG;
            dst_bounds.bottom = (*real_metafile).playback_points[2].Y as LONG;
        }

        if stat == Ok_0 {
            EnumEnhMetaFile(
                (*real_metafile).playback_dc,
                (*metafile).hemf,
                Some(enum_metafile_proc),
                core::ptr::addr_of_mut!(data) as PVOID,
                core::ptr::addr_of_mut!(dst_bounds) as LPCRECT,
            );
        }

        METAFILE_PlaybackReleaseDC(real_metafile);

        GdipDeleteMatrix((*real_metafile).world_transform);
        (*real_metafile).world_transform = core::ptr::null_mut::<GpMatrix>();

        GdipDeleteRegion((*real_metafile).base_clip);
        (*real_metafile).base_clip = core::ptr::null_mut::<GpRegion>();

        GdipDeleteRegion((*real_metafile).clip);
        (*real_metafile).clip = core::ptr::null_mut::<GpRegion>();

        while !list_head(core::ptr::addr_of_mut!((*real_metafile).containers)).is_null() {
            let mut cont: *mut container = (list_head(core::ptr::addr_of_mut!(
                (*real_metafile).containers
            )) as *mut core::ffi::c_char)
                .offset(-(core::mem::offset_of!(container, entry) as isize))
                as *mut container;
            list_remove(core::ptr::addr_of_mut!((*cont).entry));
            GdipDeleteRegion((*cont).clip);
            free(cont as *mut core::ffi::c_void);
        }

        GdipEndContainer(graphics, state);
    }

    (*real_metafile).playback_graphics = core::ptr::null_mut::<GpGraphics>();
    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipEnumerateMetafileSrcRectDestRect(
    graphics: *mut GpGraphics,
    metafile: *const GpMetafile,
    dest: *const GpRectF,
    src: *const GpRectF,
    srcUnit: Unit,
    callback: EnumerateMetafileProc,
    cb_data: *mut core::ffi::c_void,
    attrs: *const GpImageAttributes,
) -> GpStatus {
    let mut points: [GpPointF; 3] = [GpPointF { X: 0.0, Y: 0.0 }; 3];

    if graphics.is_null() || metafile.is_null() || dest.is_null() {
        return InvalidParameter;
    }

    points[2 as usize].X = (*dest).X;
    points[0 as usize].X = points[2 as usize].X;
    points[1 as usize].Y = (*dest).Y;
    points[0 as usize].Y = points[1 as usize].Y;
    points[1 as usize].X = (*dest).X + (*dest).Width;
    points[2 as usize].Y = (*dest).Y + (*dest).Height;

    return GdipEnumerateMetafileSrcRectDestPoints(
        graphics,
        metafile,
        &raw mut points as *mut GpPointF,
        3 as INT,
        src,
        srcUnit,
        callback,
        cb_data,
        attrs,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipEnumerateMetafileSrcRectDestRectI(
    graphics: *mut GpGraphics,
    metafile: *const GpMetafile,
    destRect: *const Rect,
    srcRect: *const Rect,
    srcUnit: Unit,
    callback: EnumerateMetafileProc,
    cb_data: *mut core::ffi::c_void,
    attrs: *const GpImageAttributes,
) -> GpStatus {
    let mut destRectF: GpRectF = RectF {
        X: 0.,
        Y: 0.,
        Width: 0.,
        Height: 0.,
    };
    let mut srcRectF: GpRectF = RectF {
        X: 0.,
        Y: 0.,
        Width: 0.,
        Height: 0.,
    };

    destRectF.X = (*destRect).X as REAL;
    destRectF.Y = (*destRect).Y as REAL;
    destRectF.Width = (*destRect).Width as REAL;
    destRectF.Height = (*destRect).Height as REAL;

    srcRectF.X = (*srcRect).X as REAL;
    srcRectF.Y = (*srcRect).Y as REAL;
    srcRectF.Width = (*srcRect).Width as REAL;
    srcRectF.Height = (*srcRect).Height as REAL;

    GdipEnumerateMetafileSrcRectDestRect(
        graphics,
        metafile,
        core::ptr::addr_of_mut!(destRectF),
        core::ptr::addr_of_mut!(srcRectF),
        srcUnit,
        callback,
        cb_data,
        attrs,
    )
}

#[no_mangle]
pub unsafe extern "system" fn GdipEnumerateMetafileDestRect(
    graphics: *mut GpGraphics,
    metafile: *const GpMetafile,
    dest: *const GpRectF,
    callback: EnumerateMetafileProc,
    cb_data: *mut core::ffi::c_void,
    attrs: *const GpImageAttributes,
) -> GpStatus {
    let mut points: [GpPointF; 3] = core::mem::zeroed();

    if graphics.is_null() || metafile.is_null() || dest.is_null() {
        return InvalidParameter;
    }

    points[2].X = (*dest).X;
    points[0].X = points[2].X;
    points[1].Y = (*dest).Y;
    points[0].Y = points[1].Y;
    points[1].X = (*dest).X + (*dest).Width;
    points[2].Y = (*dest).Y + (*dest).Height;

    return GdipEnumerateMetafileSrcRectDestPoints(
        graphics,
        metafile,
        points.as_ptr(),
        3 as INT,
        &raw const (*metafile).bounds,
        (*metafile).unit as Unit,
        callback,
        cb_data,
        attrs,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipEnumerateMetafileDestRectI(
    graphics: *mut GpGraphics,
    metafile: *const GpMetafile,
    dest: *const GpRect,
    callback: EnumerateMetafileProc,
    cb_data: *mut core::ffi::c_void,
    attrs: *const GpImageAttributes,
) -> GpStatus {
    let mut destf: GpRectF = GpRectF {
        X: 0.0,
        Y: 0.0,
        Width: 0.0,
        Height: 0.0,
    };

    if graphics.is_null() || metafile.is_null() || dest.is_null() {
        return InvalidParameter;
    }

    destf.X = (*dest).X as REAL;
    destf.Y = (*dest).Y as REAL;
    destf.Width = (*dest).Width as REAL;
    destf.Height = (*dest).Height as REAL;

    return GdipEnumerateMetafileDestRect(
        graphics,
        metafile,
        core::ptr::addr_of_mut!(destf),
        callback,
        cb_data,
        attrs,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipEnumerateMetafileDestPoint(
    graphics: *mut GpGraphics,
    metafile: *const GpMetafile,
    dest: *const GpPointF,
    callback: EnumerateMetafileProc,
    cb_data: *mut core::ffi::c_void,
    attrs: *const GpImageAttributes,
) -> GpStatus {
    let mut destf: GpRectF = GpRectF {
        X: 0.0,
        Y: 0.0,
        Width: 0.0,
        Height: 0.0,
    };

    if graphics.is_null() || metafile.is_null() || dest.is_null() {
        return InvalidParameter;
    }

    destf.X = (*dest).X;
    destf.Y = (*dest).Y;
    destf.Width = units_to_pixels(
        (*metafile).bounds.Width,
        (*metafile).unit,
        (*metafile).image.xres,
        (*metafile).printer_display,
    );
    destf.Height = units_to_pixels(
        (*metafile).bounds.Height,
        (*metafile).unit,
        (*metafile).image.yres,
        (*metafile).printer_display,
    );

    return GdipEnumerateMetafileDestRect(
        graphics,
        metafile,
        core::ptr::addr_of_mut!(destf),
        callback,
        cb_data,
        attrs,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipEnumerateMetafileDestPointI(
    graphics: *mut GpGraphics,
    metafile: *const GpMetafile,
    dest: *const GpPoint,
    callback: EnumerateMetafileProc,
    cb_data: *mut core::ffi::c_void,
    attrs: *const GpImageAttributes,
) -> GpStatus {
    let mut ptf: GpPointF = GpPointF { X: 0.0, Y: 0.0 };

    if graphics.is_null() || metafile.is_null() || dest.is_null() {
        return InvalidParameter;
    }

    ptf.X = (*dest).X as REAL;
    ptf.Y = (*dest).Y as REAL;

    return GdipEnumerateMetafileDestPoint(
        graphics,
        metafile,
        core::ptr::addr_of_mut!(ptf),
        callback,
        cb_data,
        attrs,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetMetafileHeaderFromMetafile(
    mut metafile: *mut GpMetafile,
    mut header: *mut MetafileHeader,
) -> GpStatus {
    let mut status: GpStatus;

    if metafile.is_null() || header.is_null() {
        return InvalidParameter;
    }

    if !(*metafile).hemf.is_null() {
        status = GdipGetMetafileHeaderFromEmf((*metafile).hemf, header);
        if status != Ok_0 {
            return status;
        }
    } else {
        memset(
            header as *mut core::ffi::c_void,
            0,
            core::mem::size_of::<MetafileHeader>() as size_t,
        );
        (*header).Version = VERSION_MAGIC2 as UINT;
    }

    (*header).Type = (*metafile).metafile_type;
    (*header).DpiX = (*metafile).image.xres;
    (*header).DpiY = (*metafile).image.yres;
    (*header).Width = gdip_round((*metafile).bounds.Width);
    (*header).Height = gdip_round((*metafile).bounds.Height);

    return Ok_0;
}

unsafe extern "system" fn get_emfplus_header_proc(
    mut hDC: HDC,
    mut lpHTable: *mut HANDLETABLE,
    mut lpEMFR: *const ENHMETARECORD,
    mut nObj: ::core::ffi::c_int,
    mut lpData: LPARAM,
) -> ::core::ffi::c_int {
    let mut dst_header: *mut EmfPlusHeader = lpData as *mut EmfPlusHeader;
    if (*lpEMFR).iType == EMR_GDICOMMENT as DWORD {
        let mut comment: *const EMRGDICOMMENT = lpEMFR as *const EMRGDICOMMENT;
        if (*comment).cbData >= 4 as DWORD
            && memcmp(
                &raw const (*comment).Data as *const BYTE as *const ::core::ffi::c_void,
                b"EMF+\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
                4 as size_t,
            ) == 0 as ::core::ffi::c_int
        {
            let mut header: *const EmfPlusRecordHeader = (&raw const (*comment).Data as *const BYTE)
                .offset(4 as ::core::ffi::c_int as isize)
                as *const BYTE
                as *const EmfPlusRecordHeader;
            if (4 as usize).wrapping_add(::core::mem::size_of::<EmfPlusHeader>() as usize)
                <= (*comment).cbData as usize
                && (*header).Type as ::core::ffi::c_int
                    == EmfPlusRecordTypeHeader as ::core::ffi::c_int
            {
                memcpy(
                    dst_header as *mut ::core::ffi::c_void,
                    header as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<EmfPlusHeader>() as size_t,
                );
            }
        }
    } else if (*lpEMFR).iType == EMR_HEADER as DWORD {
        return TRUE;
    }
    return FALSE;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetMetafileHeaderFromEmf(
    mut hemf: HENHMETAFILE,
    mut header: *mut MetafileHeader,
) -> GpStatus {
    let mut emfheader: ENHMETAHEADER3 = ENHMETAHEADER3 {
        iType: 0,
        nSize: 0,
        rclBounds: _RECTL {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        },
        rclFrame: _RECTL {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        },
        dSignature: 0,
        nVersion: 0,
        nBytes: 0,
        nRecords: 0,
        nHandles: 0,
        sReserved: 0,
        nDescription: 0,
        offDescription: 0,
        nPalEntries: 0,
        szlDevice: tagSIZE { cx: 0, cy: 0 },
        szlMillimeters: tagSIZE { cx: 0, cy: 0 },
    };
    let mut emfplusheader: EmfPlusHeader = EmfPlusHeader {
        Header: EmfPlusRecordHeader {
            Type: 0,
            Flags: 0,
            Size: 0,
            DataSize: 0,
        },
        Version: 0,
        EmfPlusFlags: 0,
        LogicalDpiX: 0,
        LogicalDpiY: 0,
    };
    let mut metafile_type: MetafileType = MetafileTypeInvalid;
    WINE_TRACE!("(%p,%p)\n", hemf, header);
    if hemf.is_null() || header.is_null() {
        return InvalidParameter;
    }
    if GetEnhMetaFileHeader(
        hemf,
        ::core::mem::size_of::<ENHMETAHEADER3>() as UINT,
        core::ptr::addr_of_mut!(emfheader) as LPENHMETAHEADER,
    ) == 0 as UINT
    {
        return GenericError;
    }
    emfplusheader.Header.Type = 0 as WORD;
    EnumEnhMetaFile(
        ::core::ptr::null_mut::<HDC__>(),
        hemf,
        Some(
            get_emfplus_header_proc
                as unsafe extern "system" fn(
                    HDC,
                    *mut HANDLETABLE,
                    *const ENHMETARECORD,
                    ::core::ffi::c_int,
                    LPARAM,
                ) -> ::core::ffi::c_int,
        ),
        core::ptr::addr_of_mut!(emfplusheader) as PVOID,
        ::core::ptr::null::<RECT>(),
    );
    if emfplusheader.Header.Type as ::core::ffi::c_int
        == EmfPlusRecordTypeHeader as ::core::ffi::c_int
    {
        if (emfplusheader.Header.Flags as ::core::ffi::c_int
            & 1 as ::core::ffi::c_int)
            == 1 as ::core::ffi::c_int
        {
            metafile_type = MetafileTypeEmfPlusDual;
        } else {
            metafile_type = MetafileTypeEmfPlusOnly;
        }
    } else {
        metafile_type = MetafileTypeEmf;
    }
    (*header).Type = metafile_type;
    (*header).Size = emfheader.nBytes as UINT;
    (*header).DpiX = (emfheader.szlDevice.cx as REAL as ::core::ffi::c_double * 25.4f64
        / emfheader.szlMillimeters.cx as ::core::ffi::c_double) as REAL;
    (*header).DpiY = (emfheader.szlDevice.cy as REAL as ::core::ffi::c_double * 25.4f64
        / emfheader.szlMillimeters.cy as ::core::ffi::c_double) as REAL;
    (*header).X = gdip_round(
        (emfheader.rclFrame.left as REAL as ::core::ffi::c_double / 2540.0f64
            * (*header).DpiX as ::core::ffi::c_double) as REAL,
    );
    (*header).Y = gdip_round(
        (emfheader.rclFrame.top as REAL as ::core::ffi::c_double / 2540.0f64
            * (*header).DpiY as ::core::ffi::c_double) as REAL,
    );
    (*header).Width = gdip_round(
        ((emfheader.rclFrame.right - emfheader.rclFrame.left) as REAL as ::core::ffi::c_double
            / 2540.0f64
            * (*header).DpiX as ::core::ffi::c_double) as REAL,
    );
    (*header).Height = gdip_round(
        ((emfheader.rclFrame.bottom - emfheader.rclFrame.top) as REAL as ::core::ffi::c_double
            / 2540.0f64
            * (*header).DpiY as ::core::ffi::c_double) as REAL,
    );
    (*header).__bindgen_anon_1.EmfHeader = emfheader;
    if metafile_type as ::core::ffi::c_uint
        == MetafileTypeEmfPlusDual as ::core::ffi::c_int as ::core::ffi::c_uint
        || metafile_type as ::core::ffi::c_uint
            == MetafileTypeEmfPlusOnly as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*header).Version = emfplusheader.Version as UINT;
        (*header).EmfPlusFlags = emfplusheader.EmfPlusFlags as UINT;
        (*header).EmfPlusHeaderSize = emfplusheader.Header.Size as INT;
        (*header).LogicalDpiX = emfplusheader.LogicalDpiX as INT;
        (*header).LogicalDpiY = emfplusheader.LogicalDpiY as INT;
    } else {
        (*header).Version = emfheader.nVersion as UINT;
        (*header).EmfPlusFlags = 0 as UINT;
        (*header).EmfPlusHeaderSize = 0 as INT;
        (*header).LogicalDpiX = 0 as INT;
        (*header).LogicalDpiY = 0 as INT;
    }
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetMetafileHeaderFromWmf(
    mut hwmf: HMETAFILE,
    mut placeable: *const WmfPlaceableFileHeader,
    mut header: *mut MetafileHeader,
) -> GpStatus {
    let mut status: GpStatus = Ok_0;
    let mut metafile: *mut GpMetafile = core::ptr::null_mut::<GpMetafile>();
    WINE_TRACE!("(%p,%p,%p)\n", hwmf, placeable, header);
    status = GdipCreateMetafileFromWmf(
        hwmf,
        FALSE,
        placeable,
        core::ptr::addr_of_mut!(metafile),
    );
    if status as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        status = GdipGetMetafileHeaderFromMetafile(metafile, header);
        GdipDisposeImage(core::ptr::addr_of_mut!((*metafile).image));
    }
    return status;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetMetafileHeaderFromFile(
    filename: *const WCHAR,
    header: *mut MetafileHeader,
) -> GpStatus {
    let mut status: GpStatus;
    let mut metafile: *mut GpMetafile = core::ptr::null_mut();

    if filename.is_null() || header.is_null() {
        return InvalidParameter;
    }

    status = GdipCreateMetafileFromFile(filename, &mut metafile);
    if status == Ok_0 {
        status = GdipGetMetafileHeaderFromMetafile(metafile, header);
        GdipDisposeImage(core::ptr::addr_of_mut!((*metafile).image));
    }
    return status;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetMetafileHeaderFromStream(
    mut stream: *mut IStream,
    mut header: *mut MetafileHeader,
) -> GpStatus {
    let mut status: GpStatus;
    let mut metafile: *mut GpMetafile = core::ptr::null_mut();
    TRACE!("(%p,%p)\n", stream, header);
    if stream.is_null() || header.is_null() {
        return InvalidParameter;
    }
    status = GdipCreateMetafileFromStream(stream, core::ptr::addr_of_mut!(metafile));
    if status == Ok_0 {
        status = GdipGetMetafileHeaderFromMetafile(metafile, header);
        GdipDisposeImage(core::ptr::addr_of_mut!((*metafile).image));
    }
    return status;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateMetafileFromEmf(
    mut hemf: HENHMETAFILE,
    mut delete: BOOL,
    mut metafile: *mut *mut GpMetafile,
) -> GpStatus {
    let mut stat: GpStatus = Ok_0;
    let mut header: MetafileHeader = MetafileHeader {
        Type: MetafileTypeInvalid,
        Size: 0,
        Version: 0,
        EmfPlusFlags: 0,
        DpiX: 0.,
        DpiY: 0.,
        X: 0,
        Y: 0,
        Width: 0,
        Height: 0,
        __bindgen_anon_1: MetafileHeader__bindgen_ty_1 { WmfHeader: tagMETAHEADER {
                mtType: 0,
                mtHeaderSize: 0,
                mtVersion: 0,
                mtSize: 0,
                mtNoObjects: 0,
                mtMaxRecord: 0,
                mtNoParameters: 0,
            },
        },
        EmfPlusHeaderSize: 0,
        LogicalDpiX: 0,
        LogicalDpiY: 0,
    };
    WINE_TRACE!("(%p,%i,%p)\n", hemf, delete, metafile);
    if hemf.is_null() || metafile.is_null() {
        return InvalidParameter;
    }
    stat = GdipGetMetafileHeaderFromEmf(hemf, core::ptr::addr_of_mut!(header));
    if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        return stat;
    }
    *metafile = calloc(
        1 as size_t,
        ::core::mem::size_of::<GpMetafile>() as size_t,
    ) as *mut GpMetafile;
    if (*metafile).is_null() {
        return OutOfMemory;
    }
    (**metafile).image.type_ = ImageTypeMetafile;
    (**metafile).image.format = ImageFormatEMF;
    (**metafile).image.frame_count = 1 as UINT;
    (**metafile).image.xres = header.DpiX;
    (**metafile).image.yres = header.DpiY;
    (**metafile).bounds.X =
        (header.__bindgen_anon_1.EmfHeader.rclFrame.left as REAL as ::core::ffi::c_double / 2540.0f64
            * header.DpiX as ::core::ffi::c_double) as REAL;
    (**metafile).bounds.Y =
        (header.__bindgen_anon_1.EmfHeader.rclFrame.top as REAL as ::core::ffi::c_double / 2540.0f64
            * header.DpiY as ::core::ffi::c_double) as REAL;
    (**metafile).bounds.Width = ((header.__bindgen_anon_1.EmfHeader.rclFrame.right
        - header.__bindgen_anon_1.EmfHeader.rclFrame.left) as REAL
        as ::core::ffi::c_double
        / 2540.0f64
        * header.DpiX as ::core::ffi::c_double) as REAL;
    (**metafile).bounds.Height = ((header.__bindgen_anon_1.EmfHeader.rclFrame.bottom
        - header.__bindgen_anon_1.EmfHeader.rclFrame.top) as REAL
        as ::core::ffi::c_double
        / 2540.0f64
        * header.DpiY as ::core::ffi::c_double) as REAL;
    (**metafile).unit = UnitPixel;
    (**metafile).metafile_type = header.Type;
    (**metafile).hemf = hemf;
    (**metafile).preserve_hemf = (delete == 0) as ::core::ffi::c_int;
    /* If the 31th bit of EmfPlusFlags was set, metafile was recorded with a DC for a video display.
     * If clear, metafile was recorded with a DC for a printer */
    (**metafile).printer_display = ((header.EmfPlusFlags
        & (1 << 31))
        == 0) as ::core::ffi::c_int as BOOL;
    (**metafile).logical_dpix = header.LogicalDpiX as REAL;
    (**metafile).logical_dpiy = header.LogicalDpiY as REAL;
    list_init(core::ptr::addr_of_mut!((**metafile).containers));
    WINE_TRACE!("<-- %p\n", *metafile);
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateMetafileFromWmf(
    hwmf: HMETAFILE,
    delete: BOOL,
    placeable: *const WmfPlaceableFileHeader,
    metafile: *mut *mut GpMetafile,
) -> GpStatus {
    let mut read: UINT = 0;
    let mut copy: *mut BYTE = core::ptr::null_mut();
    let mut hemf: HENHMETAFILE = core::ptr::null_mut();
    let mut retval: GpStatus = Ok_0;
    if hwmf.is_null() || metafile.is_null() {
        return InvalidParameter;
    }
    *metafile = core::ptr::null_mut();
    read = GetMetaFileBitsEx(hwmf, 0 as UINT, core::ptr::null_mut());
    if read == 0 {
        return GenericError;
    }
    copy = malloc(read as usize) as *mut BYTE;
    GetMetaFileBitsEx(hwmf, read, copy as LPVOID);

    hemf = SetWinMetaFileBits(
        read,
        copy,
        core::ptr::null_mut(),
        core::ptr::null::<METAFILEPICT>(),
    );
    free(copy as *mut ::core::ffi::c_void);

    /* FIXME: We should store and use hwmf instead of converting to hemf */
    retval = GdipCreateMetafileFromEmf(hemf, TRUE as BOOL, metafile);

    if retval == Ok_0 {
        if !placeable.is_null() {
            (**metafile).image.xres = (*placeable).Inch as REAL;
            (**metafile).image.yres = (*placeable).Inch as REAL;
            (**metafile).bounds.X =
                ((*placeable).BoundingBox.Left as REAL) / ((*placeable).Inch as REAL);
            (**metafile).bounds.Y =
                ((*placeable).BoundingBox.Top as REAL) / ((*placeable).Inch as REAL);
            (**metafile).bounds.Width = ((*placeable).BoundingBox.Right as ::core::ffi::c_int
                - (*placeable).BoundingBox.Left as ::core::ffi::c_int)
                as REAL;
            (**metafile).bounds.Height = ((*placeable).BoundingBox.Bottom as ::core::ffi::c_int
                - (*placeable).BoundingBox.Top as ::core::ffi::c_int)
                as REAL;
            (**metafile).metafile_type = MetafileTypeWmfPlaceable;
        } else {
            (**metafile).metafile_type = MetafileTypeWmf;
        }
        (**metafile).image.format = ImageFormatWMF;

        if delete != 0 {
            DeleteMetaFile(hwmf);
        }
    } else {
        DeleteEnhMetaFile(hemf);
    }
    return retval;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateMetafileFromWmfFile(
    file: *const WCHAR,
    placeable: *const WmfPlaceableFileHeader,
    metafile: *mut *mut GpMetafile,
) -> GpStatus {
    let mut hmf: HMETAFILE;
    let mut emf: HENHMETAFILE;

    hmf = GetMetaFileW(file as LPCWSTR);
    if !hmf.is_null() {
        return GdipCreateMetafileFromWmf(hmf, TRUE, placeable, metafile);
    }

    emf = GetEnhMetaFileW(file as LPCWSTR);
    if !emf.is_null() {
        return GdipCreateMetafileFromEmf(emf, TRUE, metafile);
    }

    return GenericError;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateMetafileFromFile(file: *const WCHAR, metafile: *mut *mut GpMetafile) -> GpStatus {
    let mut status: GpStatus = Ok_0;
    let mut stream: *mut IStream = core::ptr::null_mut();

    if file.is_null() || metafile.is_null() {
        return InvalidParameter;
    }

    *metafile = core::ptr::null_mut();

    status = GdipCreateStreamOnFile(file, GENERIC_READ as UINT, core::ptr::addr_of_mut!(stream));
    if status == Ok_0 {
        status = GdipCreateMetafileFromStream(stream, metafile);
        IStream_Release(stream);
    }
    return status;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateMetafileFromStream(
    mut stream: *mut IStream,
    mut metafile: *mut *mut GpMetafile,
) -> GpStatus {
    let mut stat: GpStatus = Ok_0;
    WINE_TRACE!("%p %p\n", stream, metafile);
    stat = GdipLoadImageFromStream(stream, metafile as *mut *mut GpImage);
    if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        return stat;
    }
    if (**metafile).image.type_ as ::core::ffi::c_uint
        != ImageTypeMetafile as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        GdipDisposeImage(&raw mut (**metafile).image);
        *metafile = ::core::ptr::null_mut::<GpMetafile>();
        return GenericError;
    }
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetMetafileDownLevelRasterizationLimit(
    mut metafile: *const GpMetafile,
    mut limitDpi: *mut UINT,
) -> GpStatus {
    if metafile.is_null() || limitDpi.is_null() {
        return InvalidParameter;
    }

    if (*metafile).record_dc.is_null() {
        return WrongState;
    }

    *limitDpi = (*metafile).limit_dpi;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetMetafileDownLevelRasterizationLimit(
    mut metafile: *mut GpMetafile,
    mut limitDpi: UINT,
) -> GpStatus {
    if limitDpi == 0 {
        limitDpi = 96;
    }
    if metafile.is_null() || limitDpi < 10 {
        return InvalidParameter;
    }
    if (*metafile).record_dc.is_null() {
        return WrongState;
    }
    (*metafile).limit_dpi = limitDpi;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipConvertToEmfPlus(
    ref_0: *const GpGraphics,
    metafile: *mut GpMetafile,
    succ: *mut BOOL,
    emfType: EmfType,
    description: *const WCHAR,
    out_metafile: *mut *mut GpMetafile,
) -> GpStatus {
    static mut calls: i32 = 0;

    TRACE!(
        "(%p,%p,%p,%u,%s,%p)\n",
        ref_0,
        metafile,
        succ,
        emfType as u32,
        debugstr_w(description),
        out_metafile
    );

    if ref_0.is_null()
        || metafile.is_null()
        || out_metafile.is_null()
        || (emfType as u32) < (EmfTypeEmfOnly as u32)
        || (emfType as u32) > (EmfTypeEmfPlusDual as u32)
    {
        return InvalidParameter;
    }

    if !succ.is_null() {
        *succ = FALSE;
    }
    *out_metafile = core::ptr::null_mut::<GpMetafile>();

    let fresh15 = calls;
    calls = calls + 1;
    if fresh15 == 0 {
        FIXME!("not implemented\n");
    }

    return NotImplemented;
}

#[no_mangle]
pub unsafe extern "system" fn GdipEmfToWmfBits(
    mut hemf: HENHMETAFILE,
    mut cbData16: u32,
    mut pData16: LPBYTE,
    mut iMapMode: i32,
    mut eFlags: i32,
) -> GpStatus {
    FIXME!(
        "(%p, %d, %p, %d, %d): stub\n",
        hemf,
        cbData16,
        pData16,
        iMapMode,
        eFlags
    );
    return 6; // NotImplemented
}

#[no_mangle]
pub unsafe extern "system" fn GdipRecordMetafileFileName(
    fileName: *const WCHAR,
    hdc: HDC,
    type_0: EmfType,
    pFrameRect: *const GpRectF,
    frameUnit: MetafileFrameUnit,
    desc: *const WCHAR,
    metafile: *mut *mut GpMetafile,
) -> GpStatus {
    let mut record_dc: HDC = core::ptr::null_mut();
    let mut dpix: REAL = 0.0;
    let mut dpiy: REAL = 0.0;
    let mut framerect_factor_x: REAL = 0.0;
    let mut framerect_factor_y: REAL = 0.0;
    let mut rc: RECT = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    let mut lprc: *mut RECT = core::ptr::null_mut();
    let mut stat: GpStatus = Ok_0;

    if hdc.is_null()
        || (type_0 as ::core::ffi::c_uint) < EmfTypeEmfOnly as ::core::ffi::c_uint
        || (type_0 as ::core::ffi::c_uint) > EmfTypeEmfPlusDual as ::core::ffi::c_uint
        || metafile.is_null()
    {
        return InvalidParameter;
    }

    dpix = ((GetDeviceCaps(hdc, HORZRES) as REAL
        / GetDeviceCaps(hdc, HORZSIZE) as REAL) as f64
        * 25.4) as REAL;
    dpiy = ((GetDeviceCaps(hdc, VERTRES) as REAL
        / GetDeviceCaps(hdc, VERTSIZE) as REAL) as f64
        * 25.4) as REAL;

    if !pFrameRect.is_null() {
        match frameUnit as ::core::ffi::c_uint {
            2 => {
                framerect_factor_x = (2540.0f64 / dpix as f64) as REAL;
                framerect_factor_y = (2540.0f64 / dpiy as f64) as REAL;
            }
            3 => {
                framerect_factor_x = (2540.0f64 / 72.0f64) as REAL;
                framerect_factor_y = framerect_factor_x;
            }
            4 => {
                framerect_factor_x = 2540.0f32;
                framerect_factor_y = framerect_factor_x;
            }
            5 => {
                framerect_factor_x = (2540.0f64 / 300.0f64) as REAL;
                framerect_factor_y = framerect_factor_x;
            }
            6 => {
                framerect_factor_x = 100.0f32;
                framerect_factor_y = framerect_factor_x;
            }
            7 => {
                framerect_factor_x = 1.0f32;
                framerect_factor_y = framerect_factor_x;
            }
            _ => return InvalidParameter,
        }

        rc.left = (framerect_factor_x * (*pFrameRect).X) as LONG;
        rc.top = (framerect_factor_y * (*pFrameRect).Y) as LONG;
        rc.right = (rc.left as REAL + framerect_factor_x * (*pFrameRect).Width) as LONG;
        rc.bottom = (rc.top as REAL + framerect_factor_y * (*pFrameRect).Height) as LONG;

        lprc = core::ptr::addr_of_mut!(rc);
    } else {
        lprc = core::ptr::null_mut();
    }

    record_dc = CreateEnhMetaFileW(hdc, fileName, lprc, desc);

    if record_dc.is_null() {
        return GenericError;
    }

    *metafile = calloc(
        1 as usize,
        core::mem::size_of::<GpMetafile>(),
    ) as *mut GpMetafile;
    if (*metafile).is_null() {
        DeleteEnhMetaFile(CloseEnhMetaFile(record_dc));
        return OutOfMemory;
    }

    (**metafile).image.type_ = ImageTypeMetafile;
    (**metafile).image.flags = ImageFlagsNone as UINT;
    (**metafile).image.palette = core::ptr::null_mut();
    (**metafile).image.xres = dpix;
    (**metafile).image.yres = dpiy;
    (**metafile).bounds.Y = 0.0f32;
    (**metafile).bounds.X = (**metafile).bounds.Y;
    (**metafile).bounds.Height = 1.0f32;
    (**metafile).bounds.Width = (**metafile).bounds.Height;
    (**metafile).unit = UnitPixel;
    (**metafile).metafile_type = type_0 as MetafileType;
    (**metafile).record_dc = record_dc;
    (**metafile).comment_data = core::ptr::null_mut();
    (**metafile).comment_data_size = 0;
    (**metafile).comment_data_length = 0;
    (**metafile).limit_dpi = 96;
    (**metafile).hemf = core::ptr::null_mut();
    (**metafile).printer_display = (GetDeviceCaps(record_dc, TECHNOLOGY)
        == DT_RASPRINTER) as ::core::ffi::c_int as BOOL;
    (**metafile).logical_dpix = GetDeviceCaps(record_dc, LOGPIXELSX) as REAL;
    (**metafile).logical_dpiy = GetDeviceCaps(record_dc, LOGPIXELSY) as REAL;
    list_init(core::ptr::addr_of_mut!((**metafile).containers));

    if pFrameRect.is_null() {
        (**metafile).auto_frame = TRUE as BOOL;
        (**metafile).auto_frame_min.X = 0 as REAL;
        (**metafile).auto_frame_min.Y = 0 as REAL;
        (**metafile).auto_frame_max.X = -(1 as REAL);
        (**metafile).auto_frame_max.Y = -(1 as REAL);
    }

    stat = METAFILE_WriteHeader(*metafile, hdc);

    if stat != Ok_0 {
        DeleteEnhMetaFile(CloseEnhMetaFile(record_dc));
        free(*metafile as *mut ::core::ffi::c_void);
        *metafile = core::ptr::null_mut();
        return OutOfMemory;
    }

    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipRecordMetafileFileNameI(
    fileName: *const WCHAR,
    hdc: HDC,
    type_0: EmfType,
    pFrameRect: *const GpRect,
    frameUnit: MetafileFrameUnit,
    desc: *const WCHAR,
    metafile: *mut *mut GpMetafile,
) -> GpStatus {
    WINE_FIXME!("%s %p %d %p %d %s %p stub!\n", debugstr_w(fileName), hdc, type_0 as core::ffi::c_uint, pFrameRect, frameUnit as core::ffi::c_uint, debugstr_w(desc), metafile);
    return NotImplemented;
}

#[no_mangle]
pub unsafe extern "system" fn GdipConvertToEmfPlusToFile(
    refGraphics: *const GpGraphics,
    metafile: *mut GpMetafile,
    conversionSuccess: *mut BOOL,
    filename: *const WCHAR,
    emfType: EmfType,
    description: *const WCHAR,
    out_metafile: *mut *mut GpMetafile,
) -> GpStatus {
    WINE_FIXME!("stub: %p, %p, %p, %p, %u, %p, %p\n", refGraphics, metafile, conversionSuccess, filename, emfType as core::ffi::c_uint, description, out_metafile);
    return NotImplemented;
}

unsafe extern "C" fn METAFILE_CreateCompressedImageStream(image: *mut GpImage, stream: *mut *mut IStream, size: *mut DWORD) -> GpStatus {
    let mut zero: LARGE_INTEGER = core::mem::zeroed();
    let mut statstg: STATSTG = core::mem::zeroed();
    let mut stat: GpStatus;
    let mut hr: HRESULT;

    *size = 0;

    hr = CreateStreamOnHGlobal(core::ptr::null_mut(), TRUE, stream as *mut LPSTREAM);
    if hr < 0 {
        return hresult_to_status(hr);
    }

    stat = encode_image_png(image, *stream, core::ptr::null());
    if stat != Ok_0 {
        IStream_Release(*stream);
        return stat;
    }

    hr = IStream_Stat(*stream, core::ptr::addr_of_mut!(statstg), 1);
    if hr < 0 {
        IStream_Release(*stream);
        return hresult_to_status(hr);
    }
    *size = statstg.cbSize.u.LowPart;

    zero.QuadPart = 0;
    hr = IStream_Seek(*stream, zero, STREAM_SEEK_SET, core::ptr::null_mut());
    if hr < 0 {
        IStream_Release(*stream);
        return hresult_to_status(hr);
    }

    return Ok_0;
}

unsafe extern "C" fn METAFILE_FillEmfPlusBitmap(
    mut record: *mut EmfPlusBitmap,
    mut stream: *mut IStream,
    mut size: DWORD,
) -> GpStatus {
    let mut hr: HRESULT;

    (*record).Width = 0;
    (*record).Height = 0;
    (*record).Stride = 0;
    (*record).PixelFormat = 0;
    (*record).Type = BitmapDataTypeCompressed as DWORD;

    hr = IStream_Read(
        stream,
        core::ptr::addr_of_mut!((*record).BitmapData) as *mut BYTE as *mut core::ffi::c_void,
        size,
        core::ptr::null_mut(),
    );
    if ((hr) < 0) {
        return hresult_to_status(hr);
    }
    return Ok_0;
}

unsafe extern "C" fn METAFILE_AddImageObject(
    mut metafile: *mut GpMetafile,
    mut image: *mut GpImage,
    mut id: *mut DWORD,
) -> GpStatus {
    let mut object_record: *mut EmfPlusObject = ::core::ptr::null_mut::<EmfPlusObject>();
    let mut stat: GpStatus = Ok_0;
    let mut size: DWORD = 0;
    *id = -(1 as ::core::ffi::c_int) as DWORD;
    if (*metafile).metafile_type as ::core::ffi::c_uint
        != MetafileTypeEmfPlusOnly as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*metafile).metafile_type as ::core::ffi::c_uint
            != MetafileTypeEmfPlusDual as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return Ok_0;
    }
    if (*image).type_ as ::core::ffi::c_uint
        == ImageTypeBitmap as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut stream: *mut IStream = ::core::ptr::null_mut::<IStream>();
        let mut aligned_size: DWORD = 0;
        stat = METAFILE_CreateCompressedImageStream(image, &raw mut stream, &raw mut size);
        if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            return stat;
        }
        aligned_size = size.wrapping_add(3 as DWORD)
            & !(3 as DWORD);
        stat = METAFILE_AllocateRecord(
            metafile,
            EmfPlusRecordTypeObject,
            (core::mem::offset_of!(EmfPlusObject, ObjectData.image.ImageData.bitmap.BitmapData)
                + aligned_size as usize) as ::core::ffi::c_ulonglong as LONG as DWORD,
            &raw mut object_record as *mut *mut ::core::ffi::c_void,
        );
        if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            IStream_Release(stream);
            return stat;
        }
        memset(
            (&raw mut (*object_record)
                .ObjectData
                .image
                .ImageData
                .bitmap
                .BitmapData as *mut BYTE)
                .offset(size as isize) as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            aligned_size.wrapping_sub(size) as size_t,
        );
        *id = METAFILE_AddObjectId(metafile);
        (*object_record).Header.Flags = (*id
            | ((ObjectTypeImage as ::core::ffi::c_int) << 8) as DWORD)
            as WORD;
        (*object_record).ObjectData.image.Version = VERSION_MAGIC2 as DWORD;
        (*object_record).ObjectData.image.Type = ImageDataTypeBitmap;
        stat = METAFILE_FillEmfPlusBitmap(
            &raw mut (*object_record).ObjectData.image.ImageData.bitmap,
            stream,
            size,
        );
        IStream_Release(stream);
        if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            METAFILE_RemoveLastRecord(metafile, &raw mut (*object_record).Header);
        }
        return stat;
    } else if (*image).type_ as ::core::ffi::c_uint
        == ImageTypeMetafile as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut hemf: HENHMETAFILE = (*(image as *mut GpMetafile)).hemf;
        let mut metafile_record: *mut EmfPlusMetafile = ::core::ptr::null_mut::<EmfPlusMetafile>();
        if hemf.is_null() {
            return InvalidParameter;
        }
        size = GetEnhMetaFileBits(
            hemf,
            0 as UINT,
            ::core::ptr::null_mut::<BYTE>(),
        ) as DWORD;
        if size == 0 {
            return GenericError;
        }
        stat = METAFILE_AllocateRecord(
            metafile,
            EmfPlusRecordTypeObject,
            (core::mem::offset_of!(EmfPlusObject, ObjectData.image.ImageData.metafile.MetafileData)
                + size as usize) as ::core::ffi::c_ulonglong as LONG as DWORD,
            &raw mut object_record as *mut *mut ::core::ffi::c_void,
        );
        if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            return stat;
        }
        *id = METAFILE_AddObjectId(metafile);
        (*object_record).Header.Flags = (*id
            | ((ObjectTypeImage as ::core::ffi::c_int) << 8) as DWORD)
            as WORD;
        (*object_record).ObjectData.image.Version = VERSION_MAGIC2 as DWORD;
        (*object_record).ObjectData.image.Type = ImageDataTypeMetafile;
        metafile_record = &raw mut (*object_record).ObjectData.image.ImageData.metafile;
        (*metafile_record).Type = (*(image as *mut GpMetafile)).metafile_type as DWORD;
        (*metafile_record).MetafileDataSize = size;
        if GetEnhMetaFileBits(
            hemf,
            size as UINT,
            &raw mut (*metafile_record).MetafileData as LPBYTE,
        ) != size
        {
            METAFILE_RemoveLastRecord(metafile, &raw mut (*object_record).Header);
            return GenericError;
        }
        return Ok_0;
    } else {
        WINE_FIXME!("not supported image type (%d)\n", (*image).type_ as ::core::ffi::c_uint);
        return NotImplemented;
    }
}

unsafe extern "C" fn METAFILE_AddImageAttributesObject(metafile: *mut GpMetafile, attrs: *const GpImageAttributes, id: *mut DWORD) -> GpStatus {
    let mut object_record: *mut EmfPlusObject = core::ptr::null_mut();
    let mut attrs_record: *mut EmfPlusImageAttributes = core::ptr::null_mut();
    let mut stat: GpStatus;

    *id = (-1i32) as DWORD;

    if (*metafile).metafile_type != MetafileTypeEmfPlusOnly && (*metafile).metafile_type != MetafileTypeEmfPlusDual {
        return Ok_0;
    }

    if attrs.is_null() {
        return Ok_0;
    }

    stat = METAFILE_AllocateRecord(metafile, EmfPlusRecordTypeObject,
            (FIELD_OFFSET!(EmfPlusObject, ObjectData.image_attributes) as usize + core::mem::size_of::<EmfPlusImageAttributes>()) as DWORD,
            &raw mut object_record as *mut *mut core::ffi::c_void);
    if stat != Ok_0 {
        return stat;
    }

    *id = METAFILE_AddObjectId(metafile);
    (*object_record).Header.Flags = (*id | ((ObjectTypeImageAttributes as DWORD) << 8)) as WORD;
    attrs_record = &raw mut (*object_record).ObjectData.image_attributes;
    (*attrs_record).Version = VERSION_MAGIC2 as DWORD;
    (*attrs_record).Reserved1 = 0 as DWORD;
    (*attrs_record).WrapMode = (*attrs).wrap as DWORD;
    (*attrs_record).ClampColor = (*attrs).outside_color as EmfPlusARGB;
    (*attrs_record).ObjectClamp = (*attrs).clamp as DWORD;
    (*attrs_record).Reserved2 = 0 as DWORD;
    return Ok_0;
}
#[no_mangle]
pub unsafe extern "C" fn METAFILE_DrawImagePointsRect(metafile: *mut GpMetafile, image: *mut GpImage, points: *const GpPointF, count: INT, srcx: REAL, srcy: REAL, srcwidth: REAL, srcheight: REAL, srcUnit: GpUnit, imageAttributes: *const GpImageAttributes, callback: DrawImageAbort, callbackData: *mut core::ffi::c_void) -> GpStatus {
    let mut draw_image_record: *mut EmfPlusDrawImagePoints = core::ptr::null_mut();
    let mut image_id: DWORD = 0;
    let mut attributes_id: DWORD = 0;
    let mut stat: GpStatus;

    if count != 3 {
        return InvalidParameter;
    }

    if (*metafile).metafile_type == MetafileTypeEmf {
        FIXME!("MetafileTypeEmf metafiles not supported\n");
        return NotImplemented;
    } else {
        FIXME!("semi-stub\n");
    }

    if imageAttributes.is_null() {
        stat = METAFILE_AddImageObject(metafile, image, core::ptr::addr_of_mut!(image_id));
    } else if (*image).type_ == ImageTypeBitmap {
        let mut width: INT = (*(image as *mut GpBitmap)).width;
        let mut height: INT = (*(image as *mut GpBitmap)).height;
        let mut graphics: *mut GpGraphics = core::ptr::null_mut();
        let mut bitmap: *mut GpBitmap = core::ptr::null_mut();

        stat = GdipCreateBitmapFromScan0(width, height,
                0, PixelFormat32bppARGB, core::ptr::null_mut(), core::ptr::addr_of_mut!(bitmap));
        if stat != Ok_0 {
            return stat;
        }

        stat = GdipGetImageGraphicsContext(bitmap as *mut GpImage, core::ptr::addr_of_mut!(graphics));
        if stat != Ok_0 {
            GdipDisposeImage(bitmap as *mut GpImage);
            return stat;
        }

        stat = GdipDrawImageRectRectI(graphics, image, 0, 0, width, height,
                0, 0, width, height, UnitPixel, imageAttributes, None, core::ptr::null_mut());
        GdipDeleteGraphics(graphics);
        if stat != Ok_0 {
            GdipDisposeImage(bitmap as *mut GpImage);
            return stat;
        }

        stat = METAFILE_AddImageObject(metafile, bitmap as *mut GpImage, core::ptr::addr_of_mut!(image_id));
        GdipDisposeImage(bitmap as *mut GpImage);
    } else {
        FIXME!("imageAttributes not supported (image type %d)\n", (*image).type_);
        return NotImplemented;
    }
    if stat != Ok_0 {
        return stat;
    }

    stat = METAFILE_AddImageAttributesObject(metafile, imageAttributes, core::ptr::addr_of_mut!(attributes_id));
    if stat != Ok_0 {
        return stat;
    }

    stat = METAFILE_AllocateRecord(metafile, EmfPlusRecordTypeDrawImagePoints,
        core::mem::size_of::<EmfPlusDrawImagePoints>() as DWORD, core::ptr::addr_of_mut!(draw_image_record) as *mut *mut core::ffi::c_void);
    if stat != Ok_0 {
        return stat;
    }

    (*draw_image_record).Header.Flags = image_id as WORD;
    (*draw_image_record).ImageAttributesID = attributes_id;
    (*draw_image_record).SrcUnit = UnitPixel as DWORD;
    (*draw_image_record).SrcRect.X = units_to_pixels(srcx, srcUnit, (*metafile).image.xres, (*metafile).printer_display);
    (*draw_image_record).SrcRect.Y = units_to_pixels(srcy, srcUnit, (*metafile).image.yres, (*metafile).printer_display);
    (*draw_image_record).SrcRect.Width = units_to_pixels(srcwidth, srcUnit, (*metafile).image.xres, (*metafile).printer_display);
    (*draw_image_record).SrcRect.Height = units_to_pixels(srcheight, srcUnit, (*metafile).image.yres, (*metafile).printer_display);
    (*draw_image_record).count = 3;
    memcpy(
        core::ptr::addr_of_mut!((*draw_image_record).PointData.pointsF) as *mut EmfPlusPointF as *mut core::ffi::c_void,
        points as *const core::ffi::c_void,
        (3 as usize).wrapping_mul(core::mem::size_of::<GpPointF>()),
    );
    METAFILE_WriteRecords(metafile);
    return Ok_0;
}
#[no_mangle]
pub unsafe extern "C" fn METAFILE_AddSimpleProperty(metafile: *mut GpMetafile, prop: SHORT, val: SHORT) -> GpStatus {
    let mut record: *mut EmfPlusRecordHeader = core::ptr::null_mut();
    let mut stat: GpStatus;
    if (*metafile).metafile_type as u32 != MetafileTypeEmfPlusOnly as i32 as u32
        && (*metafile).metafile_type as u32 != MetafileTypeEmfPlusDual as i32 as u32
    {
        return Ok_0;
    }
    stat = METAFILE_AllocateRecord(
        metafile,
        prop as EmfPlusRecordType,
        core::mem::size_of::<EmfPlusRecordHeader>() as DWORD,
        core::ptr::addr_of_mut!(record) as *mut *mut core::ffi::c_void,
    );
    if stat as u32 != Ok_0 as i32 as u32 {
        return stat;
    }
    (*record).Flags = val as WORD;
    METAFILE_WriteRecords(metafile);
    return Ok_0;
}

unsafe extern "C" fn METAFILE_AddPathObject(metafile: *mut GpMetafile, path: *mut GpPath, id: *mut DWORD) -> GpStatus {
    let mut object_record: *mut EmfPlusObject = core::ptr::null_mut();
    let mut stat: GpStatus = Ok_0;
    let mut size: DWORD = 0;

    *id = (-(1 as i32)) as DWORD;
    if (*metafile).metafile_type != MetafileTypeEmfPlusOnly && (*metafile).metafile_type != MetafileTypeEmfPlusDual {
        return Ok_0;
    }

    size = write_path_data(path, core::ptr::null_mut());
    stat = METAFILE_AllocateRecord(
        metafile,
        EmfPlusRecordTypeObject,
        (core::mem::offset_of!(EmfPlusObject, ObjectData.path) as DWORD).wrapping_add(size),
        core::ptr::addr_of_mut!(object_record) as *mut *mut core::ffi::c_void,
    );
    if stat != Ok_0 {
        return stat;
    }

    *id = METAFILE_AddObjectId(metafile);
    (*object_record).Header.Flags =
        (*id | ((ObjectTypePath as DWORD) << (8 as u32))) as WORD;
    write_path_data(
        path,
        core::ptr::addr_of_mut!((*object_record).ObjectData.path) as *mut core::ffi::c_void,
    );
    return Ok_0;
}

unsafe extern "C" fn METAFILE_AddPenObject(
    metafile: *mut GpMetafile,
    pen: *mut GpPen,
    id: *mut DWORD,
) -> GpStatus {
    let mut custom_start_cap_size: DWORD = 0 as DWORD;
    let mut custom_start_cap_data_size: DWORD = 0 as DWORD;
    let mut custom_start_cap_path_size: DWORD = 0 as DWORD;
    let mut custom_end_cap_size: DWORD = 0 as DWORD;
    let mut custom_end_cap_data_size: DWORD = 0 as DWORD;
    let mut custom_end_cap_path_size: DWORD = 0 as DWORD;
    let mut i: DWORD = 0;
    let mut data_flags: DWORD = 0;
    let mut pen_data_size: DWORD = 0;
    let mut brush_size: DWORD = 0;
    let mut object_record: *mut EmfPlusObject = ::core::ptr::null_mut::<EmfPlusObject>();
    let mut pen_data: *mut EmfPlusPenData = ::core::ptr::null_mut::<EmfPlusPenData>();
    let mut stat: GpStatus = Ok_0;
    let mut result: BOOL = 0;

    *id = (-(1 as ::core::ffi::c_int)) as DWORD;
    if (*metafile).metafile_type as ::core::ffi::c_uint
        != MetafileTypeEmfPlusOnly as ::core::ffi::c_uint
        && (*metafile).metafile_type as ::core::ffi::c_uint
            != MetafileTypeEmfPlusDual as ::core::ffi::c_uint
    {
        return Ok_0;
    }

    data_flags = 0 as DWORD;
    pen_data_size = core::mem::offset_of!(EmfPlusPenData, OptionalData) as DWORD;

    GdipIsMatrixIdentity(&raw mut (*pen).transform, &raw mut result);
    if result == 0 {
        data_flags |= PenDataTransform as DWORD;
        pen_data_size = pen_data_size
            .wrapping_add(core::mem::size_of::<EmfPlusTransformMatrix>() as DWORD);
    }
    if (*pen).startcap as ::core::ffi::c_uint != LineCapFlat as ::core::ffi::c_uint {
        data_flags |= PenDataStartCap as DWORD;
        pen_data_size = pen_data_size.wrapping_add(core::mem::size_of::<DWORD>() as DWORD);
    }
    if (*pen).endcap as ::core::ffi::c_uint != LineCapFlat as ::core::ffi::c_uint {
        data_flags |= PenDataEndCap as DWORD;
        pen_data_size = pen_data_size.wrapping_add(core::mem::size_of::<DWORD>() as DWORD);
    }
    if (*pen).join as ::core::ffi::c_uint != LineJoinMiter as ::core::ffi::c_uint {
        data_flags |= PenDataJoin as DWORD;
        pen_data_size = pen_data_size.wrapping_add(core::mem::size_of::<DWORD>() as DWORD);
    }
    if (*pen).miterlimit != 10.0f32 {
        data_flags |= PenDataMiterLimit as DWORD;
        pen_data_size = pen_data_size.wrapping_add(core::mem::size_of::<REAL>() as DWORD);
    }
    if (*pen).style != GP_DEFAULT_PENSTYLE as UINT {
        data_flags |= PenDataLineStyle as DWORD;
        pen_data_size = pen_data_size.wrapping_add(core::mem::size_of::<DWORD>() as DWORD);
    }
    if (*pen).dashcap as ::core::ffi::c_uint != DashCapFlat as ::core::ffi::c_uint {
        data_flags |= PenDataDashedLineCap as DWORD;
        pen_data_size = pen_data_size.wrapping_add(core::mem::size_of::<DWORD>() as DWORD);
    }
    data_flags |= PenDataDashedLineOffset as DWORD;
    pen_data_size = pen_data_size.wrapping_add(core::mem::size_of::<REAL>() as DWORD);
    if (*pen).numdashes != 0 {
        data_flags |= PenDataDashedLine as DWORD;
        pen_data_size = (pen_data_size as usize).wrapping_add(
            core::mem::size_of::<DWORD>().wrapping_add(
                ((*pen).numdashes as usize).wrapping_mul(core::mem::size_of::<REAL>() as usize),
            ),
        ) as DWORD;
    }
    if (*pen).align as ::core::ffi::c_uint != PenAlignmentCenter as ::core::ffi::c_uint {
        data_flags |= PenDataNonCenter as DWORD;
        pen_data_size = pen_data_size.wrapping_add(core::mem::size_of::<DWORD>() as DWORD);
    }
    /* TODO: Add support for PenDataCompoundLine */
    if !(*pen).customstart.is_null() {
        data_flags |= PenDataCustomStartCap as DWORD;
        METAFILE_PrepareCustomLineCapData(
            (*pen).customstart,
            &raw mut custom_start_cap_size,
            &raw mut custom_start_cap_data_size,
            &raw mut custom_start_cap_path_size,
        );
        pen_data_size = pen_data_size.wrapping_add(custom_start_cap_size);
    }
    if !(*pen).customend.is_null() {
        data_flags |= PenDataCustomEndCap as DWORD;
        METAFILE_PrepareCustomLineCapData(
            (*pen).customend,
            &raw mut custom_end_cap_size,
            &raw mut custom_end_cap_data_size,
            &raw mut custom_end_cap_path_size,
        );
        pen_data_size = pen_data_size.wrapping_add(custom_end_cap_size);
    }

    stat = METAFILE_PrepareBrushData((*pen).brush, &raw mut brush_size);
    if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_uint {
        return stat;
    }

    stat = METAFILE_AllocateRecord(
        metafile,
        EmfPlusRecordTypeObject,
        (core::mem::offset_of!(EmfPlusObject, ObjectData.pen.data) as DWORD)
            .wrapping_add(pen_data_size)
            .wrapping_add(brush_size),
        &raw mut object_record as *mut *mut ::core::ffi::c_void,
    );
    if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_uint {
        return stat;
    }

    *id = METAFILE_AddObjectId(metafile);
    (*object_record).Header.Flags =
        (*id | ((ObjectTypePen as DWORD) << (8 as DWORD))) as WORD;
    (*object_record).ObjectData.pen.Version = VERSION_MAGIC2 as DWORD;
    (*object_record).ObjectData.pen.Type = 0 as DWORD;

    pen_data = &raw mut (*object_record).ObjectData.pen.data as *mut BYTE as *mut EmfPlusPenData;
    (*pen_data).PenDataFlags = data_flags;
    (*pen_data).PenUnit = (*pen).unit as DWORD;
    (*pen_data).PenWidth = (*pen).width;

    i = 0 as DWORD;
    if data_flags & PenDataTransform as DWORD != 0 {
        let mut m: *mut EmfPlusTransformMatrix = (&raw mut (*pen_data).OptionalData as *mut BYTE)
            .offset(i as isize) as *mut EmfPlusTransformMatrix;
        memcpy(
            m as *mut ::core::ffi::c_void,
            &raw mut (*pen).transform as *const ::core::ffi::c_void,
            core::mem::size_of::<EmfPlusTransformMatrix>() as size_t,
        );
        i = i.wrapping_add(core::mem::size_of::<EmfPlusTransformMatrix>() as DWORD);
    }
    if data_flags & PenDataStartCap as DWORD != 0 {
        *((&raw mut (*pen_data).OptionalData as *mut BYTE).offset(i as isize) as *mut DWORD) =
            (*pen).startcap as DWORD;
        i = i.wrapping_add(core::mem::size_of::<DWORD>() as DWORD);
    }
    if data_flags & PenDataEndCap as DWORD != 0 {
        *((&raw mut (*pen_data).OptionalData as *mut BYTE).offset(i as isize) as *mut DWORD) =
            (*pen).endcap as DWORD;
        i = i.wrapping_add(core::mem::size_of::<DWORD>() as DWORD);
    }
    if data_flags & PenDataJoin as DWORD != 0 {
        *((&raw mut (*pen_data).OptionalData as *mut BYTE).offset(i as isize) as *mut DWORD) =
            (*pen).join as DWORD;
        i = i.wrapping_add(core::mem::size_of::<DWORD>() as DWORD);
    }
    if data_flags & PenDataMiterLimit as DWORD != 0 {
        *((&raw mut (*pen_data).OptionalData as *mut BYTE).offset(i as isize) as *mut REAL) =
            (*pen).miterlimit;
        i = i.wrapping_add(core::mem::size_of::<REAL>() as DWORD);
    }
    if data_flags & PenDataLineStyle as DWORD != 0 {
        match ((*pen).style & PS_STYLE_MASK as UINT) as INT {
            PS_SOLID => {
                *((&raw mut (*pen_data).OptionalData as *mut BYTE).offset(i as isize)
                    as *mut DWORD) = LineStyleSolid as ::core::ffi::c_int as DWORD;
            }
            PS_DASH => {
                *((&raw mut (*pen_data).OptionalData as *mut BYTE).offset(i as isize)
                    as *mut DWORD) = LineStyleDash as ::core::ffi::c_int as DWORD;
            }
            PS_DOT => {
                *((&raw mut (*pen_data).OptionalData as *mut BYTE).offset(i as isize)
                    as *mut DWORD) = LineStyleDot as ::core::ffi::c_int as DWORD;
            }
            PS_DASHDOT => {
                *((&raw mut (*pen_data).OptionalData as *mut BYTE).offset(i as isize)
                    as *mut DWORD) = LineStyleDashDot as ::core::ffi::c_int as DWORD;
            }
            PS_DASHDOTDOT => {
                *((&raw mut (*pen_data).OptionalData as *mut BYTE).offset(i as isize)
                    as *mut DWORD) = LineStyleDashDotDot as ::core::ffi::c_int as DWORD;
            }
            _ => {
                *((&raw mut (*pen_data).OptionalData as *mut BYTE).offset(i as isize)
                    as *mut DWORD) = LineStyleCustom as ::core::ffi::c_int as DWORD;
            }
        }
        i = i.wrapping_add(core::mem::size_of::<DWORD>() as DWORD);
    }
    if data_flags & PenDataDashedLineCap as DWORD != 0 {
        *((&raw mut (*pen_data).OptionalData as *mut BYTE).offset(i as isize) as *mut DWORD) =
            (*pen).dashcap as DWORD;
        i = i.wrapping_add(core::mem::size_of::<DWORD>() as DWORD);
    }
    if data_flags & PenDataDashedLineOffset as DWORD != 0 {
        *((&raw mut (*pen_data).OptionalData as *mut BYTE).offset(i as isize) as *mut REAL) =
            (*pen).offset;
        i = i.wrapping_add(core::mem::size_of::<REAL>() as DWORD);
    }
    if data_flags & PenDataDashedLine as DWORD != 0 {
        let mut j: ::core::ffi::c_int = 0;

        *((&raw mut (*pen_data).OptionalData as *mut BYTE).offset(i as isize) as *mut DWORD) =
            (*pen).numdashes as DWORD;
        i = i.wrapping_add(core::mem::size_of::<DWORD>() as DWORD);

        j = 0 as ::core::ffi::c_int;
        while j < (*pen).numdashes {
            *((&raw mut (*pen_data).OptionalData as *mut BYTE).offset(i as isize) as *mut REAL) =
                *(*pen).dashes.offset(j as isize);
            i = i.wrapping_add(core::mem::size_of::<REAL>() as DWORD);
            j += 1;
        }
    }
    if data_flags & PenDataNonCenter as DWORD != 0 {
        *((&raw mut (*pen_data).OptionalData as *mut BYTE).offset(i as isize) as *mut REAL) =
            (*pen).align as REAL;
        i = i.wrapping_add(core::mem::size_of::<DWORD>() as DWORD);
    }
    if data_flags & PenDataCustomStartCap as DWORD != 0 {
        METAFILE_FillCustomLineCapData(
            (*pen).customstart,
            (&raw mut (*pen_data).OptionalData as *mut BYTE).offset(i as isize),
            (*pen).miterlimit,
            custom_start_cap_data_size,
            custom_start_cap_path_size,
        );
        i = i.wrapping_add(custom_start_cap_size);
    }
    if data_flags & PenDataCustomEndCap as DWORD != 0 {
        METAFILE_FillCustomLineCapData(
            (*pen).customend,
            (&raw mut (*pen_data).OptionalData as *mut BYTE).offset(i as isize),
            (*pen).miterlimit,
            custom_end_cap_data_size,
            custom_end_cap_path_size,
        );
        i = i.wrapping_add(custom_end_cap_size);
    }

    METAFILE_FillBrushData(
        (*pen).brush,
        (&raw mut (*object_record).ObjectData.pen.data as *mut BYTE)
            .offset(pen_data_size as isize) as *mut EmfPlusBrush,
    );
    return Ok_0;
}
#[no_mangle]
pub unsafe extern "C" fn METAFILE_DrawPath(
    metafile: *mut GpMetafile,
    pen: *mut GpPen,
    path: *mut GpPath,
) -> GpStatus {
    let mut draw_path_record: *mut EmfPlusDrawPath = core::ptr::null_mut();
    let mut path_id: DWORD = 0;
    let mut pen_id: DWORD = 0;
    let mut stat: GpStatus;

    if (*metafile).metafile_type == MetafileTypeEmf {
        FIXME!("stub!\n");
        return NotImplemented;
    }

    stat = METAFILE_AddPenObject(metafile, pen, core::ptr::addr_of_mut!(pen_id));
    if stat != Ok_0 {
        return stat;
    }

    stat = METAFILE_AddPathObject(metafile, path, core::ptr::addr_of_mut!(path_id));
    if stat != Ok_0 {
        return stat;
    }

    stat = METAFILE_AllocateRecord(
        metafile,
        EmfPlusRecordTypeDrawPath,
        core::mem::size_of::<EmfPlusDrawPath>() as DWORD,
        core::ptr::addr_of_mut!(draw_path_record) as *mut *mut core::ffi::c_void,
    );
    if stat != Ok_0 {
        return stat;
    }
    (*draw_path_record).Header.Type = EmfPlusRecordTypeDrawPath as WORD;
    (*draw_path_record).Header.Flags = path_id as WORD;
    (*draw_path_record).PenId = pen_id;

    METAFILE_WriteRecords(metafile);
    return Ok_0;
}
#[no_mangle]
pub unsafe extern "C" fn METAFILE_DrawEllipse(
    mut metafile: *mut GpMetafile,
    mut pen: *mut GpPen,
    mut rect: *mut GpRectF,
) -> GpStatus {
    let mut record: *mut EmfPlusDrawEllipse = core::ptr::null_mut::<EmfPlusDrawEllipse>();
    let mut is_int_rect: BOOL = 0;
    let mut stat: GpStatus = Ok_0;
    let mut pen_id: DWORD = 0;
    if (*metafile).metafile_type as core::ffi::c_uint
        == MetafileTypeEmf as core::ffi::c_int as core::ffi::c_uint
    {
        return NotImplemented;
    }
    stat = METAFILE_AddPenObject(metafile, pen, &raw mut pen_id);
    if stat as core::ffi::c_uint != Ok_0 as core::ffi::c_int as core::ffi::c_uint {
        return stat;
    }
    is_int_rect = is_integer_rect(rect);
    stat = METAFILE_AllocateRecord(
        metafile,
        EmfPlusRecordTypeDrawEllipse,
        (core::mem::offset_of!(EmfPlusDrawEllipse, RectData) as usize).wrapping_add(
            if is_int_rect != 0 {
                core::mem::size_of::<EmfPlusRect>() as usize
            } else {
                core::mem::size_of::<EmfPlusRectF>() as usize
            },
        ) as DWORD,
        &raw mut record as *mut *mut core::ffi::c_void,
    );
    if stat as core::ffi::c_uint != Ok_0 as core::ffi::c_int as core::ffi::c_uint {
        return stat;
    }
    (*record).Header.Type = EmfPlusRecordTypeDrawEllipse as core::ffi::c_int as WORD;
    (*record).Header.Flags = pen_id as WORD;
    if is_int_rect != 0 {
        (*record).Header.Flags =
            (((*record).Header.Flags as core::ffi::c_int) | 0x4000) as WORD;
        (*record).RectData.rect.X = (*rect).X as SHORT;
        (*record).RectData.rect.Y = (*rect).Y as SHORT;
        (*record).RectData.rect.Width = (*rect).Width as SHORT;
        (*record).RectData.rect.Height = (*rect).Height as SHORT;
    } else {
        memcpy(
            &raw mut (*record).RectData.rectF as *mut core::ffi::c_void,
            rect as *const core::ffi::c_void,
            core::mem::size_of::<GpRectF>() as size_t,
        );
    }
    METAFILE_WriteRecords(metafile);
    return Ok_0;
}
#[no_mangle]
pub unsafe extern "C" fn METAFILE_FillPath(
    metafile: *mut GpMetafile,
    brush: *mut GpBrush,
    path: *mut GpPath,
) -> GpStatus {
    let mut fill_path_record: *mut EmfPlusFillPath = core::ptr::null_mut();
    let mut brush_id: DWORD = (-(1 as i32)) as DWORD;
    let mut path_id: DWORD = 0;
    let mut inline_color: BOOL;
    let mut stat: GpStatus;

    if (*metafile).metafile_type as core::ffi::c_uint
        == MetafileTypeEmf as core::ffi::c_int as core::ffi::c_uint
    {
        FIXME!("stub!\n");
        return NotImplemented;
    }

    inline_color = ((*brush).bt as core::ffi::c_uint
        == BrushTypeSolidColor as core::ffi::c_int as core::ffi::c_uint) as core::ffi::c_int as BOOL;
    if inline_color == 0 {
        stat = METAFILE_AddBrushObject(metafile, brush, core::ptr::addr_of_mut!(brush_id));
        if stat as core::ffi::c_uint != Ok_0 as core::ffi::c_int as core::ffi::c_uint {
            return stat;
        }
    }

    stat = METAFILE_AddPathObject(metafile, path, core::ptr::addr_of_mut!(path_id));
    if stat as core::ffi::c_uint != Ok_0 as core::ffi::c_int as core::ffi::c_uint {
        return stat;
    }

    stat = METAFILE_AllocateRecord(
        metafile,
        EmfPlusRecordTypeFillPath,
        core::mem::size_of::<EmfPlusFillPath>() as DWORD,
        core::ptr::addr_of_mut!(fill_path_record) as *mut *mut core::ffi::c_void,
    );
    if stat as core::ffi::c_uint != Ok_0 as core::ffi::c_int as core::ffi::c_uint {
        return stat;
    }
    if inline_color != 0 {
        (*fill_path_record).Header.Flags = (0x8000 as DWORD | path_id) as WORD;
        (*fill_path_record).data.Color = (*(brush as *mut GpSolidFill)).color as EmfPlusARGB;
    } else {
        (*fill_path_record).Header.Flags = path_id as WORD;
        (*fill_path_record).data.BrushId = brush_id;
    }

    METAFILE_WriteRecords(metafile);
    return Ok_0;
}
#[no_mangle]
pub unsafe extern "C" fn METAFILE_FillEllipse(
    mut metafile: *mut GpMetafile,
    mut brush: *mut GpBrush,
    mut rect: *mut GpRectF,
) -> GpStatus {
    let mut is_int_rect: BOOL = 0;
    let mut inline_color: BOOL = 0;
    let mut record: *mut EmfPlusFillEllipse = core::ptr::null_mut::<EmfPlusFillEllipse>();
    let mut brush_id: DWORD = -(1 as ::core::ffi::c_int) as DWORD;
    let mut stat: GpStatus = Ok_0;
    if (*metafile).metafile_type as ::core::ffi::c_uint
        == MetafileTypeEmf as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        FIXME!("stub!\n");
        return NotImplemented;
    }
    inline_color = ((*brush).bt as ::core::ffi::c_uint
        == BrushTypeSolidColor as ::core::ffi::c_int as ::core::ffi::c_uint)
        as ::core::ffi::c_int as BOOL;
    if inline_color == 0 {
        stat = METAFILE_AddBrushObject(metafile, brush, core::ptr::addr_of_mut!(brush_id));
        if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            return stat;
        }
    }
    is_int_rect = is_integer_rect(rect);
    let record_size: usize = FIELD_OFFSET!(EmfPlusFillEllipse, RectData) as usize
        + (if is_int_rect != 0 {
            core::mem::size_of::<EmfPlusRect>() as usize
        } else {
            core::mem::size_of::<EmfPlusRectF>() as usize
        });
    stat = METAFILE_AllocateRecord(
        metafile,
        EmfPlusRecordTypeFillEllipse,
        record_size as DWORD,
        core::ptr::addr_of_mut!(record) as *mut *mut ::core::ffi::c_void,
    );
    if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        return stat;
    }
    if inline_color != 0 {
        (*record).Header.Flags = 0x8000 as WORD;
        (*record).BrushId = (*(brush as *mut GpSolidFill)).color as DWORD;
    } else {
        (*record).BrushId = brush_id;
    }
    if is_int_rect != 0 {
        (*record).Header.Flags = ((*record).Header.Flags as ::core::ffi::c_int
            | 0x4000 as ::core::ffi::c_int) as WORD;
        (*record).RectData.rect.X = (*rect).X as SHORT;
        (*record).RectData.rect.Y = (*rect).Y as SHORT;
        (*record).RectData.rect.Width = (*rect).Width as SHORT;
        (*record).RectData.rect.Height = (*rect).Height as SHORT;
    } else {
        memcpy(
            core::ptr::addr_of_mut!((*record).RectData.rectF) as *mut ::core::ffi::c_void,
            rect as *const ::core::ffi::c_void,
            core::mem::size_of::<GpRectF>() as size_t,
        );
    }
    METAFILE_WriteRecords(metafile);
    return Ok_0;
}
#[no_mangle]
pub unsafe extern "C" fn METAFILE_FillPie(
    metafile: *mut GpMetafile,
    brush: *mut GpBrush,
    rect: *const GpRectF,
    startAngle: REAL,
    sweepAngle: REAL,
) -> GpStatus {
    let mut is_int_rect: BOOL = 0;
    let mut inline_color: BOOL = 0;
    let mut record: *mut EmfPlusFillPie = core::ptr::null_mut::<EmfPlusFillPie>();
    let mut brush_id: DWORD = -1i32 as DWORD;
    let mut stat: GpStatus;

    if (*metafile).metafile_type == MetafileTypeEmf {
        WINE_FIXME!("stub!\n");
        return NotImplemented;
    }

    inline_color = ((*brush).bt == BrushTypeSolidColor) as i32 as BOOL;
    if inline_color == 0 {
        stat = METAFILE_AddBrushObject(metafile, brush, core::ptr::addr_of_mut!(brush_id));
        if stat != Ok_0 {
            return stat;
        }
    }

    is_int_rect = is_integer_rect(rect);

    stat = METAFILE_AllocateRecord(
        metafile,
        EmfPlusRecordTypeFillPie,
        (core::mem::offset_of!(EmfPlusFillPie, RectData) as usize).wrapping_add(
            if is_int_rect != 0 {
                core::mem::size_of::<EmfPlusRect>() as usize
            } else {
                core::mem::size_of::<EmfPlusRectF>() as usize
            },
        ) as DWORD,
        core::ptr::addr_of_mut!(record) as *mut *mut core::ffi::c_void,
    );
    if stat != Ok_0 {
        return stat;
    }

    if inline_color != 0 {
        (*record).Header.Flags = 0x8000 as WORD;
        (*record).BrushId = (*(brush as *mut GpSolidFill)).color as DWORD;
    } else {
        (*record).BrushId = brush_id;
    }

    (*record).StartAngle = startAngle as f32;
    (*record).SweepAngle = sweepAngle as f32;

    if is_int_rect != 0 {
        (*record).Header.Flags |= 0x4000 as WORD;
        (*record).RectData.rect.X = (*rect).X as SHORT;
        (*record).RectData.rect.Y = (*rect).Y as SHORT;
        (*record).RectData.rect.Width = (*rect).Width as SHORT;
        (*record).RectData.rect.Height = (*rect).Height as SHORT;
    } else {
        memcpy(
            core::ptr::addr_of_mut!((*record).RectData.rectF) as *mut core::ffi::c_void,
            rect as *const core::ffi::c_void,
            core::mem::size_of::<GpRectF>() as size_t,
        );
    }

    METAFILE_WriteRecords(metafile);
    return Ok_0;
}

unsafe extern "C" fn METAFILE_AddFontObject(
    mut metafile: *mut GpMetafile,
    mut font: *const GpFont,
    mut id: *mut DWORD,
) -> GpStatus {
    let mut object_record: *mut EmfPlusObject = core::ptr::null_mut::<EmfPlusObject>();
    let mut font_record: *mut EmfPlusFont = core::ptr::null_mut::<EmfPlusFont>();
    let mut stat: GpStatus = Ok_0;
    let mut fn_len: INT = 0;
    let mut style: INT = 0;

    *id = (-(1 as i32)) as DWORD;

    if (*metafile).metafile_type as u32 != MetafileTypeEmfPlusOnly as u32
        && (*metafile).metafile_type as u32 != MetafileTypeEmfPlusDual as u32
    {
        return Ok_0;
    }

    /* The following cast is ugly, but GdipGetFontStyle does treat
       its first parameter as const. */
    stat = GdipGetFontStyle(font as *mut GpFont, core::ptr::addr_of_mut!(style));
    if stat as u32 != Ok_0 as u32 {
        return stat;
    }

    fn_len = lstrlenW(
        core::ptr::addr_of!((*(*font).family).FamilyName) as LPCWSTR,
    ) as INT;
    stat = METAFILE_AllocateRecord(
        metafile,
        EmfPlusRecordTypeObject,
        (core::mem::offset_of!(EmfPlusObject, ObjectData.font.FamilyName) as DWORD)
            .wrapping_add(
                (((fn_len + 1) & !1) as usize
                    * core::mem::size_of::<WCHAR>()) as DWORD,
            ),
        core::ptr::addr_of_mut!(object_record) as *mut *mut core::ffi::c_void,
    );
    if stat as u32 != Ok_0 as u32 {
        return stat;
    }

    *id = METAFILE_AddObjectId(metafile);

    (*object_record).Header.Flags = (*id
        | ((ObjectTypeFont as u32) << 8) as DWORD)
        as WORD;

    font_record = core::ptr::addr_of_mut!((*object_record).ObjectData.font);
    (*font_record).Version = VERSION_MAGIC2 as DWORD;
    (*font_record).EmSize = (*font).emSize as f32;
    (*font_record).SizeUnit = (*font).unit as DWORD;
    (*font_record).FontStyleFlags = style as DWORD;
    (*font_record).Reserved = 0 as DWORD;
    (*font_record).Length = fn_len as DWORD;

    memcpy(
        core::ptr::addr_of_mut!((*font_record).FamilyName) as *mut WCHAR as *mut core::ffi::c_void,
        core::ptr::addr_of!((*(*font).family).FamilyName) as *mut WCHAR
            as *const core::ffi::c_void,
        (fn_len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    );

    return Ok_0;
}
#[no_mangle]
pub unsafe extern "C" fn METAFILE_DrawDriverString(
    mut metafile: *mut GpMetafile,
    mut text: *const UINT16,
    mut length: INT,
    mut font: *const GpFont,
    mut format: *const GpStringFormat,
    mut brush: *const GpBrush,
    mut positions: *const PointF,
    mut flags: INT,
    mut matrix: *const GpMatrix,
) -> GpStatus {
    let mut brush_id: DWORD = 0;
    let mut font_id: DWORD = 0;
    let mut alloc_size: DWORD = 0;
    let mut stat: GpStatus = Ok_0;
    let mut draw_string_record: *mut EmfPlusDrawDriverString = core::ptr::null_mut();
    let mut cursor: *mut BYTE = core::ptr::null_mut();
    let mut inline_color: BOOL = 0;
    let mut include_matrix: BOOL = FALSE;

    if length <= 0 {
        return InvalidParameter;
    }

    if (*metafile).metafile_type as u32 != MetafileTypeEmfPlusOnly as u32
        && (*metafile).metafile_type as u32 != MetafileTypeEmfPlusDual as u32
    {
        WINE_FIXME!("metafile type not supported: %i\n", (*metafile).metafile_type as ::core::ffi::c_uint);
        return NotImplemented;
    }

    stat = METAFILE_AddFontObject(metafile, font, core::ptr::addr_of_mut!(font_id));
    if stat as u32 != Ok_0 as u32 {
        return stat;
    }

    inline_color = ((*brush).bt as u32 == BrushTypeSolidColor as u32) as i32 as BOOL;
    if inline_color == 0 {
        stat = METAFILE_AddBrushObject(metafile, brush, core::ptr::addr_of_mut!(brush_id));
        if stat as u32 != Ok_0 as u32 {
            return stat;
        }
    }

    if !matrix.is_null() {
        let mut identity: BOOL = 0;

        stat = GdipIsMatrixIdentity(matrix, core::ptr::addr_of_mut!(identity));
        if stat as u32 != Ok_0 as u32 {
            return stat;
        }

        include_matrix = (identity == 0) as i32 as BOOL;
    }

    alloc_size = (FIELD_OFFSET!(EmfPlusDrawDriverString, VariableData) as usize).wrapping_add(
        (length as usize).wrapping_mul(
            (core::mem::size_of::<UINT16>()).wrapping_add(core::mem::size_of::<PointF>()),
        ),
    ) as DWORD;

    if include_matrix != 0 {
        alloc_size = alloc_size.wrapping_add(core::mem::size_of::<GpMatrix>() as DWORD);
    }

    /* Pad record to DWORD alignment. */
    alloc_size = alloc_size.wrapping_add(3 as DWORD)
        & !(3 as DWORD);

    stat = METAFILE_AllocateRecord(
        metafile,
        EmfPlusRecordTypeDrawDriverString,
        alloc_size,
        core::ptr::addr_of_mut!(draw_string_record) as *mut *mut ::core::ffi::c_void,
    );
    if stat as u32 != Ok_0 as u32 {
        return stat;
    }

    (*draw_string_record).Header.Flags = font_id as WORD;
    (*draw_string_record).DriverStringOptionsFlags = flags as DWORD;
    (*draw_string_record).MatrixPresent = include_matrix as DWORD;
    (*draw_string_record).GlyphCount = length as DWORD;

    if inline_color != 0 {
        (*draw_string_record).Header.Flags =
            ((*draw_string_record).Header.Flags as i32 | 0x8000 as i32) as WORD;
        (*draw_string_record).brush.Color = (*(brush as *mut GpSolidFill)).color;
    } else {
        (*draw_string_record).brush.BrushId = brush_id;
    }

    cursor = (core::ptr::addr_of_mut!((*draw_string_record).VariableData) as *mut BYTE)
        .offset(0 as isize) as *mut BYTE;
    memcpy(
        cursor as *mut ::core::ffi::c_void,
        text as *const ::core::ffi::c_void,
        (length as usize).wrapping_mul(core::mem::size_of::<UINT16>()),
    );
    cursor = cursor.offset((length as usize).wrapping_mul(core::mem::size_of::<UINT16>()) as isize);

    if (flags as i32 & DriverStringOptionsRealizedAdvance as i32) != 0 {
        static mut fixme_written: BOOL = FALSE;

        if fixme_written == 0 {
            fixme_written = TRUE as BOOL;
            WINE_FIXME!("serializing RealizedAdvance flag and single GlyphPos with padding\n");
        }
        *(cursor as *mut PointF) = *positions;
    } else {
        memcpy(
            cursor as *mut ::core::ffi::c_void,
            positions as *const ::core::ffi::c_void,
            (length as usize).wrapping_mul(core::mem::size_of::<PointF>()),
        );
    }

    if include_matrix != 0 {
        cursor = cursor.offset((length as usize).wrapping_mul(core::mem::size_of::<PointF>()) as isize);
        memcpy(
            cursor as *mut ::core::ffi::c_void,
            matrix as *const ::core::ffi::c_void,
            core::mem::size_of::<GpMatrix>(),
        );
    }

    METAFILE_WriteRecords(metafile);

    return Ok_0;
}
#[no_mangle]
pub unsafe extern "C" fn METAFILE_FillRegion(
    mut metafile: *mut GpMetafile,
    mut brush: *mut GpBrush,
    mut region: *mut GpRegion,
) -> GpStatus {
    let mut stat: GpStatus = Ok_0;
    let mut brush_id: DWORD = 0;
    let mut region_id: DWORD = 0;
    let mut fill_region_record: *mut EmfPlusFillRegion =
        ::core::ptr::null_mut::<EmfPlusFillRegion>();
    let mut inline_color: BOOL = 0;
    if (*metafile).metafile_type as ::core::ffi::c_uint
        != MetafileTypeEmfPlusOnly as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*metafile).metafile_type as ::core::ffi::c_uint
            != MetafileTypeEmfPlusDual as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        WINE_FIXME!("metafile type not supported: %i\n", (*metafile).metafile_type as ::core::ffi::c_uint);
        return NotImplemented;
    }
    inline_color = ((*brush).bt as ::core::ffi::c_uint
        == BrushTypeSolidColor as ::core::ffi::c_int as ::core::ffi::c_uint)
        as ::core::ffi::c_int as BOOL;
    if inline_color == 0 {
        stat = METAFILE_AddBrushObject(metafile, brush, &raw mut brush_id);
        if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            return stat;
        }
    }
    stat = METAFILE_AddRegionObject(metafile, region, &raw mut region_id);
    if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        return stat;
    }
    stat = METAFILE_AllocateRecord(
        metafile,
        EmfPlusRecordTypeFillRegion,
        ::core::mem::size_of::<EmfPlusFillRegion>() as DWORD,
        &raw mut fill_region_record as *mut *mut ::core::ffi::c_void,
    );
    if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        return stat;
    }
    (*fill_region_record).Header.Flags = region_id as WORD;
    if inline_color != 0 {
        (*fill_region_record).Header.Flags = ((*fill_region_record).Header.Flags
            as ::core::ffi::c_int
            | 0x8000 as ::core::ffi::c_int) as WORD;
        (*fill_region_record).data.Color = (*(brush as *mut GpSolidFill)).color as EmfPlusARGB;
    } else {
        (*fill_region_record).data.BrushId = brush_id;
    }
    METAFILE_WriteRecords(metafile);
    return Ok_0;
}
#[no_mangle]
pub unsafe extern "C" fn METAFILE_DrawRectangles(
    metafile: *mut GpMetafile,
    pen: *mut GpPen,
    rects: *const GpRectF,
    count: INT,
) -> GpStatus {
    let mut record: *mut EmfPlusDrawRects = core::ptr::null_mut();
    let mut stat: GpStatus;
    let mut integer_rects: BOOL = TRUE;
    let mut pen_id: DWORD = 0;
    let mut i: INT;

    if (*metafile).metafile_type == MetafileTypeEmf {
        return NotImplemented;
    }

    stat = METAFILE_AddPenObject(metafile, pen, core::ptr::addr_of_mut!(pen_id));
    if stat != Ok_0 {
        return stat;
    }

    i = 0;
    while i < count {
        if is_integer_rect(rects.offset(i as isize)) == 0 {
            integer_rects = FALSE;
            break;
        } else {
            i += 1;
        }
    }

    stat = METAFILE_AllocateRecord(
        metafile,
        EmfPlusRecordTypeDrawRects,
        (FIELD_OFFSET!(EmfPlusDrawRects, RectData) as usize).wrapping_add(
            (count as usize).wrapping_mul(if integer_rects != 0 {
                core::mem::size_of::<[EmfPlusRect; 1]>()
            } else {
                core::mem::size_of::<[EmfPlusRectF; 1]>()
            }),
        ) as DWORD,
        core::ptr::addr_of_mut!(record) as *mut *mut core::ffi::c_void,
    );
    if stat != Ok_0 {
        return stat;
    }

    (*record).Header.Flags = pen_id as WORD;
    if integer_rects != 0 {
        (*record).Header.Flags |= 0x4000 as WORD;
    }
    (*record).Count = count as DWORD;

    if integer_rects != 0 {
        i = 0;
        while i < count {
            (*core::ptr::addr_of_mut!((*record).RectData.rect[0]).add(i as usize)).X = (*rects.offset(i as isize)).X as SHORT;
            (*core::ptr::addr_of_mut!((*record).RectData.rect[0]).add(i as usize)).Y = (*rects.offset(i as isize)).Y as SHORT;
            (*core::ptr::addr_of_mut!((*record).RectData.rect[0]).add(i as usize)).Width = (*rects.offset(i as isize)).Width as SHORT;
            (*core::ptr::addr_of_mut!((*record).RectData.rect[0]).add(i as usize)).Height = (*rects.offset(i as isize)).Height as SHORT;
            i += 1;
        }
    } else {
        memcpy(
            core::ptr::addr_of_mut!((*record).RectData.rectF) as *mut core::ffi::c_void,
            rects as *const core::ffi::c_void,
            core::mem::size_of::<GpRectF>().wrapping_mul(count as usize),
        );
    }

    METAFILE_WriteRecords(metafile);

    return Ok_0;
}
#[no_mangle]
pub unsafe extern "C" fn METAFILE_DrawArc(
    mut metafile: *mut GpMetafile,
    mut pen: *mut GpPen,
    mut rect: *const GpRectF,
    mut startAngle: REAL,
    mut sweepAngle: REAL,
) -> GpStatus {
    let mut record: *mut EmfPlusDrawArc = core::ptr::null_mut::<EmfPlusDrawArc>();
    let mut stat: GpStatus = Ok_0;
    let mut integer_rect: BOOL = 0;
    let mut pen_id: DWORD = 0;

    if (*metafile).metafile_type as ::core::ffi::c_uint
        == MetafileTypeEmf as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        FIXME!("stub!\n");
        return NotImplemented;
    }

    stat = METAFILE_AddPenObject(metafile, pen, &raw mut pen_id);
    if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        return stat;
    }

    integer_rect = is_integer_rect(rect);

    stat = METAFILE_AllocateRecord(
        metafile,
        EmfPlusRecordTypeDrawArc,
        (FIELD_OFFSET!(EmfPlusDrawArc, RectData) as usize).wrapping_add(
            (if integer_rect != 0 {
                core::mem::size_of::<EmfPlusRect>() as usize
            } else {
                core::mem::size_of::<EmfPlusRectF>() as usize
            }),
        ) as DWORD,
        &raw mut record as *mut *mut ::core::ffi::c_void,
    );
    if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        return stat;
    }

    (*record).Header.Flags = pen_id as WORD;
    if integer_rect != 0 {
        (*record).Header.Flags =
            ((*record).Header.Flags as ::core::ffi::c_int | 0x4000 as ::core::ffi::c_int) as WORD;
    }
    (*record).StartAngle = startAngle as ::core::ffi::c_float;
    (*record).SweepAngle = sweepAngle as ::core::ffi::c_float;

    if integer_rect != 0 {
        (*record).RectData.rect.X = (*rect).X as SHORT;
        (*record).RectData.rect.Y = (*rect).Y as SHORT;
        (*record).RectData.rect.Width = (*rect).Width as SHORT;
        (*record).RectData.rect.Height = (*rect).Height as SHORT;
    } else {
        memcpy(
            &raw mut (*record).RectData.rectF as *mut ::core::ffi::c_void,
            rect as *const ::core::ffi::c_void,
            core::mem::size_of::<GpRectF>() as size_t,
        );
    }

    METAFILE_WriteRecords(metafile);

    return Ok_0;
}
#[no_mangle]
pub unsafe extern "C" fn METAFILE_OffsetClip(metafile: *mut GpMetafile, dx: REAL, dy: REAL) -> GpStatus {
    let mut record: *mut EmfPlusOffsetClip = core::ptr::null_mut();
    let mut stat: GpStatus;

    if (*metafile).metafile_type == MetafileTypeEmf {
        return NotImplemented;
    }

    stat = METAFILE_AllocateRecord(
        metafile,
        EmfPlusRecordTypeOffsetClip,
        core::mem::size_of::<EmfPlusOffsetClip>() as DWORD,
        &raw mut record as *mut *mut core::ffi::c_void,
    );
    if stat != Ok_0 {
        return stat;
    }

    (*record).dx = dx;
    (*record).dy = dy;

    METAFILE_WriteRecords(metafile);

    return Ok_0;
}
#[no_mangle]
pub unsafe extern "C" fn METAFILE_ResetClip(mut metafile: *mut GpMetafile) -> GpStatus {
    let mut record: *mut EmfPlusRecordHeader = ::core::ptr::null_mut::<EmfPlusRecordHeader>();
    let mut stat: GpStatus = Ok_0;
    if (*metafile).metafile_type as ::core::ffi::c_uint
        == MetafileTypeEmf as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        FIXME!("stub!\n");
        return NotImplemented;
    }
    stat = METAFILE_AllocateRecord(
        metafile,
        EmfPlusRecordTypeResetClip,
        ::core::mem::size_of::<EmfPlusRecordHeader>() as DWORD,
        core::ptr::addr_of_mut!(record) as *mut *mut ::core::ffi::c_void,
    );
    if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        return stat;
    }
    METAFILE_WriteRecords(metafile);
    return Ok_0;
}
#[no_mangle]
pub unsafe extern "C" fn METAFILE_SetClipPath(
    mut metafile: *mut GpMetafile,
    mut path: *mut GpPath,
    mut mode: CombineMode,
) -> GpStatus {
    let mut record: *mut EmfPlusRecordHeader = core::ptr::null_mut();
    let mut path_id: DWORD = 0;
    let mut stat: GpStatus = Ok_0;

    if (*metafile).metafile_type as core::ffi::c_uint
        == MetafileTypeEmf as core::ffi::c_int as core::ffi::c_uint
    {
        WINE_FIXME!("stub!\n");
        return NotImplemented;
    }

    stat = METAFILE_AddPathObject(metafile, path, core::ptr::addr_of_mut!(path_id));
    if stat as core::ffi::c_uint != Ok_0 as core::ffi::c_int as core::ffi::c_uint {
        return stat;
    }

    stat = METAFILE_AllocateRecord(
        metafile,
        EmfPlusRecordTypeSetClipPath,
        core::mem::size_of::<EmfPlusRecordHeader>() as DWORD,
        core::ptr::addr_of_mut!(record) as *mut *mut core::ffi::c_void,
    );
    if stat as core::ffi::c_uint != Ok_0 as core::ffi::c_int as core::ffi::c_uint {
        return stat;
    }

    (*record).Flags = (((mode as DWORD & 0xf) << 8) | path_id) as WORD;

    METAFILE_WriteRecords(metafile);

    return Ok_0;
}
#[no_mangle]
pub unsafe extern "C" fn METAFILE_SetRenderingOrigin(metafile: *mut GpMetafile, x: INT, y: INT) -> GpStatus {
    let mut record: *mut EmfPlusSetRenderingOrigin = core::ptr::null_mut();
    let mut stat: GpStatus;

    if (*metafile).metafile_type == MetafileTypeEmf {
        WINE_FIXME!("stub!\n");
        return NotImplemented;
    }

    stat = METAFILE_AllocateRecord(
        metafile,
        EmfPlusRecordTypeSetRenderingOrigin,
        core::mem::size_of::<EmfPlusSetRenderingOrigin>() as DWORD,
        core::ptr::addr_of_mut!(record) as *mut *mut core::ffi::c_void,
    );
    if stat != Ok_0 {
        return stat;
    }

    (*record).x = x;
    (*record).y = y;

    METAFILE_WriteRecords(metafile);

    return Ok_0;
}
