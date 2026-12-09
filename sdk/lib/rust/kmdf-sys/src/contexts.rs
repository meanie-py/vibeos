//! WDF typed object contexts: `WDF_DECLARE_CONTEXT_TYPE[_WITH_NAME]` and the attribute
//! initializers that name a context type (wdfobject.h).
//!
//! In C the declaration emits, per context type, a `const WDF_OBJECT_CONTEXT_TYPE_INFO`
//! global whose `UniqueType` points at itself (WDF identifies a context type by that
//! address) and a FORCEINLINE casting function. Here a driver crate writes one
//! `WDF_DECLARE_CONTEXT_TYPE_WITH_NAME!(Ty, Getter);` per C declaration: the type info
//! becomes `<Ty as WdfContextType>::type_info()`, one static per type, and Getter a
//! function. `WDF_OBJECT_ATTRIBUTES_INIT_CONTEXT_TYPE!(attrs, Ty)` reaches the same static,
//! so registration and lookup can never name two different identities -- the mismatch
//! cdrom had to hand-align across three statics (cdrom-rust/src/ddk_shims.rs).
#![allow(non_snake_case)]

use crate::types::*;
use ntkrnl_sys::ddk::*;

/// A type-info global. Holds raw pointers, so not `Sync` by itself; it is read-only after
/// image load.
#[repr(transparent)]
pub struct WdfContextTypeInfo(pub WDF_OBJECT_CONTEXT_TYPE_INFO);
unsafe impl Sync for WdfContextTypeInfo {}

/// A WDF context type: the C `WDF_GET_CONTEXT_TYPE_INFO(T)`.
///
/// # Safety
/// `type_info()` must return the one static the declaring macro created for `Self`.
pub unsafe trait WdfContextType {
    fn type_info() -> &'static WdfContextTypeInfo;
}

/// `WDF_DECLARE_CONTEXT_TYPE_WITH_NAME(Ty, Getter)`: the type info for `Ty` and
/// `Getter(handle) -> *mut Ty`. The getter takes any WDF handle, as the C's implicit
/// conversion to WDFOBJECT does.
#[macro_export]
macro_rules! WDF_DECLARE_CONTEXT_TYPE_WITH_NAME {
    ($ty:ident, $getter:ident) => {
        unsafe impl $crate::WdfContextType for $ty {
            fn type_info() -> &'static $crate::WdfContextTypeInfo {
                static INFO: $crate::WdfContextTypeInfo =
                    $crate::WdfContextTypeInfo($crate::WDF_OBJECT_CONTEXT_TYPE_INFO {
                        Size: ::core::mem::size_of::<$crate::WDF_OBJECT_CONTEXT_TYPE_INFO>() as _,
                        ContextName: concat!(stringify!($ty), "\0").as_ptr() as _,
                        ContextSize: ::core::mem::size_of::<$ty>() as _,
                        UniqueType: &INFO.0 as *const _,
                        EvtDriverGetUniqueContextType: None,
                    });
                &INFO
            }
        }
        #[inline]
        pub unsafe fn $getter<H>(Handle: *mut H) -> *mut $ty {
            $crate::WdfObjectGetTypedContextWorker(
                Handle as _,
                <$ty as $crate::WdfContextType>::type_info().0.UniqueType,
            ) as *mut $ty
        }
    };
}

/// `WDF_DECLARE_CONTEXT_TYPE(Ty)`: getter `WdfObjectGet_Ty`, which macro_rules cannot
/// spell, so the generator writing the invocation passes it.
#[macro_export]
macro_rules! WDF_DECLARE_CONTEXT_TYPE {
    ($ty:ident, $getter:ident) => {
        $crate::WDF_DECLARE_CONTEXT_TYPE_WITH_NAME!($ty, $getter);
    };
}

/// `WDF_OBJECT_ATTRIBUTES_INIT(Attributes)` (wdfobject.h FORCEINLINE).
#[inline]
pub unsafe fn WDF_OBJECT_ATTRIBUTES_INIT(Attributes: PWDF_OBJECT_ATTRIBUTES) {
    core::ptr::write_bytes(Attributes, 0, 1);
    (*Attributes).Size = core::mem::size_of::<WDF_OBJECT_ATTRIBUTES>() as _;
    (*Attributes).ExecutionLevel = _WDF_EXECUTION_LEVEL_WdfExecutionLevelInheritFromParent;
    (*Attributes).SynchronizationScope =
        _WDF_SYNCHRONIZATION_SCOPE_WdfSynchronizationScopeInheritFromParent;
}

/// `WDF_OBJECT_ATTRIBUTES_SET_CONTEXT_TYPE(Attributes, Ty)`.
#[macro_export]
macro_rules! WDF_OBJECT_ATTRIBUTES_SET_CONTEXT_TYPE {
    ($attrs:expr, $(::)? $(core::mem::)? size_of::<$ty:ty>() $(,)?) => {
        $crate::WDF_OBJECT_ATTRIBUTES_SET_CONTEXT_TYPE!($attrs, $ty)
    };
    // `PhantomData::<Ty>`: a translation carrying the type argument as a value.
    ($attrs:expr, $(::)? $(core::marker::)? PhantomData::<$ty:ty> $(,)?) => {
        $crate::WDF_OBJECT_ATTRIBUTES_SET_CONTEXT_TYPE!($attrs, $ty)
    };
    ($attrs:expr, $ty:ty $(,)?) => {
        (*$attrs).ContextTypeInfo = <$ty as $crate::WdfContextType>::type_info().0.UniqueType
    };
}

/// `WDF_OBJECT_ATTRIBUTES_INIT_CONTEXT_TYPE(Attributes, Ty)`: INIT, then SET.
///
/// A C macro's TYPE argument has no function-call spelling, so a translation that reads
/// the call as a function passes the type the only way a value can carry one:
/// `size_of::<UcxFdoContext>()`. That spelling names the same type and is accepted.
#[macro_export]
macro_rules! WDF_OBJECT_ATTRIBUTES_INIT_CONTEXT_TYPE {
    ($attrs:expr, $(::)? $(core::mem::)? size_of::<$ty:ty>() $(,)?) => {
        $crate::WDF_OBJECT_ATTRIBUTES_INIT_CONTEXT_TYPE!($attrs, $ty)
    };
    // `PhantomData::<Ty>`: a translation carrying the type argument as a value.
    ($attrs:expr, $(::)? $(core::marker::)? PhantomData::<$ty:ty> $(,)?) => {
        $crate::WDF_OBJECT_ATTRIBUTES_INIT_CONTEXT_TYPE!($attrs, $ty)
    };
    ($attrs:expr, $ty:ty $(,)?) => {{
        let a = $attrs;
        $crate::WDF_OBJECT_ATTRIBUTES_INIT(a);
        $crate::WDF_OBJECT_ATTRIBUTES_SET_CONTEXT_TYPE!(a, $ty);
    }};
}

/// `WDF_GET_CONTEXT_TYPE_INFO(Ty)`: the type-info global's address, as C's
/// `&WdfObjectContextTypeInfo_<Ty>` (`WdfObjectGetTypedContextWorker(h, ..->UniqueType)`).
#[macro_export]
macro_rules! WDF_GET_CONTEXT_TYPE_INFO {
    ($ty:ty) => {
        (&<$ty as $crate::WdfContextType>::type_info().0) as $crate::PCWDF_OBJECT_CONTEXT_TYPE_INFO
    };
}
