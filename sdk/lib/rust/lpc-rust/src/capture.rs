//! The flat PORT_MESSAGE envelope shared by LPC and ALPC. Attributes,
//! data-info entries and handles require their own capture policies.
use core::mem::size_of;

pub(crate) trait Header {
    fn lengths(&self) -> (i16, i16);
}

/// One copied header. A source address carries no lifetime or alignment
/// guarantee and can only be used by a fault-protected copy operation.
pub(crate) struct Snapshot<H> {
    header: H,
    payload: *const u8,
    data: usize,
    total: usize,
}

pub(crate) struct Bounded<H> {
    snapshot: Snapshot<H>,
    extent: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Reject<E> {
    Fault(E),
    Shape,
}

impl<H: Header> Snapshot<H> {
    pub(crate) fn read<E>(
        source: *const u8,
        fetch: impl FnOnce(*const u8) -> Result<H, E>,
    ) -> Result<Self, Reject<E>> {
        let header = fetch(source).map_err(Reject::Fault)?;
        Self::from_header(source, header).ok_or(Reject::Shape)
    }

    /// Validate the original, single captured value even when the syscall
    /// must probe other arguments before reporting a malformed envelope.
    pub(crate) fn from_header(source: *const u8, header: H) -> Option<Self> {
        let (n, total) = header.lengths();
        let data = usize::try_from(n).ok()?;
        let total = usize::try_from(total).ok()?;
        if data > total.checked_sub(size_of::<H>())? || source.addr().checked_add(total).is_none() {
            return None;
        }
        Some(Self {
            header,
            payload: source.wrapping_add(size_of::<H>()),
            data,
            total,
        })
    }

    pub(crate) fn header(&self) -> &H {
        &self.header
    }

    /// The logical message limit can be unaligned. The backing allocation
    /// must also hold the DWORD padding used by the kernel's outbound copy.
    pub(crate) fn bind(self, limit: usize, capacity: usize) -> Option<Bounded<H>> {
        let rounded = (self.data + 3) & !3;
        if self.total > limit
            || self.total > capacity
            || rounded > capacity.checked_sub(size_of::<H>())?
        {
            return None;
        }
        let extent = rounded.max(self.total - size_of::<H>());
        Some(Bounded {
            snapshot: self,
            extent,
        })
    }
}

impl<H> Bounded<H> {
    /// Fetch the exact payload once. Never touch source padding. Only a
    /// successful transfer can yield the header and the padding to zero.
    pub(crate) fn copy<E>(
        self,
        transfer: impl FnOnce(*const u8, usize) -> Result<(), E>,
    ) -> Result<(H, usize, usize), E> {
        let s = self.snapshot;
        if s.data != 0 {
            transfer(s.payload, s.data)?;
        }
        Ok((s.header, s.data, self.extent - s.data))
    }
}

#[cfg(any(test, kani))]
#[repr(C)]
#[derive(Clone, Copy)]
struct Wire<const N: usize>(i16, i16, [u8; N]);
#[cfg(any(test, kani))]
impl<const N: usize> Header for Wire<N> {
    fn lengths(&self) -> (i16, i16) {
        (self.0, self.1)
    }
}

#[cfg(test)]
#[test]
fn flat_lpc_and_alpc_capture() {
    fn exercise<const N: usize>() {
        let h = size_of::<Wire<N>>();
        let mut wire = Wire(3, (h + 3) as i16, [0; N]);
        let src = &raw const wire;
        let Ok(s) = Snapshot::read(src.cast(), |_| Ok::<_, ()>(wire)) else {
            panic!()
        };
        wire.0 = 100;
        let Some(b) = s.bind(h + 3, h + 4) else {
            panic!()
        };
        let result = b.copy(|p, n| {
            assert_eq!(p, src.wrapping_add(1).cast());
            assert_eq!(n, 3);
            Err(7)
        });
        assert!(matches!(result, Err(7)));
        assert!(Snapshot::read(src.cast(), |_| Ok::<_, ()>(wire)).is_err());
        // A longer logical envelope needs more than DWORD padding.
        wire.0 = 3;
        wire.1 = (h + 7) as i16;
        let Ok(s) = Snapshot::read(src.cast(), |_| Ok::<_, ()>(wire)) else {
            panic!()
        };
        let Some(b) = s.bind(h + 7, h + 7) else {
            panic!()
        };
        wire.1 = (h + 3) as i16;
        let result = b.copy::<()>(|p, n| {
            assert_eq!(p, src.wrapping_add(1).cast());
            assert_eq!(n, 3);
            Ok(())
        });
        assert!(matches!(result, Ok((Wire(3, len, _), 3, 4)) if len as usize == h + 7));
        wire.0 = 0;
        let Ok(s) = Snapshot::read(src.cast(), |_| Ok::<_, ()>(wire)) else {
            panic!()
        };
        let Some(b) = s.bind(h + 3, h + 4) else {
            panic!()
        };
        assert!(matches!(b.copy::<()>(|_, _| panic!()), Ok((_, 0, 3))));
        assert!(matches!(
            Snapshot::<Wire<N>>::read(src.cast(), |_| Err(9)),
            Err(Reject::Fault(9))
        ));
    }
    exercise::<20>();
    exercise::<36>();
}

#[cfg(kani)]
#[kani::proof]
fn port_capture_bounds() {
    fn check<const N: usize>() {
        let n: i16 = kani::any();
        let total: i16 = kani::any();
        let limit: u16 = kani::any();
        let capacity: u16 = kani::any();
        let fault: bool = kani::any();
        let h = size_of::<Wire<N>>();
        let hdr = Wire(n, total, [0; N]);
        let bounded = Snapshot::read((&raw const hdr).cast(), |_| Ok::<_, ()>(hdr))
            .ok()
            .and_then(|s| s.bind(limit as usize, capacity as usize));
        let expected = n >= 0
            && i32::from(total) >= h as i32 + i32::from(n)
            && total as u16 <= limit
            && total as u16 <= capacity
            && h + (n as usize).div_ceil(4) * 4 <= capacity as usize;
        assert_eq!(bounded.is_some(), expected);
        if let Some(b) = bounded {
            let result = b.copy(|_, bytes| {
                assert!(bytes == n as usize && h + bytes <= total as usize);
                if fault {
                    Err(1)
                } else {
                    Ok(())
                }
            });
            assert_eq!(result.is_ok(), n == 0 || !fault);
            if let Ok((_, bytes, pad)) = result {
                assert_eq!(bytes + pad, (total as usize - h).max(bytes.div_ceil(4) * 4));
                assert!(h + bytes + pad <= capacity as usize);
            }
        }
    }
    check::<20>();
    check::<36>();
}
