use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut default_uia_properties: [uia_prop_info; 175] = unsafe {
    [
        uia_prop_info {
            guid: &raw const AutomationId_Property_GUID,
            prop_id: (UIA_AutomationIdPropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_String as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const FrameworkId_Property_GUID,
            prop_id: (UIA_FrameworkIdPropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_String as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const IsTransformPatternAvailable_Property_GUID,
            prop_id: (UIA_IsTransformPatternAvailablePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const IsScrollItemPatternAvailable_Property_GUID,
            prop_id: (UIA_IsScrollItemPatternAvailablePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const IsExpandCollapsePatternAvailable_Property_GUID,
            prop_id: (UIA_IsExpandCollapsePatternAvailablePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const CenterPoint_Property_GUID,
            prop_id: (UIA_CenterPointPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const IsTableItemPatternAvailable_Property_GUID,
            prop_id: (UIA_IsTableItemPatternAvailablePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Scroll_HorizontalScrollPercent_Property_GUID,
            prop_id: (UIA_ScrollHorizontalScrollPercentPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const AccessKey_Property_GUID,
            prop_id: (UIA_AccessKeyPropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_String as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const RangeValue_Maximum_Property_GUID,
            prop_id: (UIA_RangeValueMaximumPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const ClassName_Property_GUID,
            prop_id: (UIA_ClassNamePropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_String as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Transform2_ZoomMinimum_Property_GUID,
            prop_id: (UIA_Transform2ZoomMinimumPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const LegacyIAccessible_Description_Property_GUID,
            prop_id: (UIA_LegacyIAccessibleDescriptionPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Transform2_ZoomLevel_Property_GUID,
            prop_id: (UIA_Transform2ZoomLevelPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Name_Property_GUID,
            prop_id: (UIA_NamePropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_String as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const GridItem_RowSpan_Property_GUID,
            prop_id: (UIA_GridItemRowSpanPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Size_Property_GUID,
            prop_id: (UIA_SizePropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_DoubleArray as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const IsTextPattern2Available_Property_GUID,
            prop_id: (UIA_IsTextPattern2AvailablePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Styles_FillPatternStyle_Property_GUID,
            prop_id: (UIA_StylesFillPatternStylePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const FlowsTo_Property_GUID,
            prop_id: (UIA_FlowsToPropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_ElementArray as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const ItemStatus_Property_GUID,
            prop_id: (UIA_ItemStatusPropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_String as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Scroll_VerticalViewSize_Property_GUID,
            prop_id: (UIA_ScrollVerticalViewSizePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Selection_IsSelectionRequired_Property_GUID,
            prop_id: (UIA_SelectionIsSelectionRequiredPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const IsGridItemPatternAvailable_Property_GUID,
            prop_id: (UIA_IsGridItemPatternAvailablePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Window_CanMinimize_Property_GUID,
            prop_id: (UIA_WindowCanMinimizePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const RangeValue_LargeChange_Property_GUID,
            prop_id: (UIA_RangeValueLargeChangePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Selection2_CurrentSelectedItem_Property_GUID,
            prop_id: (UIA_Selection2CurrentSelectedItemPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Culture_Property_GUID,
            prop_id: (UIA_CulturePropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_Int as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const LegacyIAccessible_DefaultAction_Property_GUID,
            prop_id: (UIA_LegacyIAccessibleDefaultActionPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Level_Property_GUID,
            prop_id: (UIA_LevelPropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_Int as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const IsKeyboardFocusable_Property_GUID,
            prop_id: (UIA_IsKeyboardFocusablePropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_Bool as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const GridItem_Row_Property_GUID,
            prop_id: (UIA_GridItemRowPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const IsSpreadsheetItemPatternAvailable_Property_GUID,
            prop_id: (UIA_IsSpreadsheetItemPatternAvailablePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Table_ColumnHeaders_Property_GUID,
            prop_id: (UIA_TableColumnHeadersPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Drag_GrabbedItems_Property_GUID,
            prop_id: (UIA_DragGrabbedItemsPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Annotation_Target_Property_GUID,
            prop_id: (UIA_AnnotationTargetPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const IsSelectionItemPatternAvailable_Property_GUID,
            prop_id: (UIA_IsSelectionItemPatternAvailablePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const IsDropTargetPatternAvailable_Property_GUID,
            prop_id: (UIA_IsDropTargetPatternAvailablePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Dock_DockPosition_Property_GUID,
            prop_id: (UIA_DockDockPositionPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Styles_StyleId_Property_GUID,
            prop_id: (UIA_StylesStyleIdPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Value_IsReadOnly_Property_GUID,
            prop_id: (UIA_ValueIsReadOnlyPropertyId as i32),
            prop_type: PROP_TYPE_PATTERN_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_Bool as ::core::ffi::c_int,
            pattern_id: (UIA_ValuePatternId as i32),
        },
        uia_prop_info {
            guid: &raw const IsSpreadsheetPatternAvailable_Property_GUID,
            prop_id: (UIA_IsSpreadsheetPatternAvailablePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Styles_StyleName_Property_GUID,
            prop_id: (UIA_StylesStyleNamePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const IsAnnotationPatternAvailable_Property_GUID,
            prop_id: (UIA_IsAnnotationPatternAvailablePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const SpreadsheetItem_AnnotationObjects_Property_GUID,
            prop_id: (UIA_SpreadsheetItemAnnotationObjectsPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const IsInvokePatternAvailable_Property_GUID,
            prop_id: (UIA_IsInvokePatternAvailablePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const HasKeyboardFocus_Property_GUID,
            prop_id: (UIA_HasKeyboardFocusPropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_Bool as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const ClickablePoint_Property_GUID,
            prop_id: (UIA_ClickablePointPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const NewNativeWindowHandle_Property_GUID,
            prop_id: (UIA_NativeWindowHandlePropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_Int as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const SizeOfSet_Property_GUID,
            prop_id: (UIA_SizeOfSetPropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_Int as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const LegacyIAccessible_Name_Property_GUID,
            prop_id: (UIA_LegacyIAccessibleNamePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Window_CanMaximize_Property_GUID,
            prop_id: (UIA_WindowCanMaximizePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Scroll_HorizontallyScrollable_Property_GUID,
            prop_id: (UIA_ScrollHorizontallyScrollablePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const ExpandCollapse_ExpandCollapseState_Property_GUID,
            prop_id: (UIA_ExpandCollapseExpandCollapseStatePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Transform_CanRotate_Property_GUID,
            prop_id: (UIA_TransformCanRotatePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const IsRangeValuePatternAvailable_Property_GUID,
            prop_id: (UIA_IsRangeValuePatternAvailablePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const IsScrollPatternAvailable_Property_GUID,
            prop_id: (UIA_IsScrollPatternAvailablePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const IsTransformPattern2Available_Property_GUID,
            prop_id: (UIA_IsTransformPattern2AvailablePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const LabeledBy_Property_GUID,
            prop_id: (UIA_LabeledByPropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_Element as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const ItemType_Property_GUID,
            prop_id: (UIA_ItemTypePropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_String as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Transform_CanMove_Property_GUID,
            prop_id: (UIA_TransformCanMovePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const LocalizedControlType_Property_GUID,
            prop_id: (UIA_LocalizedControlTypePropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_String as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Annotation_AnnotationTypeId_Property_GUID,
            prop_id: (UIA_AnnotationAnnotationTypeIdPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const FlowsFrom_Property_GUID,
            prop_id: (UIA_FlowsFromPropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_ElementArray as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const OptimizeForVisualContent_Property_GUID,
            prop_id: (UIA_OptimizeForVisualContentPropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_Bool as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const IsVirtualizedItemPatternAvailable_Property_GUID,
            prop_id: (UIA_IsVirtualizedItemPatternAvailablePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const GridItem_Parent_Property_GUID,
            prop_id: (UIA_GridItemContainingGridPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const LegacyIAccessible_Help_Property_GUID,
            prop_id: (UIA_LegacyIAccessibleHelpPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Toggle_ToggleState_Property_GUID,
            prop_id: (UIA_ToggleToggleStatePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const IsTogglePatternAvailable_Property_GUID,
            prop_id: (UIA_IsTogglePatternAvailablePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const LegacyIAccessible_State_Property_GUID,
            prop_id: (UIA_LegacyIAccessibleStatePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const PositionInSet_Property_GUID,
            prop_id: (UIA_PositionInSetPropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_Int as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const RangeValue_IsReadOnly_Property_GUID,
            prop_id: (UIA_RangeValueIsReadOnlyPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Drag_DropEffects_Property_GUID,
            prop_id: (UIA_DragDropEffectsPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const RangeValue_SmallChange_Property_GUID,
            prop_id: (UIA_RangeValueSmallChangePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const IsTextEditPatternAvailable_Property_GUID,
            prop_id: (UIA_IsTextEditPatternAvailablePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const GridItem_Column_Property_GUID,
            prop_id: (UIA_GridItemColumnPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const LegacyIAccessible_ChildId_Property_GUID,
            prop_id: (UIA_LegacyIAccessibleChildIdPropertyId as i32),
            prop_type: PROP_TYPE_PATTERN_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_Int as ::core::ffi::c_int,
            pattern_id: (UIA_LegacyIAccessiblePatternId as i32),
        },
        uia_prop_info {
            guid: &raw const Annotation_DateTime_Property_GUID,
            prop_id: (UIA_AnnotationDateTimePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const IsTablePatternAvailable_Property_GUID,
            prop_id: (UIA_IsTablePatternAvailablePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const SelectionItem_IsSelected_Property_GUID,
            prop_id: (UIA_SelectionItemIsSelectedPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Window_WindowVisualState_Property_GUID,
            prop_id: (UIA_WindowWindowVisualStatePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const IsOffscreen_Property_GUID,
            prop_id: (UIA_IsOffscreenPropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_Bool as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Annotation_Author_Property_GUID,
            prop_id: (UIA_AnnotationAuthorPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Orientation_Property_GUID,
            prop_id: (UIA_OrientationPropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_Int as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Value_Value_Property_GUID,
            prop_id: (UIA_ValueValuePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const VisualEffects_Property_GUID,
            prop_id: (UIA_VisualEffectsPropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_Int as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Selection2_FirstSelectedItem_Property_GUID,
            prop_id: (UIA_Selection2FirstSelectedItemPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const IsGridPatternAvailable_Property_GUID,
            prop_id: (UIA_IsGridPatternAvailablePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const SelectionItem_SelectionContainer_Property_GUID,
            prop_id: (UIA_SelectionItemSelectionContainerPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const HeadingLevel_Property_GUID,
            prop_id: (UIA_HeadingLevelPropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_Int as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const DropTarget_DropTargetEffect_Property_GUID,
            prop_id: (UIA_DropTargetDropTargetEffectPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Grid_ColumnCount_Property_GUID,
            prop_id: (UIA_GridColumnCountPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const AnnotationTypes_Property_GUID,
            prop_id: (UIA_AnnotationTypesPropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_IntArray as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const IsPeripheral_Property_GUID,
            prop_id: (UIA_IsPeripheralPropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_Bool as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Transform2_ZoomMaximum_Property_GUID,
            prop_id: (UIA_Transform2ZoomMaximumPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Drag_DropEffect_Property_GUID,
            prop_id: (UIA_DragDropEffectPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const MultipleView_CurrentView_Property_GUID,
            prop_id: (UIA_MultipleViewCurrentViewPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Styles_FillColor_Property_GUID,
            prop_id: (UIA_StylesFillColorPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Rotation_Property_GUID,
            prop_id: (UIA_RotationPropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_Double as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const SpreadsheetItem_Formula_Property_GUID,
            prop_id: (UIA_SpreadsheetItemFormulaPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const IsEnabled_Property_GUID,
            prop_id: (UIA_IsEnabledPropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_Bool as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const LocalizedLandmarkType_Property_GUID,
            prop_id: (UIA_LocalizedLandmarkTypePropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_String as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const IsDataValidForForm_Property_GUID,
            prop_id: (UIA_IsDataValidForFormPropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_Bool as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const IsControlElement_Property_GUID,
            prop_id: (UIA_IsControlElementPropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_Bool as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const HelpText_Property_GUID,
            prop_id: (UIA_HelpTextPropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_String as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Table_RowHeaders_Property_GUID,
            prop_id: (UIA_TableRowHeadersPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const ControllerFor_Property_GUID,
            prop_id: (UIA_ControllerForPropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_ElementArray as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const ProviderDescription_Property_GUID,
            prop_id: (UIA_ProviderDescriptionPropertyId as i32),
            prop_type: PROP_TYPE_SPECIAL as ::core::ffi::c_int,
            type_: UIAutomationType_String as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const AriaProperties_Property_GUID,
            prop_id: (UIA_AriaPropertiesPropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_String as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const LiveSetting_Property_GUID,
            prop_id: (UIA_LiveSettingPropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_Int as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Selection2_LastSelectedItem_Property_GUID,
            prop_id: (UIA_Selection2LastSelectedItemPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Transform2_CanZoom_Property_GUID,
            prop_id: (UIA_Transform2CanZoomPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Window_IsModal_Property_GUID,
            prop_id: (UIA_WindowIsModalPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Annotation_AnnotationTypeName_Property_GUID,
            prop_id: (UIA_AnnotationAnnotationTypeNamePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const AriaRole_Property_GUID,
            prop_id: (UIA_AriaRolePropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_String as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Scroll_VerticallyScrollable_Property_GUID,
            prop_id: (UIA_ScrollVerticallyScrollablePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const RangeValue_Value_Property_GUID,
            prop_id: (UIA_RangeValueValuePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const ProcessId_Property_GUID,
            prop_id: (UIA_ProcessIdPropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_Int as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Scroll_VerticalScrollPercent_Property_GUID,
            prop_id: (UIA_ScrollVerticalScrollPercentPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const IsObjectModelPatternAvailable_Property_GUID,
            prop_id: (UIA_IsObjectModelPatternAvailablePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const IsDialog_Property_GUID,
            prop_id: (UIA_IsDialogPropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_Bool as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const IsTextPatternAvailable_Property_GUID,
            prop_id: (UIA_IsTextPatternAvailablePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const LegacyIAccessible_Role_Property_GUID,
            prop_id: (UIA_LegacyIAccessibleRolePropertyId as i32),
            prop_type: PROP_TYPE_PATTERN_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_Int as ::core::ffi::c_int,
            pattern_id: (UIA_LegacyIAccessiblePatternId as i32),
        },
        uia_prop_info {
            guid: &raw const Selection2_ItemCount_Property_GUID,
            prop_id: (UIA_Selection2ItemCountPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const TableItem_RowHeaderItems_Property_GUID,
            prop_id: (UIA_TableItemRowHeaderItemsPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Styles_ExtendedProperties_Property_GUID,
            prop_id: (UIA_StylesExtendedPropertiesPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Selection_Selection_Property_GUID,
            prop_id: (UIA_SelectionSelectionPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const TableItem_ColumnHeaderItems_Property_GUID,
            prop_id: (UIA_TableItemColumnHeaderItemsPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Window_WindowInteractionState_Property_GUID,
            prop_id: (UIA_WindowWindowInteractionStatePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Selection_CanSelectMultiple_Property_GUID,
            prop_id: (UIA_SelectionCanSelectMultiplePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Transform_CanResize_Property_GUID,
            prop_id: (UIA_TransformCanResizePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const IsValuePatternAvailable_Property_GUID,
            prop_id: (UIA_IsValuePatternAvailablePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const IsItemContainerPatternAvailable_Property_GUID,
            prop_id: (UIA_IsItemContainerPatternAvailablePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const IsContentElement_Property_GUID,
            prop_id: (UIA_IsContentElementPropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_Bool as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const LegacyIAccessible_KeyboardShortcut_Property_GUID,
            prop_id: (UIA_LegacyIAccessibleKeyboardShortcutPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const IsPassword_Property_GUID,
            prop_id: (UIA_IsPasswordPropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_Bool as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const IsWindowPatternAvailable_Property_GUID,
            prop_id: (UIA_IsWindowPatternAvailablePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const RangeValue_Minimum_Property_GUID,
            prop_id: (UIA_RangeValueMinimumPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const BoundingRectangle_Property_GUID,
            prop_id: (UIA_BoundingRectanglePropertyId as i32),
            prop_type: PROP_TYPE_SPECIAL as ::core::ffi::c_int,
            type_: UIAutomationType_Rect as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const LegacyIAccessible_Value_Property_GUID,
            prop_id: (UIA_LegacyIAccessibleValuePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const IsDragPatternAvailable_Property_GUID,
            prop_id: (UIA_IsDragPatternAvailablePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const DescribedBy_Property_GUID,
            prop_id: (UIA_DescribedByPropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_ElementArray as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const IsSelectionPatternAvailable_Property_GUID,
            prop_id: (UIA_IsSelectionPatternAvailablePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Grid_RowCount_Property_GUID,
            prop_id: (UIA_GridRowCountPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const OutlineColor_Property_GUID,
            prop_id: (UIA_OutlineColorPropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_IntArray as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Table_RowOrColumnMajor_Property_GUID,
            prop_id: (UIA_TableRowOrColumnMajorPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const IsDockPatternAvailable_Property_GUID,
            prop_id: (UIA_IsDockPatternAvailablePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const IsSynchronizedInputPatternAvailable_Property_GUID,
            prop_id: (UIA_IsSynchronizedInputPatternAvailablePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const OutlineThickness_Property_GUID,
            prop_id: (UIA_OutlineThicknessPropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_DoubleArray as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const IsLegacyIAccessiblePatternAvailable_Property_GUID,
            prop_id: (UIA_IsLegacyIAccessiblePatternAvailablePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const AnnotationObjects_Property_GUID,
            prop_id: (UIA_AnnotationObjectsPropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_ElementArray as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const IsRequiredForForm_Property_GUID,
            prop_id: (UIA_IsRequiredForFormPropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_Bool as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const SpreadsheetItem_AnnotationTypes_Property_GUID,
            prop_id: (UIA_SpreadsheetItemAnnotationTypesPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const FillColor_Property_GUID,
            prop_id: (UIA_FillColorPropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_Int as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const IsStylesPatternAvailable_Property_GUID,
            prop_id: (UIA_IsStylesPatternAvailablePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Window_IsTopmost_Property_GUID,
            prop_id: (UIA_WindowIsTopmostPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const IsCustomNavigationPatternAvailable_Property_GUID,
            prop_id: (UIA_IsCustomNavigationPatternAvailablePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Scroll_HorizontalViewSize_Property_GUID,
            prop_id: (UIA_ScrollHorizontalViewSizePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const AcceleratorKey_Property_GUID,
            prop_id: (UIA_AcceleratorKeyPropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_String as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const IsTextChildPatternAvailable_Property_GUID,
            prop_id: (UIA_IsTextChildPatternAvailablePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const LegacyIAccessible_Selection_Property_GUID,
            prop_id: (UIA_LegacyIAccessibleSelectionPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const FillType_Property_GUID,
            prop_id: (UIA_FillTypePropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_Int as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const ControlType_Property_GUID,
            prop_id: (UIA_ControlTypePropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_Int as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const IsMultipleViewPatternAvailable_Property_GUID,
            prop_id: (UIA_IsMultipleViewPatternAvailablePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const DropTarget_DropTargetEffects_Property_GUID,
            prop_id: (UIA_DropTargetDropTargetEffectsPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const LandmarkType_Property_GUID,
            prop_id: (UIA_LandmarkTypePropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_Int as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Drag_IsGrabbed_Property_GUID,
            prop_id: (UIA_DragIsGrabbedPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const GridItem_ColumnSpan_Property_GUID,
            prop_id: (UIA_GridItemColumnSpanPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Styles_Shape_Property_GUID,
            prop_id: (UIA_StylesShapePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const RuntimeId_Property_GUID,
            prop_id: (UIA_RuntimeIdPropertyId as i32),
            prop_type: PROP_TYPE_SPECIAL as ::core::ffi::c_int,
            type_: UIAutomationType_IntArray as ::core::ffi::c_int,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const IsSelectionPattern2Available_Property_GUID,
            prop_id: (UIA_IsSelectionPattern2AvailablePropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const MultipleView_SupportedViews_Property_GUID,
            prop_id: (UIA_MultipleViewSupportedViewsPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const Styles_FillPatternColor_Property_GUID,
            prop_id: (UIA_StylesFillPatternColorPropertyId as i32),
            prop_type: 0,
            type_: 0,
            pattern_id: 0,
        },
        uia_prop_info {
            guid: &raw const FullDescription_Property_GUID,
            prop_id: (UIA_FullDescriptionPropertyId as i32),
            prop_type: PROP_TYPE_ELEM_PROP as ::core::ffi::c_int,
            type_: UIAutomationType_String as ::core::ffi::c_int,
            pattern_id: 0,
        },
    ]
};

static mut prop_id_idx: [::core::ffi::c_int; 175] = [
    0xaa as ::core::ffi::c_int,
    0x8b as ::core::ffi::c_int,
    0x76 as ::core::ffi::c_int,
    0xa3 as ::core::ffi::c_int,
    0x3d as ::core::ffi::c_int,
    0xe as ::core::ffi::c_int,
    0x9f as ::core::ffi::c_int,
    0x8 as ::core::ffi::c_int,
    0x2e as ::core::ffi::c_int,
    0x1e as ::core::ffi::c_int,
    0x65 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0xa as ::core::ffi::c_int,
    0x69 as ::core::ffi::c_int,
    0x2f as ::core::ffi::c_int,
    0x1b as ::core::ffi::c_int,
    0x68 as ::core::ffi::c_int,
    0x86 as ::core::ffi::c_int,
    0x3a as ::core::ffi::c_int,
    0x88 as ::core::ffi::c_int,
    0x30 as ::core::ffi::c_int,
    0x3b as ::core::ffi::c_int,
    0x52 as ::core::ffi::c_int,
    0x54 as ::core::ffi::c_int,
    0x1 as ::core::ffi::c_int,
    0x98 as ::core::ffi::c_int,
    0x14 as ::core::ffi::c_int,
    0x93 as ::core::ffi::c_int,
    0x4 as ::core::ffi::c_int,
    0x17 as ::core::ffi::c_int,
    0x58 as ::core::ffi::c_int,
    0x2d as ::core::ffi::c_int,
    0xa4 as ::core::ffi::c_int,
    0x37 as ::core::ffi::c_int,
    0x38 as ::core::ffi::c_int,
    0x3 as ::core::ffi::c_int,
    0x24 as ::core::ffi::c_int,
    0x8f as ::core::ffi::c_int,
    0x4f as ::core::ffi::c_int,
    0x6 as ::core::ffi::c_int,
    0x7a as ::core::ffi::c_int,
    0x45 as ::core::ffi::c_int,
    0x2 as ::core::ffi::c_int,
    0x84 as ::core::ffi::c_int,
    0x89 as ::core::ffi::c_int,
    0x55 as ::core::ffi::c_int,
    0x28 as ::core::ffi::c_int,
    0x75 as ::core::ffi::c_int,
    0x48 as ::core::ffi::c_int,
    0x8a as ::core::ffi::c_int,
    0x9 as ::core::ffi::c_int,
    0x19 as ::core::ffi::c_int,
    0x4a as ::core::ffi::c_int,
    0x7 as ::core::ffi::c_int,
    0x9e as ::core::ffi::c_int,
    0x77 as ::core::ffi::c_int,
    0x15 as ::core::ffi::c_int,
    0x34 as ::core::ffi::c_int,
    0x74 as ::core::ffi::c_int,
    0x7f as ::core::ffi::c_int,
    0x82 as ::core::ffi::c_int,
    0x16 as ::core::ffi::c_int,
    0x90 as ::core::ffi::c_int,
    0x5c as ::core::ffi::c_int,
    0x1f as ::core::ffi::c_int,
    0x4c as ::core::ffi::c_int,
    0xf as ::core::ffi::c_int,
    0xa8 as ::core::ffi::c_int,
    0x42 as ::core::ffi::c_int,
    0x26 as ::core::ffi::c_int,
    0x35 as ::core::ffi::c_int,
    0x61 as ::core::ffi::c_int,
    0xac as ::core::ffi::c_int,
    0x33 as ::core::ffi::c_int,
    0x18 as ::core::ffi::c_int,
    0x51 as ::core::ffi::c_int,
    0x81 as ::core::ffi::c_int,
    0x71 as ::core::ffi::c_int,
    0x9c as ::core::ffi::c_int,
    0x50 as ::core::ffi::c_int,
    0x59 as ::core::ffi::c_int,
    0x6a as ::core::ffi::c_int,
    0x21 as ::core::ffi::c_int,
    0x92 as ::core::ffi::c_int,
    0x7d as ::core::ffi::c_int,
    0x80 as ::core::ffi::c_int,
    0x44 as ::core::ffi::c_int,
    0x3c as ::core::ffi::c_int,
    0x83 as ::core::ffi::c_int,
    0x36 as ::core::ffi::c_int,
    0x96 as ::core::ffi::c_int,
    0x4d as ::core::ffi::c_int,
    0x32 as ::core::ffi::c_int,
    0x8c as ::core::ffi::c_int,
    0xc as ::core::ffi::c_int,
    0x7b as ::core::ffi::c_int,
    0x46 as ::core::ffi::c_int,
    0x43 as ::core::ffi::c_int,
    0x87 as ::core::ffi::c_int,
    0xa1 as ::core::ffi::c_int,
    0x1c as ::core::ffi::c_int,
    0x73 as ::core::ffi::c_int,
    0x6d as ::core::ffi::c_int,
    0x67 as ::core::ffi::c_int,
    0x6b as ::core::ffi::c_int,
    0x8e as ::core::ffi::c_int,
    0x13 as ::core::ffi::c_int,
    0x6c as ::core::ffi::c_int,
    0x85 as ::core::ffi::c_int,
    0x41 as ::core::ffi::c_int,
    0x94 as ::core::ffi::c_int,
    0x40 as ::core::ffi::c_int,
    0x78 as ::core::ffi::c_int,
    0x3e as ::core::ffi::c_int,
    0x72 as ::core::ffi::c_int,
    0x53 as ::core::ffi::c_int,
    0x4e as ::core::ffi::c_int,
    0x23 as ::core::ffi::c_int,
    0x2b as ::core::ffi::c_int,
    0x11 as ::core::ffi::c_int,
    0x27 as ::core::ffi::c_int,
    0x2a as ::core::ffi::c_int,
    0x62 as ::core::ffi::c_int,
    0x12 as ::core::ffi::c_int,
    0xa9 as ::core::ffi::c_int,
    0xad as ::core::ffi::c_int,
    0x7e as ::core::ffi::c_int,
    0x9b as ::core::ffi::c_int,
    0x29 as ::core::ffi::c_int,
    0x64 as ::core::ffi::c_int,
    0x2c as ::core::ffi::c_int,
    0x99 as ::core::ffi::c_int,
    0x20 as ::core::ffi::c_int,
    0x70 as ::core::ffi::c_int,
    0x39 as ::core::ffi::c_int,
    0x6e as ::core::ffi::c_int,
    0xa0 as ::core::ffi::c_int,
    0x8d as ::core::ffi::c_int,
    0xa7 as ::core::ffi::c_int,
    0x60 as ::core::ffi::c_int,
    0x49 as ::core::ffi::c_int,
    0x25 as ::core::ffi::c_int,
    0x5b as ::core::ffi::c_int,
    0xa5 as ::core::ffi::c_int,
    0x22 as ::core::ffi::c_int,
    0xd as ::core::ffi::c_int,
    0xb as ::core::ffi::c_int,
    0x5f as ::core::ffi::c_int,
    0x3f as ::core::ffi::c_int,
    0x4b as ::core::ffi::c_int,
    0x5e as ::core::ffi::c_int,
    0x9d as ::core::ffi::c_int,
    0x47 as ::core::ffi::c_int,
    0x31 as ::core::ffi::c_int,
    0x1d as ::core::ffi::c_int,
    0x5d as ::core::ffi::c_int,
    0x97 as ::core::ffi::c_int,
    0xa6 as ::core::ffi::c_int,
    0x66 as ::core::ffi::c_int,
    0xae as ::core::ffi::c_int,
    0x9a as ::core::ffi::c_int,
    0x91 as ::core::ffi::c_int,
    0xa2 as ::core::ffi::c_int,
    0x56 as ::core::ffi::c_int,
    0x95 as ::core::ffi::c_int,
    0x5 as ::core::ffi::c_int,
    0x63 as ::core::ffi::c_int,
    0x10 as ::core::ffi::c_int,
    0xab as ::core::ffi::c_int,
    0x57 as ::core::ffi::c_int,
    0x6f as ::core::ffi::c_int,
    0x1a as ::core::ffi::c_int,
    0x7c as ::core::ffi::c_int,
    0x5a as ::core::ffi::c_int,
    0x79 as ::core::ffi::c_int,
];

pub const PROP_ID_MAX: usize = (PROP_ID_MIN as usize).wrapping_add(
    (::core::mem::size_of::<[uia_prop_info; 175]>() as usize)
        .wrapping_div(::core::mem::size_of::<uia_prop_info>() as usize),
);

static mut default_uia_events: [uia_event_info; 36] = unsafe {
    [
        uia_event_info {
            guid: &raw const Selection_InvalidatedEvent_Event_GUID,
            event_id: (UIA_Selection_InvalidatedEventId as i32),
            event_arg_type: EventArgsType_Simple as ::core::ffi::c_int,
        },
        uia_event_info {
            guid: &raw const Window_WindowOpened_Event_GUID,
            event_id: (UIA_Window_WindowOpenedEventId as i32),
            event_arg_type: EventArgsType_Simple as ::core::ffi::c_int,
        },
        uia_event_info {
            guid: &raw const TextEdit_TextChanged_Event_GUID,
            event_id: (UIA_TextEdit_TextChangedEventId as i32),
            event_arg_type: EventArgsType_TextEditTextChanged as ::core::ffi::c_int,
        },
        uia_event_info {
            guid: &raw const Drag_DragStart_Event_GUID,
            event_id: (UIA_Drag_DragStartEventId as i32),
            event_arg_type: EventArgsType_Simple as ::core::ffi::c_int,
        },
        uia_event_info {
            guid: &raw const Changes_Event_GUID,
            event_id: (UIA_ChangesEventId as i32),
            event_arg_type: EventArgsType_Changes as ::core::ffi::c_int,
        },
        uia_event_info {
            guid: &raw const DropTarget_DragLeave_Event_GUID,
            event_id: (UIA_DropTarget_DragLeaveEventId as i32),
            event_arg_type: EventArgsType_Simple as ::core::ffi::c_int,
        },
        uia_event_info {
            guid: &raw const AutomationFocusChanged_Event_GUID,
            event_id: (UIA_AutomationFocusChangedEventId as i32),
            event_arg_type: EventArgsType_Simple as ::core::ffi::c_int,
        },
        uia_event_info {
            guid: &raw const AsyncContentLoaded_Event_GUID,
            event_id: (UIA_AsyncContentLoadedEventId as i32),
            event_arg_type: EventArgsType_AsyncContentLoaded as ::core::ffi::c_int,
        },
        uia_event_info {
            guid: &raw const MenuModeStart_Event_GUID,
            event_id: (UIA_MenuModeStartEventId as i32),
            event_arg_type: EventArgsType_Simple as ::core::ffi::c_int,
        },
        uia_event_info {
            guid: &raw const HostedFragmentRootsInvalidated_Event_GUID,
            event_id: (UIA_HostedFragmentRootsInvalidatedEventId as i32),
            event_arg_type: EventArgsType_Simple as ::core::ffi::c_int,
        },
        uia_event_info {
            guid: &raw const LayoutInvalidated_Event_GUID,
            event_id: (UIA_LayoutInvalidatedEventId as i32),
            event_arg_type: EventArgsType_Simple as ::core::ffi::c_int,
        },
        uia_event_info {
            guid: &raw const MenuOpened_Event_GUID,
            event_id: (UIA_MenuOpenedEventId as i32),
            event_arg_type: EventArgsType_Simple as ::core::ffi::c_int,
        },
        uia_event_info {
            guid: &raw const SystemAlert_Event_GUID,
            event_id: (UIA_SystemAlertEventId as i32),
            event_arg_type: EventArgsType_Simple as ::core::ffi::c_int,
        },
        uia_event_info {
            guid: &raw const StructureChanged_Event_GUID,
            event_id: (UIA_StructureChangedEventId as i32),
            event_arg_type: EventArgsType_StructureChanged as ::core::ffi::c_int,
        },
        uia_event_info {
            guid: &raw const InputDiscarded_Event_GUID,
            event_id: (UIA_InputDiscardedEventId as i32),
            event_arg_type: EventArgsType_Simple as ::core::ffi::c_int,
        },
        uia_event_info {
            guid: &raw const MenuClosed_Event_GUID,
            event_id: (UIA_MenuClosedEventId as i32),
            event_arg_type: EventArgsType_Simple as ::core::ffi::c_int,
        },
        uia_event_info {
            guid: &raw const Text_TextChangedEvent_Event_GUID,
            event_id: (UIA_Text_TextChangedEventId as i32),
            event_arg_type: EventArgsType_Simple as ::core::ffi::c_int,
        },
        uia_event_info {
            guid: &raw const TextEdit_ConversionTargetChanged_Event_GUID,
            event_id: (UIA_TextEdit_ConversionTargetChangedEventId as i32),
            event_arg_type: EventArgsType_Simple as ::core::ffi::c_int,
        },
        uia_event_info {
            guid: &raw const Drag_DragComplete_Event_GUID,
            event_id: (UIA_Drag_DragCompleteEventId as i32),
            event_arg_type: EventArgsType_Simple as ::core::ffi::c_int,
        },
        uia_event_info {
            guid: &raw const InputReachedOtherElement_Event_GUID,
            event_id: (UIA_InputReachedOtherElementEventId as i32),
            event_arg_type: EventArgsType_Simple as ::core::ffi::c_int,
        },
        uia_event_info {
            guid: &raw const LiveRegionChanged_Event_GUID,
            event_id: (UIA_LiveRegionChangedEventId as i32),
            event_arg_type: EventArgsType_Simple as ::core::ffi::c_int,
        },
        uia_event_info {
            guid: &raw const InputReachedTarget_Event_GUID,
            event_id: (UIA_InputReachedTargetEventId as i32),
            event_arg_type: EventArgsType_Simple as ::core::ffi::c_int,
        },
        uia_event_info {
            guid: &raw const DropTarget_DragEnter_Event_GUID,
            event_id: (UIA_DropTarget_DragEnterEventId as i32),
            event_arg_type: EventArgsType_Simple as ::core::ffi::c_int,
        },
        uia_event_info {
            guid: &raw const MenuModeEnd_Event_GUID,
            event_id: (UIA_MenuModeEndEventId as i32),
            event_arg_type: EventArgsType_Simple as ::core::ffi::c_int,
        },
        uia_event_info {
            guid: &raw const Text_TextSelectionChangedEvent_Event_GUID,
            event_id: (UIA_Text_TextSelectionChangedEventId as i32),
            event_arg_type: EventArgsType_Simple as ::core::ffi::c_int,
        },
        uia_event_info {
            guid: &raw const AutomationPropertyChanged_Event_GUID,
            event_id: (UIA_AutomationPropertyChangedEventId as i32),
            event_arg_type: EventArgsType_PropertyChanged as ::core::ffi::c_int,
        },
        uia_event_info {
            guid: &raw const SelectionItem_ElementRemovedFromSelectionEvent_Event_GUID,
            event_id: (UIA_SelectionItem_ElementRemovedFromSelectionEventId as i32),
            event_arg_type: EventArgsType_Simple as ::core::ffi::c_int,
        },
        uia_event_info {
            guid: &raw const SelectionItem_ElementAddedToSelectionEvent_Event_GUID,
            event_id: (UIA_SelectionItem_ElementAddedToSelectionEventId as i32),
            event_arg_type: EventArgsType_Simple as ::core::ffi::c_int,
        },
        uia_event_info {
            guid: &raw const DropTarget_Dropped_Event_GUID,
            event_id: (UIA_DropTarget_DroppedEventId as i32),
            event_arg_type: EventArgsType_Simple as ::core::ffi::c_int,
        },
        uia_event_info {
            guid: &raw const ToolTipClosed_Event_GUID,
            event_id: (UIA_ToolTipClosedEventId as i32),
            event_arg_type: EventArgsType_Simple as ::core::ffi::c_int,
        },
        uia_event_info {
            guid: &raw const Invoke_Invoked_Event_GUID,
            event_id: (UIA_Invoke_InvokedEventId as i32),
            event_arg_type: EventArgsType_Simple as ::core::ffi::c_int,
        },
        uia_event_info {
            guid: &raw const Notification_Event_GUID,
            event_id: (UIA_NotificationEventId as i32),
            event_arg_type: EventArgsType_Notification as ::core::ffi::c_int,
        },
        uia_event_info {
            guid: &raw const Window_WindowClosed_Event_GUID,
            event_id: (UIA_Window_WindowClosedEventId as i32),
            event_arg_type: EventArgsType_WindowClosed as ::core::ffi::c_int,
        },
        uia_event_info {
            guid: &raw const Drag_DragCancel_Event_GUID,
            event_id: (UIA_Drag_DragCancelEventId as i32),
            event_arg_type: EventArgsType_Simple as ::core::ffi::c_int,
        },
        uia_event_info {
            guid: &raw const SelectionItem_ElementSelectedEvent_Event_GUID,
            event_id: (UIA_SelectionItem_ElementSelectedEventId as i32),
            event_arg_type: EventArgsType_Simple as ::core::ffi::c_int,
        },
        uia_event_info {
            guid: &raw const ToolTipOpened_Event_GUID,
            event_id: (UIA_ToolTipOpenedEventId as i32),
            event_arg_type: EventArgsType_Simple as ::core::ffi::c_int,
        },
    ]
};

static mut event_id_idx: [::core::ffi::c_int; 36] = [
    0x23 as ::core::ffi::c_int,
    0x1d as ::core::ffi::c_int,
    0xd as ::core::ffi::c_int,
    0xb as ::core::ffi::c_int,
    0x19 as ::core::ffi::c_int,
    0x6 as ::core::ffi::c_int,
    0x7 as ::core::ffi::c_int,
    0xf as ::core::ffi::c_int,
    0xa as ::core::ffi::c_int,
    0x1e as ::core::ffi::c_int,
    0x1b as ::core::ffi::c_int,
    0x1a as ::core::ffi::c_int,
    0x22 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0x18 as ::core::ffi::c_int,
    0x10 as ::core::ffi::c_int,
    0x1 as ::core::ffi::c_int,
    0x20 as ::core::ffi::c_int,
    0x8 as ::core::ffi::c_int,
    0x17 as ::core::ffi::c_int,
    0x15 as ::core::ffi::c_int,
    0x13 as ::core::ffi::c_int,
    0xe as ::core::ffi::c_int,
    0xc as ::core::ffi::c_int,
    0x14 as ::core::ffi::c_int,
    0x9 as ::core::ffi::c_int,
    0x3 as ::core::ffi::c_int,
    0x21 as ::core::ffi::c_int,
    0x12 as ::core::ffi::c_int,
    0x16 as ::core::ffi::c_int,
    0x5 as ::core::ffi::c_int,
    0x1c as ::core::ffi::c_int,
    0x2 as ::core::ffi::c_int,
    0x11 as ::core::ffi::c_int,
    0x4 as ::core::ffi::c_int,
    0x1f as ::core::ffi::c_int,
];

pub const EVENT_ID_MAX: usize = (EVENT_ID_MIN as usize).wrapping_add(
    (::core::mem::size_of::<[uia_event_info; 36]>() as usize)
        .wrapping_div(::core::mem::size_of::<uia_event_info>() as usize),
);

static mut default_uia_patterns: [uia_pattern_info; 34] = unsafe {
    [
        uia_pattern_info {
            guid: &raw const ScrollItem_Pattern_GUID,
            pattern_id: (UIA_ScrollItemPatternId as i32),
            pattern_iid: &raw const IID_IScrollItemProvider,
        },
        uia_pattern_info {
            guid: &raw const Tranform_Pattern2_GUID,
            pattern_id: (UIA_TransformPattern2Id as i32),
            pattern_iid: &raw const IID_ITransformProvider2,
        },
        uia_pattern_info {
            guid: &raw const ItemContainer_Pattern_GUID,
            pattern_id: (UIA_ItemContainerPatternId as i32),
            pattern_iid: &raw const IID_IItemContainerProvider,
        },
        uia_pattern_info {
            guid: &raw const Drag_Pattern_GUID,
            pattern_id: (UIA_DragPatternId as i32),
            pattern_iid: &raw const IID_IDragProvider,
        },
        uia_pattern_info {
            guid: &raw const Window_Pattern_GUID,
            pattern_id: (UIA_WindowPatternId as i32),
            pattern_iid: &raw const IID_IWindowProvider,
        },
        uia_pattern_info {
            guid: &raw const VirtualizedItem_Pattern_GUID,
            pattern_id: (UIA_VirtualizedItemPatternId as i32),
            pattern_iid: &raw const IID_IVirtualizedItemProvider,
        },
        uia_pattern_info {
            guid: &raw const Dock_Pattern_GUID,
            pattern_id: (UIA_DockPatternId as i32),
            pattern_iid: &raw const IID_IDockProvider,
        },
        uia_pattern_info {
            guid: &raw const Styles_Pattern_GUID,
            pattern_id: (UIA_StylesPatternId as i32),
            pattern_iid: &raw const IID_IStylesProvider,
        },
        uia_pattern_info {
            guid: &raw const DropTarget_Pattern_GUID,
            pattern_id: (UIA_DropTargetPatternId as i32),
            pattern_iid: &raw const IID_IDropTargetProvider,
        },
        uia_pattern_info {
            guid: &raw const Text_Pattern_GUID,
            pattern_id: (UIA_TextPatternId as i32),
            pattern_iid: &raw const IID_ITextProvider,
        },
        uia_pattern_info {
            guid: &raw const Toggle_Pattern_GUID,
            pattern_id: (UIA_TogglePatternId as i32),
            pattern_iid: &raw const IID_IToggleProvider,
        },
        uia_pattern_info {
            guid: &raw const GridItem_Pattern_GUID,
            pattern_id: (UIA_GridItemPatternId as i32),
            pattern_iid: &raw const IID_IGridItemProvider,
        },
        uia_pattern_info {
            guid: &raw const RangeValue_Pattern_GUID,
            pattern_id: (UIA_RangeValuePatternId as i32),
            pattern_iid: &raw const IID_IRangeValueProvider,
        },
        uia_pattern_info {
            guid: &raw const TextEdit_Pattern_GUID,
            pattern_id: (UIA_TextEditPatternId as i32),
            pattern_iid: &raw const IID_ITextEditProvider,
        },
        uia_pattern_info {
            guid: &raw const CustomNavigation_Pattern_GUID,
            pattern_id: (UIA_CustomNavigationPatternId as i32),
            pattern_iid: &raw const IID_ICustomNavigationProvider,
        },
        uia_pattern_info {
            guid: &raw const Table_Pattern_GUID,
            pattern_id: (UIA_TablePatternId as i32),
            pattern_iid: &raw const IID_ITableProvider,
        },
        uia_pattern_info {
            guid: &raw const Value_Pattern_GUID,
            pattern_id: (UIA_ValuePatternId as i32),
            pattern_iid: &raw const IID_IValueProvider,
        },
        uia_pattern_info {
            guid: &raw const LegacyIAccessible_Pattern_GUID,
            pattern_id: (UIA_LegacyIAccessiblePatternId as i32),
            pattern_iid: &raw const IID_ILegacyIAccessibleProvider,
        },
        uia_pattern_info {
            guid: &raw const Text_Pattern2_GUID,
            pattern_id: (UIA_TextPattern2Id as i32),
            pattern_iid: &raw const IID_ITextProvider2,
        },
        uia_pattern_info {
            guid: &raw const ExpandCollapse_Pattern_GUID,
            pattern_id: (UIA_ExpandCollapsePatternId as i32),
            pattern_iid: &raw const IID_IExpandCollapseProvider,
        },
        uia_pattern_info {
            guid: &raw const SynchronizedInput_Pattern_GUID,
            pattern_id: (UIA_SynchronizedInputPatternId as i32),
            pattern_iid: &raw const IID_ISynchronizedInputProvider,
        },
        uia_pattern_info {
            guid: &raw const Scroll_Pattern_GUID,
            pattern_id: (UIA_ScrollPatternId as i32),
            pattern_iid: &raw const IID_IScrollProvider,
        },
        uia_pattern_info {
            guid: &raw const TextChild_Pattern_GUID,
            pattern_id: (UIA_TextChildPatternId as i32),
            pattern_iid: &raw const IID_ITextChildProvider,
        },
        uia_pattern_info {
            guid: &raw const TableItem_Pattern_GUID,
            pattern_id: (UIA_TableItemPatternId as i32),
            pattern_iid: &raw const IID_ITableItemProvider,
        },
        uia_pattern_info {
            guid: &raw const Spreadsheet_Pattern_GUID,
            pattern_id: (UIA_SpreadsheetPatternId as i32),
            pattern_iid: &raw const IID_ISpreadsheetProvider,
        },
        uia_pattern_info {
            guid: &raw const Grid_Pattern_GUID,
            pattern_id: (UIA_GridPatternId as i32),
            pattern_iid: &raw const IID_IGridProvider,
        },
        uia_pattern_info {
            guid: &raw const Annotation_Pattern_GUID,
            pattern_id: (UIA_AnnotationPatternId as i32),
            pattern_iid: &raw const IID_IAnnotationProvider,
        },
        uia_pattern_info {
            guid: &raw const Transform_Pattern_GUID,
            pattern_id: (UIA_TransformPatternId as i32),
            pattern_iid: &raw const IID_ITransformProvider,
        },
        uia_pattern_info {
            guid: &raw const MultipleView_Pattern_GUID,
            pattern_id: (UIA_MultipleViewPatternId as i32),
            pattern_iid: &raw const IID_IMultipleViewProvider,
        },
        uia_pattern_info {
            guid: &raw const Selection_Pattern_GUID,
            pattern_id: (UIA_SelectionPatternId as i32),
            pattern_iid: &raw const IID_ISelectionProvider,
        },
        uia_pattern_info {
            guid: &raw const SelectionItem_Pattern_GUID,
            pattern_id: (UIA_SelectionItemPatternId as i32),
            pattern_iid: &raw const IID_ISelectionItemProvider,
        },
        uia_pattern_info {
            guid: &raw const Invoke_Pattern_GUID,
            pattern_id: (UIA_InvokePatternId as i32),
            pattern_iid: &raw const IID_IInvokeProvider,
        },
        uia_pattern_info {
            guid: &raw const ObjectModel_Pattern_GUID,
            pattern_id: (UIA_ObjectModelPatternId as i32),
            pattern_iid: &raw const IID_IObjectModelProvider,
        },
        uia_pattern_info {
            guid: &raw const SpreadsheetItem_Pattern_GUID,
            pattern_id: (UIA_SpreadsheetItemPatternId as i32),
            pattern_iid: &raw const IID_ISpreadsheetItemProvider,
        },
    ]
};

static mut pattern_id_idx: [::core::ffi::c_int; 34] = [
    0x1f as ::core::ffi::c_int,
    0x1d as ::core::ffi::c_int,
    0x10 as ::core::ffi::c_int,
    0xc as ::core::ffi::c_int,
    0x15 as ::core::ffi::c_int,
    0x13 as ::core::ffi::c_int,
    0x19 as ::core::ffi::c_int,
    0xb as ::core::ffi::c_int,
    0x1c as ::core::ffi::c_int,
    0x4 as ::core::ffi::c_int,
    0x1e as ::core::ffi::c_int,
    0x6 as ::core::ffi::c_int,
    0xf as ::core::ffi::c_int,
    0x17 as ::core::ffi::c_int,
    0x9 as ::core::ffi::c_int,
    0xa as ::core::ffi::c_int,
    0x1b as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0x11 as ::core::ffi::c_int,
    0x2 as ::core::ffi::c_int,
    0x5 as ::core::ffi::c_int,
    0x14 as ::core::ffi::c_int,
    0x20 as ::core::ffi::c_int,
    0x1a as ::core::ffi::c_int,
    0x12 as ::core::ffi::c_int,
    0x7 as ::core::ffi::c_int,
    0x18 as ::core::ffi::c_int,
    0x21 as ::core::ffi::c_int,
    0x1 as ::core::ffi::c_int,
    0x16 as ::core::ffi::c_int,
    0x3 as ::core::ffi::c_int,
    0x8 as ::core::ffi::c_int,
    0xd as ::core::ffi::c_int,
    0xe as ::core::ffi::c_int,
];

pub const PATTERN_ID_MAX: usize = (PATTERN_ID_MIN as usize).wrapping_add(
    (::core::mem::size_of::<[uia_pattern_info; 34]>() as usize)
        .wrapping_div(::core::mem::size_of::<uia_pattern_info>() as usize),
);

static mut default_uia_control_types: [uia_control_type_info; 41] = unsafe {
    [
        uia_control_type_info {
            guid: &raw const Table_Control_GUID,
            control_type_id: (UIA_TableControlTypeId as i32),
        },
        uia_control_type_info {
            guid: &raw const StatusBar_Control_GUID,
            control_type_id: (UIA_StatusBarControlTypeId as i32),
        },
        uia_control_type_info {
            guid: &raw const Group_Control_GUID,
            control_type_id: (UIA_GroupControlTypeId as i32),
        },
        uia_control_type_info {
            guid: &raw const SplitButton_Control_GUID,
            control_type_id: (UIA_SplitButtonControlTypeId as i32),
        },
        uia_control_type_info {
            guid: &raw const CheckBox_Control_GUID,
            control_type_id: (UIA_CheckBoxControlTypeId as i32),
        },
        uia_control_type_info {
            guid: &raw const Hyperlink_Control_GUID,
            control_type_id: (UIA_HyperlinkControlTypeId as i32),
        },
        uia_control_type_info {
            guid: &raw const Tab_Control_GUID,
            control_type_id: (UIA_TabControlTypeId as i32),
        },
        uia_control_type_info {
            guid: &raw const ScrollBar_Control_GUID,
            control_type_id: (UIA_ScrollBarControlTypeId as i32),
        },
        uia_control_type_info {
            guid: &raw const Spinner_Control_GUID,
            control_type_id: (UIA_SpinnerControlTypeId as i32),
        },
        uia_control_type_info {
            guid: &raw const Menu_Control_GUID,
            control_type_id: (UIA_MenuControlTypeId as i32),
        },
        uia_control_type_info {
            guid: &raw const Window_Control_GUID,
            control_type_id: (UIA_WindowControlTypeId as i32),
        },
        uia_control_type_info {
            guid: &raw const DataItem_Control_GUID,
            control_type_id: (UIA_DataItemControlTypeId as i32),
        },
        uia_control_type_info {
            guid: &raw const SemanticZoom_Control_GUID,
            control_type_id: (UIA_SemanticZoomControlTypeId as i32),
        },
        uia_control_type_info {
            guid: &raw const Slider_Control_GUID,
            control_type_id: (UIA_SliderControlTypeId as i32),
        },
        uia_control_type_info {
            guid: &raw const TabItem_Control_GUID,
            control_type_id: (UIA_TabItemControlTypeId as i32),
        },
        uia_control_type_info {
            guid: &raw const MenuBar_Control_GUID,
            control_type_id: (UIA_MenuBarControlTypeId as i32),
        },
        uia_control_type_info {
            guid: &raw const ToolBar_Control_GUID,
            control_type_id: (UIA_ToolBarControlTypeId as i32),
        },
        uia_control_type_info {
            guid: &raw const Pane_Control_GUID,
            control_type_id: (UIA_PaneControlTypeId as i32),
        },
        uia_control_type_info {
            guid: &raw const Button_Control_GUID,
            control_type_id: (UIA_ButtonControlTypeId as i32),
        },
        uia_control_type_info {
            guid: &raw const ComboBox_Control_GUID,
            control_type_id: (UIA_ComboBoxControlTypeId as i32),
        },
        uia_control_type_info {
            guid: &raw const Document_Control_GUID,
            control_type_id: (UIA_DocumentControlTypeId as i32),
        },
        uia_control_type_info {
            guid: &raw const Thumb_Control_GUID,
            control_type_id: (UIA_ThumbControlTypeId as i32),
        },
        uia_control_type_info {
            guid: &raw const ProgressBar_Control_GUID,
            control_type_id: (UIA_ProgressBarControlTypeId as i32),
        },
        uia_control_type_info {
            guid: &raw const Calendar_Control_GUID,
            control_type_id: (UIA_CalendarControlTypeId as i32),
        },
        uia_control_type_info {
            guid: &raw const AppBar_Control_GUID,
            control_type_id: (UIA_AppBarControlTypeId as i32),
        },
        uia_control_type_info {
            guid: &raw const Tree_Control_GUID,
            control_type_id: (UIA_TreeControlTypeId as i32),
        },
        uia_control_type_info {
            guid: &raw const Separator_Control_GUID,
            control_type_id: (UIA_SeparatorControlTypeId as i32),
        },
        uia_control_type_info {
            guid: &raw const DataGrid_Control_GUID,
            control_type_id: (UIA_DataGridControlTypeId as i32),
        },
        uia_control_type_info {
            guid: &raw const TreeItem_Control_GUID,
            control_type_id: (UIA_TreeItemControlTypeId as i32),
        },
        uia_control_type_info {
            guid: &raw const TitleBar_Control_GUID,
            control_type_id: (UIA_TitleBarControlTypeId as i32),
        },
        uia_control_type_info {
            guid: &raw const Custom_Control_GUID,
            control_type_id: (UIA_CustomControlTypeId as i32),
        },
        uia_control_type_info {
            guid: &raw const Edit_Control_GUID,
            control_type_id: (UIA_EditControlTypeId as i32),
        },
        uia_control_type_info {
            guid: &raw const HeaderItem_Control_GUID,
            control_type_id: (UIA_HeaderItemControlTypeId as i32),
        },
        uia_control_type_info {
            guid: &raw const Header_Control_GUID,
            control_type_id: (UIA_HeaderControlTypeId as i32),
        },
        uia_control_type_info {
            guid: &raw const ToolTip_Control_GUID,
            control_type_id: (UIA_ToolTipControlTypeId as i32),
        },
        uia_control_type_info {
            guid: &raw const MenuItem_Control_GUID,
            control_type_id: (UIA_MenuItemControlTypeId as i32),
        },
        uia_control_type_info {
            guid: &raw const RadioButton_Control_GUID,
            control_type_id: (UIA_RadioButtonControlTypeId as i32),
        },
        uia_control_type_info {
            guid: &raw const Text_Control_GUID,
            control_type_id: (UIA_TextControlTypeId as i32),
        },
        uia_control_type_info {
            guid: &raw const List_Control_GUID,
            control_type_id: (UIA_ListControlTypeId as i32),
        },
        uia_control_type_info {
            guid: &raw const Image_Control_GUID,
            control_type_id: (UIA_ImageControlTypeId as i32),
        },
        uia_control_type_info {
            guid: &raw const ListItem_Control_GUID,
            control_type_id: (UIA_ListItemControlTypeId as i32),
        },
    ]
};

static mut control_type_id_idx: [::core::ffi::c_int; 41] = [
    0x12 as ::core::ffi::c_int,
    0x17 as ::core::ffi::c_int,
    0x4 as ::core::ffi::c_int,
    0x13 as ::core::ffi::c_int,
    0x1f as ::core::ffi::c_int,
    0x5 as ::core::ffi::c_int,
    0x27 as ::core::ffi::c_int,
    0x28 as ::core::ffi::c_int,
    0x26 as ::core::ffi::c_int,
    0x9 as ::core::ffi::c_int,
    0xf as ::core::ffi::c_int,
    0x23 as ::core::ffi::c_int,
    0x16 as ::core::ffi::c_int,
    0x24 as ::core::ffi::c_int,
    0x7 as ::core::ffi::c_int,
    0xd as ::core::ffi::c_int,
    0x8 as ::core::ffi::c_int,
    0x1 as ::core::ffi::c_int,
    0x6 as ::core::ffi::c_int,
    0xe as ::core::ffi::c_int,
    0x25 as ::core::ffi::c_int,
    0x10 as ::core::ffi::c_int,
    0x22 as ::core::ffi::c_int,
    0x19 as ::core::ffi::c_int,
    0x1c as ::core::ffi::c_int,
    0x1e as ::core::ffi::c_int,
    0x2 as ::core::ffi::c_int,
    0x15 as ::core::ffi::c_int,
    0x1b as ::core::ffi::c_int,
    0xb as ::core::ffi::c_int,
    0x14 as ::core::ffi::c_int,
    0x3 as ::core::ffi::c_int,
    0xa as ::core::ffi::c_int,
    0x11 as ::core::ffi::c_int,
    0x21 as ::core::ffi::c_int,
    0x20 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0x1d as ::core::ffi::c_int,
    0x1a as ::core::ffi::c_int,
    0xc as ::core::ffi::c_int,
    0x18 as ::core::ffi::c_int,
];

pub const CONTROL_TYPE_ID_MAX: usize = (CONTROL_TYPE_ID_MIN as usize).wrapping_add(
    (::core::mem::size_of::<[uia_control_type_info; 41]>() as usize)
        .wrapping_div(::core::mem::size_of::<uia_control_type_info>() as usize),
);

pub const PROP_ID_MIN: i32 = 30000;
pub const EVENT_ID_MIN: i32 = 20000;
pub const PATTERN_ID_MIN: i32 = 10000;
pub const CONTROL_TYPE_ID_MIN: i32 = 50000;

unsafe extern "C" fn uia_property_guid_compare(
    a: *const core::ffi::c_void,
    b: *const core::ffi::c_void,
) -> core::ffi::c_int {
    let guid: *const GUID = a as *const GUID;
    let property: *const uia_prop_info = b as *const uia_prop_info;
    return memcmp(
        guid as *const core::ffi::c_void,
        (*property).guid as *const core::ffi::c_void,
        core::mem::size_of::<GUID>(),
    );
}

unsafe extern "C" fn uia_event_guid_compare(a: *const core::ffi::c_void, b: *const core::ffi::c_void) -> core::ffi::c_int {
    let guid: *const GUID = a as *const GUID;
    let event: *const uia_event_info = b as *const uia_event_info;
    return memcmp(
        guid as *const core::ffi::c_void,
        (*event).guid as *const core::ffi::c_void,
        core::mem::size_of::<GUID>(),
    );
}

unsafe extern "C" fn uia_pattern_guid_compare(
    a: *const core::ffi::c_void,
    b: *const core::ffi::c_void,
) -> core::ffi::c_int {
    let guid: *const GUID = a as *const GUID;
    let pattern: *const uia_pattern_info = b as *const uia_pattern_info;
    return memcmp(
        guid as *const core::ffi::c_void,
        (*pattern).guid as *const core::ffi::c_void,
        core::mem::size_of::<GUID>(),
    );
}

unsafe extern "C" fn uia_control_type_guid_compare(
    a: *const core::ffi::c_void,
    b: *const core::ffi::c_void,
) -> core::ffi::c_int {
    let guid: *const GUID = a as *const GUID;
    let control: *const uia_control_type_info = b as *const uia_control_type_info;
    return memcmp(
        guid as *const core::ffi::c_void,
        (*control).guid as *const core::ffi::c_void,
        core::mem::size_of::<GUID>(),
    );
}

unsafe extern "C" fn uia_prop_info_from_guid(guid: *const GUID) -> *const uia_prop_info {
    let mut prop: *mut uia_prop_info = core::ptr::null_mut::<uia_prop_info>();
    prop = bsearch(
        guid as *const core::ffi::c_void,
        &raw const default_uia_properties as *const uia_prop_info as *const core::ffi::c_void,
        (core::mem::size_of::<[uia_prop_info; 175]>() as usize)
            .wrapping_div(core::mem::size_of::<uia_prop_info>() as usize),
        core::mem::size_of::<uia_prop_info>() as usize,
        Some(
            uia_property_guid_compare
                as unsafe extern "C" fn(
                    *const core::ffi::c_void,
                    *const core::ffi::c_void,
                ) -> core::ffi::c_int,
        ),
    ) as *mut uia_prop_info;
    if !prop.is_null() {
        return prop;
    }
    return core::ptr::null::<uia_prop_info>();
}
#[no_mangle]
pub unsafe extern "C" fn uia_prop_info_from_id(prop_id: PROPERTYID) -> *const uia_prop_info {
    if (prop_id < PROP_ID_MIN) || ((prop_id as usize) >= PROP_ID_MAX /* C: int vs size_t compares unsigned */) {
        return core::ptr::null();
    }

    return (&raw const default_uia_properties as *const uia_prop_info)
        .offset(*(&raw const prop_id_idx as *const i32).offset((prop_id - PROP_ID_MIN) as isize) as isize);
}

unsafe extern "C" fn uia_event_info_from_guid(guid: *const GUID) -> *const uia_event_info {
    let mut event: *mut uia_event_info = core::ptr::null_mut::<uia_event_info>();
    event = bsearch(
        guid as *const core::ffi::c_void,
        &raw const default_uia_events as *const uia_event_info as *const core::ffi::c_void,
        (core::mem::size_of::<[uia_event_info; 36]>() as usize)
            .wrapping_div(core::mem::size_of::<uia_event_info>() as usize),
        core::mem::size_of::<uia_event_info>() as usize,
        Some(
            uia_event_guid_compare
                as unsafe extern "C" fn(
                    *const core::ffi::c_void,
                    *const core::ffi::c_void,
                ) -> core::ffi::c_int,
        ),
    ) as *mut uia_event_info;
    if !event.is_null() {
        return event;
    }
    return core::ptr::null::<uia_event_info>();
}
#[no_mangle]
pub unsafe extern "C" fn uia_event_info_from_id(event_id: EVENTID) -> *const uia_event_info {
    if (event_id < EVENT_ID_MIN) || ((event_id as usize) >= EVENT_ID_MAX /* C: int vs size_t compares unsigned */) {
        return core::ptr::null();
    }

    (&raw const default_uia_events as *const uia_event_info).offset(
        *(&raw const event_id_idx as *const core::ffi::c_int)
            .offset((event_id - EVENT_ID_MIN) as isize) as isize,
    ) as *const uia_event_info
}

unsafe extern "C" fn uia_pattern_info_from_guid(guid: *const GUID) -> *const uia_pattern_info {
    let mut pattern: *mut uia_pattern_info = core::ptr::null_mut::<uia_pattern_info>();
    pattern = bsearch(
        guid as *const core::ffi::c_void,
        &raw const default_uia_patterns as *const uia_pattern_info as *const core::ffi::c_void,
        (core::mem::size_of::<[uia_pattern_info; 34]>() as usize)
            .wrapping_div(core::mem::size_of::<uia_pattern_info>() as usize),
        core::mem::size_of::<uia_pattern_info>() as usize,
        Some(
            uia_pattern_guid_compare
                as unsafe extern "C" fn(
                    *const core::ffi::c_void,
                    *const core::ffi::c_void,
                ) -> core::ffi::c_int,
        ),
    ) as *mut uia_pattern_info;
    if !pattern.is_null() {
        return pattern;
    }
    return core::ptr::null::<uia_pattern_info>();
}
#[no_mangle]
pub unsafe extern "C" fn uia_pattern_info_from_id(pattern_id: PATTERNID) -> *const uia_pattern_info {
    if (pattern_id < PATTERN_ID_MIN) || ((pattern_id as usize) >= PATTERN_ID_MAX /* C: int vs size_t compares unsigned */) {
        return core::ptr::null();
    }

    (&raw const default_uia_patterns as *const uia_pattern_info)
        .offset(*(&raw const pattern_id_idx as *const i32).offset((pattern_id - PATTERN_ID_MIN) as isize) as isize)
        as *const uia_pattern_info
}

unsafe extern "C" fn uia_control_type_info_from_guid(guid: *const GUID) -> *const uia_control_type_info {
    let mut control_type: *mut uia_control_type_info = core::ptr::null_mut();
    control_type = bsearch(
        guid as *const core::ffi::c_void,
        core::ptr::addr_of!(default_uia_control_types) as *const uia_control_type_info as *const core::ffi::c_void,
        (core::mem::size_of::<[uia_control_type_info; 41]>() as size_t)
            .wrapping_div(core::mem::size_of::<uia_control_type_info>() as size_t),
        core::mem::size_of::<uia_control_type_info>() as size_t,
        Some(uia_control_type_guid_compare
            as unsafe extern "C" fn(*const core::ffi::c_void, *const core::ffi::c_void) -> core::ffi::c_int),
    ) as *mut uia_control_type_info;
    if !control_type.is_null() {
        return control_type;
    }
    return core::ptr::null::<uia_control_type_info>();
}
#[no_mangle]
pub unsafe extern "C" fn uia_control_type_info_from_id(control_type_id: CONTROLTYPEID) -> *const uia_control_type_info {
    if control_type_id < CONTROL_TYPE_ID_MIN || (control_type_id as usize) >= CONTROL_TYPE_ID_MAX /* C: int vs size_t compares unsigned */ {
        return core::ptr::null();
    }

    (&raw const default_uia_control_types as *const uia_control_type_info)
        .offset(*(&raw const control_type_id_idx as *const i32).offset((control_type_id - CONTROL_TYPE_ID_MIN) as isize) as isize)
}

#[no_mangle]
pub unsafe extern "system" fn UiaLookupId(type_: AutomationIdentifierType, guid: *const GUID) -> i32 {
    let mut ret_id: i32 = 0;

    match type_ as u32 {
        0 => {
            let prop: *const uia_prop_info = uia_prop_info_from_guid(guid);
            if !prop.is_null() {
                ret_id = (*prop).prop_id;
            } else {
                FIXME!("Failed to find propertyId for GUID %s\n", debugstr_guid(guid));
            }
        }
        2 => {
            let event: *const uia_event_info = uia_event_info_from_guid(guid);
            if !event.is_null() {
                ret_id = (*event).event_id;
            } else {
                FIXME!("Failed to find eventId for GUID %s\n", debugstr_guid(guid));
            }
        }
        1 => {
            let pattern: *const uia_pattern_info = uia_pattern_info_from_guid(guid);
            if !pattern.is_null() {
                ret_id = (*pattern).pattern_id;
            } else {
                FIXME!("Failed to find patternId for GUID %s\n", debugstr_guid(guid));
            }
        }
        3 => {
            let control_type: *const uia_control_type_info = uia_control_type_info_from_guid(guid);
            if !control_type.is_null() {
                ret_id = (*control_type).control_type_id;
            } else {
                FIXME!("Failed to find control type Id for GUID %s\n", debugstr_guid(guid));
            }
        }
        4 | 5 | 6 | 7 | 8 => {
            FIXME!("Unimplemented AutomationIdentifierType %d\n", type_ as u32);
        }
        _ => {
            FIXME!("Invalid AutomationIdentifierType %d\n", type_ as u32);
        }
    }
    ret_id
}
