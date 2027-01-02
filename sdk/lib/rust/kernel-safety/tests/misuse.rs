//! Build and link a positive control before checking each compiler rejection.
use std::{fs, process::Command};

#[test]
fn public_ownership_and_view_contracts() {
    let dir = std::env::temp_dir().join(format!("kernel-safety-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let rustc = || {
        let mut cmd = Command::new(std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()));
        cmd.current_dir(&dir).args([
            "--edition=2021",
            "--emit=link",
            "--error-format=short",
            "--color=never",
        ]);
        cmd
    };
    let lib = rustc()
        .args(["--crate-name=kernel_safety", "--crate-type=rlib"])
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/src/lib.rs"))
        .output()
        .unwrap();
    assert!(
        lib.status.success(),
        "{}",
        String::from_utf8_lossy(&lib.stderr)
    );
    for (body, error) in [
        ("static Q: intrusive::SpinList<(),u32> = intrusive::SpinList::new(0); unsafe { Q.with(&mut token, |_, n| *n += 1) }; ke::check(0, false, 1);", None),
        ("static Q: intrusive::SpinList<(),u32> = intrusive::SpinList::new(0); Q.with(&mut token, |_, _| ());", Some("E0133")),
        ("static Q: intrusive::SpinList<(),u32> = intrusive::SpinList::new(0); let _ = Q.head;", Some("E0616")),
        ("static Q: intrusive::SpinList<(),u32> = intrusive::SpinList::new(0); let _ = Q.data;", Some("E0616")),
        ("static Q: intrusive::SpinList<(),u32> = intrusive::SpinList::new(0); let mut saved = None; unsafe { Q.with(&mut token, |_, n| saved = Some(n)) }; drop(saved);", Some("E0521")),
        ("static Q: intrusive::SpinList<(),u32> = intrusive::SpinList::new(0); let mut saved = None; unsafe { Q.with(&mut token, |l, _| saved = Some(l)) }; drop(saved);", Some("E0521")),
        ("static Q: intrusive::SpinList<(),u32> = intrusive::SpinList::new(0); unsafe { Q.with(&mut token, |_, _| drop(token)) };", Some("E0505")),
        ("fn high(mut t: RunToken<'_,token::Interrupt>) { static Q: intrusive::SpinList<(),u32> = intrusive::SpinList::new(0); unsafe { Q.with(&mut t, |_, _| ()) } }", Some("E0277")),
        ("fn shared<T: Sync>() {} shared::<intrusive::SpinList<(),std::rc::Rc<()>>>();", Some("E0277")),
        ("fn local(mut t: RunToken<'_, Passive>) { let q = intrusive::SpinList::<(),_>::new(0); unsafe { q.with(&mut t, |_, _| ()) } }", Some("E0597")),
        ("fn twice(l: &mut intrusive::List<'_, ()>, n: intrusive::Detached<()>) { l.push_back(n); l.push_back(n); }", Some("E0382")),
        ("fn twice(l: &mut intrusive::List<'_, ()>, n: intrusive::Detached<()>) { l.push_front(n); l.push_front(n); }", Some("E0382")),
        ("fn escape(l: &mut intrusive::List<'_, ()>) { let mut saved = None; l.take_first_native(|v| { saved = Some(v); false }); drop(saved); }", Some("E0521")),
        ("fn wrong(l: &mut intrusive::List<'_, u8>, n: intrusive::Detached<u16>) { l.push_back(n); }", Some("E0308")),
        ("fn escape(l: &mut intrusive::List<'_, ()>) { let mut saved = None; l.extract_if(|v| { saved = Some(v); false }, |_| ()); drop(saved); }", Some("E0521")),
        ("fn mutate(l: &mut intrusive::List<'_, ()>) { l.extract_if(|_| true, |n| l.push_back(n)); }", Some("E0501")),
        ("fn claim(p: ddk::PLIST_ENTRY) { let _ = intrusive::Detached::<()>::adopt(p); }", Some("E0133")),
        ("fn send(n: intrusive::Detached<()>) { require_send(n); }", Some("E0277")),
        ("fn dispatch(p: ddk::PIRP) { let _ = native::irp::dispatch(p, 0, |_| native::irp::Done::success()); }", Some("E0133")),
        ("let _ = guard.into_raw(); drop(guard);", Some("E0382")),
        ("token.join_delayed(|_| ());", Some("E0133")),
        ("unsafe { token.join_delayed(|_| ()); token.join_delayed(|_| ()); }", Some("E0382")),
        ("fn wrong(t: RunToken<'_,token::Dispatch>) { unsafe { t.join_delayed(|_| ()); } }", Some("E0599")),
        ("let x = std::rc::Rc::new(1); unsafe { token.join_delayed(move |_| drop(x)); }", Some("E0277")),
        ("unsafe { token.join_delayed(|_| std::rc::Rc::new(1)); }", Some("E0277")),
        ("let n = unsafe { pool.join_name(&[&data]) }.unwrap(); let x = n.units(); let _ = n.into_parts(); drop(x);", Some("E0505")),
        ("let mut saved = None; let _ = unsafe { pool.try_name_with(1, |s| { saved = Some(s); Ok(()) }) };", Some("E0521")),
        ("fn send(x: native::fast_query::FastQuery<usize>) { require_send(x); }", Some("E0277")),
        ("fn twice(l: native::list_owner::SendList<u8>) { l.handoff(); l.handoff(); }", Some("E0382")),
        ("fn overlap(f: &mut u32, p: &mut *mut u8) { let m = native::urb_mdl::MdlSlot::<u8, 1>::new(f,p); *p=core::ptr::null_mut(); drop(m); }", Some("E0506")),
        ("fn twice(x: native::port_capture::Bounded<u8>) { let _=x.copy::<()>(|_,_| Ok(())); let _=x.copy::<()>(|_,_| Ok(())); }", Some("E0382")),
        ("fn send(g: native::loader_resources::LoaderLock<fn(usize)>) { require_send(g); }", Some("E0277")),
        ("let g = native::loader_resources::LoaderLock::enter_section(false, 1u8, |_| (), |_| ()); drop(g); drop(g);", Some("E0382")),
        ("fn send(g: native::loader_resources::HeapBlock<fn(*mut core::ffi::c_void,*mut core::ffi::c_void)>) { require_send(g); }", Some("E0277")),
        ("fn escape<B: native::vad_access::Backend>(b: B) { let mut saved = None; unsafe { native::vad_access::with_live(b, |a| saved = a.search().ok()) }; drop(saved); }", Some("E0521")),
        ("fn mix<B: native::vad_access::Backend>(a: B, b: B) { unsafe { native::vad_access::with_live(a, |x| { if let Ok(p) = x.search() { native::vad_access::with_live(b, |y| { y.insert(p); }); } }); } }", Some("E0521")),
        ("fn reuse<B: native::vad_access::Backend>(a: native::vad_access::Address<'_, B>) { if let Ok(p) = a.search() { a.insert(p); a.insert(p); } }", Some("E0382")),
        ("fn send<B: native::vad_access::Backend>(p: native::vad_access::Position<'_,B>) where B::Cursor: Send { require_send(p); }", Some("E0277")),
        ("fn wrong(s: native::working_set::Shared<'_>) { unsafe { s.remove(std::ptr::null_mut()) }; }", Some("E0599")),
        ("fn wrong(s: native::working_set::Shared<'_>) { unsafe { s.insert(std::ptr::null_mut(), std::ptr::null_mut(), 2) }; }", Some("E0599")),
        ("fn escape(p: native::ws_backend::PEPROCESS) { let mut s = None; unsafe { native::working_set::shared(p, |x| s = Some(x)); } drop(s); }", Some("E0521")),
        ("fn send(x: native::working_set::Exclusive<'_>) { require_send(x); }", Some("E0277")),
        ("fn escape<B: native::pfn_view::Locked>(db: B) { let mut s = None; native::pfn_view::with_pages(db, |p| s = p.frame(1)); drop(s); }", Some("E0521")),
        ("fn stale<B: native::pfn_view::Locked>(page: native::pfn_view::Frame<'_, B>) { page.swap_entry(); }", Some("E0133")),
        ("fn send<B: native::pfn_view::Locked>(page: native::pfn_view::Frame<'_, B>) { require_send(page); }", Some("E0277")),
        ("fn twice<B: native::pfn_view::Locked>(page: native::pfn_view::Frame<'_, B>) { unsafe { page.reference_for_return(); page.reference_for_return(); } }", Some("E0382")),
        ("fn forge() { let _ = native::vad::wide::range::VadRange { first: 1, last: 0 }; }", Some("E0451")),
        ("let (_, h) = unsafe { handles().open(&token, |out| { out.write(std::ptr::dangling_mut()); 0 }) }.unwrap(); let (_, second) = unsafe { handles().open(&token, |out| { out.write(std::ptr::dangling_mut()); 0 }) }.unwrap(); drop(second); let _ = h.into_raw();", None),
        ("assert_eq!(unsafe { IO.with_user_ptr(std::ptr::null_mut::<u32>(), |p| p.read()) }, Err(-7));", None),
        ("let _ = IO.with_user_ptr(std::ptr::null_mut::<u32>(), |p| p.read());", Some("E0133")),
        ("let _ = unsafe { IO.with_user_ptr(std::ptr::null_mut::<bool>(), |p| p.read()) };", Some("E0277")),
        ("let _ = unsafe { IO.with_user_slice(std::ptr::null_mut::<*mut u8>(), 1, |_| Ok(())) };", Some("E0277")),
        ("fn repeat(p: kernel_safety::UserPtr<'_, u32>) { let _ = p.read(); let _ = p.write(1); }", Some("E0382")),
        ("fn repeat(s: kernel_safety::UserSlice<'_, u16>) { let _ = s.write_from(&[]); let _ = s.write_from(&[]); }", Some("E0382")),
        ("fn borrow(p: kernel_safety::UserPtr<'_, u32>) { let _ = *p; }", Some("E0614")),
        ("fn send(s: kernel_safety::UserSlice<'_, u16>) { require_send(s); }", Some("E0277")),
        ("let mut saved = None; let _ = unsafe { IO.with_user_slice(std::ptr::null_mut::<u8>(), 1, |s| { saved = Some(s); Ok(()) }) }; drop(saved);", Some("E0521")),
        ("fn escape(p: kernel_safety::UserPtr<'_, u8>) -> Result<kernel_safety::UserPtr<'_, u8>, i32> { Ok(p) } let _ = unsafe { IO.with_user_ptr(std::ptr::null_mut(), escape) };", Some("E0308")),
        ("let _ = handles().open(&token, |_| -1);", Some("E0133")),
        ("let (_, h) = unsafe { handles().open(&token, |out| { out.write(std::ptr::dangling_mut()); 0 }) }.unwrap(); let _ = h.into_raw(); drop(h);", Some("E0382")),
        ("let (_, h) = unsafe { handles().open(&token, |out| { out.write(std::ptr::dangling_mut()); 0 }) }.unwrap(); require_send(h);", Some("E0277")),
        ("let (_, h) = unsafe { handles().open(&token, |out| { out.write(std::ptr::dangling_mut()); 0 }) }.unwrap(); let _guard = unsafe { token.raise(2) }; drop(h);", Some("E0502")),
        ("let (_, h) = unsafe { handles().open(&token, |out| { out.write(std::ptr::dangling_mut()); 0 }) }.unwrap(); let _guard = unsafe { token.acquire(word) }; drop(h);", Some("E0502")),
        ("let (_, h) = unsafe { handles().open(&token, |out| { out.write(std::ptr::dangling_mut()); 0 }) }.unwrap(); drop(token); drop(h);", Some("E0505")),
        ("fn high(t: RunToken<'_, token::Apc>) { let _ = unsafe { handles().open(&t, |_| -1) }; }", Some("E0308")),
        ("fn high(t: RunToken<'_, token::BelowDispatch>) { let _ = unsafe { handles().open(&t, |_| -1) }; }", Some("E0308")),
        ("fn high(t: RunToken<'_, token::Dispatch>) { let _ = unsafe { handles().open(&t, |_| -1) }; }", Some("E0308")),
        ("let n = kernel_safety::ByteLen::array::<u16>(1).unwrap(); drop(unsafe { pool.try_buffer::<u16>(n) }.unwrap());", None),
        ("let _ = buffer.into_raw(); drop(buffer);", Some("E0382")),
        ("let _ = kernel_safety::ByteLen(2);", Some("E0423")),
        ("let _ = unsafe { pool.try_buffer::<u16>(2usize) };", Some("E0308")),
        ("fn twice(r: kernel_safety::CallbackReply<'_>) { let _ = r.copy::<4>(); let _ = r.copy::<4>(); }", Some("E0382")),
        ("fn send(r: kernel_safety::CallbackReply<'_>) { require_send(r); }", Some("E0277")),
        ("fn escape(p: *mut c_void, size: kernel_safety::ReplySize, read: unsafe extern \"C\" fn(*mut c_void, *mut c_void, u32) -> i32) { let mut saved = None; let _ = unsafe { kernel_safety::CallbackReply::with(p, 4, size, read, |r| { saved = Some(r); Ok(()) }) }; drop(saved); }", Some("E0521")),
        ("fn bad(p: *mut c_void, size: kernel_safety::ReplySize, read: unsafe extern \"C\" fn(*mut c_void, *mut c_void, u32) -> i32) { let _ = kernel_safety::CallbackReply::with(p, 4, size, read, |r| r.copy::<4>()); }", Some("E0133")),
        ("fn send(x: native::gui::LocalOwner<u8>) { require_send(x); }", Some("E0277")),
        ("fn twice(x: native::gui::LocalOwner<u8>) { drop(x); drop(x); }", Some("E0382")),
        ("fn stale(x: native::gui::WindowTicket<'_,u8,usize>, f: unsafe fn(usize) -> *mut u8) { x.revalidate(f); }", Some("E0133")),
        ("fn twice(x: native::forward::Forward<'_>) { let _ = x.pass(); let _ = x.pass(); }", Some("E0382")),
        ("fn bad(x: native::forward::Forward<'_>, dpc: RunToken<'_,token::Dispatch>) { let _ = x.synchronous(dpc); }", Some("E0277")),
        ("fn escape(p: ddk::PIRP, d: ddk::PDEVICE_OBJECT) { let mut saved = None; unsafe { native::forward::with_lower::<()>(d,p,|x| { saved = Some(x); panic!() }) }; drop(saved); }", Some("E0521")),
        ("fn send(x: native::forward::Forward<'_>) { require_send(x); }", Some("E0277")),
        ("fn twice(x: native::irp::Completion) { unsafe { x.complete(0,0); x.complete(0,0); } }", Some("E0382")),
        ("fn defer(x: native::irp::Completion, h: ddk::PLIST_ENTRY) { unsafe { x.defer(h,0); x.complete(0,0); } }", Some("E0382")),
        ("fn send(x: native::irp::Completion) { require_send(x); }", Some("E0277")),
        ("fn twice(w: native::irp::Write<'_>) { let _ = w.accepted(); let _ = w.accepted(); }", Some("E0382")),
        ("fn escape(p: ddk::PIRP) { let mut saved = None; unsafe { native::irp::dispatch(p,0,|r| { saved = Some(r); native::irp::Done::success() }); } drop(saved); }", Some("E0521")),
        ("fn bad<'a>(w: native::irp::Write<'a>) -> native::irp::Done<'a> { native::irp::Done(0, 999, std::marker::PhantomData) }", Some("E0603")),
        ("fn good(w: native::irp::Write<'_>) -> native::irp::Done<'_> { w.accepted() } fn give(l: &mut intrusive::List<'_, ()>, n: intrusive::Detached<()>) { l.push_back(n); }", None),
        ("assert_eq!(unsafe { p.with_units(|s| s[0]) }, Ok(9));", None),
        ("assert_eq!(guard.as_ptr(), object); assert_eq!(name.units(), &[9]);", None),
        ("unsafe { lock.with(&mut token, RunToken::acquire, |v| *v += 1) }; ke::check(0, false, 1);", None),
        ("lock.with(&mut token, RunToken::acquire, |_| ());", Some("E0133")),
        ("let mut saved = None; unsafe { lock.with(&mut token, RunToken::acquire, |v| saved = Some(v)) }; drop(saved);", Some("E0521")),
        ("unsafe { lock.with(&mut token, RunToken::acquire, |_| drop(token)) };", Some("E0505")),
        ("unsafe { lock.with(&mut token, RunToken::acquire, |_| { let _ = &mut token; }) };", Some("E0499")),
        ("require_send(token);", Some("E0277")),
        ("let mut word = 0; require_send(unsafe { token.acquire(&mut word) });", Some("E0277")),
        ("fn can_wait<L: native::token::Waitable>() {} can_wait::<native::token::Dispatch>();", Some("E0277")),
        ("fn shared<T: Sync>() {} shared::<kernel_safety::SpinLock<std::rc::Rc<()>>>();", Some("E0277")),
        ("unsafe { token.with_push_lock(word, Mode::Shared, || ()) }; ddk::finish();", None),
        ("static LOCK: native::locks::FastMutex<u8> = native::locks::FastMutex::new(0); let mut saved = None; unsafe { LOCK.with(&mut token, |v| saved = Some(v)) }; drop(saved);", Some("E0521")),
        ("fn shared<T: Sync>() {} shared::<native::locks::FastMutex<std::rc::Rc<()>>>();", Some("E0277")),
        ("let local = native::locks::FastMutex::new(0); unsafe { local.initialize(|_| ()) };", Some("E0597")),
        ("let local = native::locks::GuardedMutex::new(0); unsafe { local.initialize() };", Some("E0597")),
        ("fn shared<T: Sync>() {} shared::<native::locks::GuardedMutex<std::rc::Rc<()>>>();", Some("E0277")),
        ("static L: native::locks::GuardedMutex<u8> = native::locks::GuardedMutex::new(0); let mut saved = None; unsafe { L.with(&mut token, |v| saved = Some(v)) }; drop(saved);", Some("E0521")),
        ("fn check(mut dpc: RunToken<'_,token::Dispatch>) { static L: native::locks::GuardedMutex<u8> = native::locks::GuardedMutex::new(0); unsafe { L.with(&mut dpc, |_| ()) }; }", Some("E0277")),
        ("static L: PushLock<u8> = PushLock::new(0); unsafe { L.read(&mut token, |x| *x = 1) };", Some("E0594")),
        ("static L: PushLock<u8> = PushLock::new(0); let mut saved = None; unsafe { L.read(&mut token, |v| saved = Some(v)) }; drop(saved);", Some("E0521")),
        ("static L: PushLock<u8> = PushLock::new(0); let mut saved = None; unsafe { L.write(&mut token, |v| saved = Some(v)) }; drop(saved);", Some("E0521")),
        ("static L: PushLock<u8> = PushLock::new(0); unsafe { L.read(&mut token, |_| L.write(&mut token, |_| ())) };", Some("E0499")),
        ("static L: PushLock<u8> = PushLock::new(0); let _ = L.data;", Some("E0616")),
        ("static L: PushLock<u8> = PushLock::new(0); L.write(&mut token, |_| ());", Some("E0133")),
        ("fn shared<T: Sync>() {} shared::<PushLock<std::cell::Cell<u32>>>();", Some("E0277")),
        ("fn shared<T: Sync>() {} shared::<PushLock<std::sync::MutexGuard<'static, u32>>>();", Some("E0277")),
        ("fn check(mut dpc: RunToken<'_,token::Dispatch>) { static L: PushLock<u8> = PushLock::new(0); unsafe { L.read(&mut dpc, |_| ()) }; }", Some("E0277")),
        ("let local = PushLock::new(0); unsafe { local.write(&mut token, |_| ()) };", Some("E0597")),
        ("static L: native::locks::FastList<()> = native::locks::FastList::new(); let _ = L.head;", Some("E0616")),
        ("static L: native::locks::FastList<()> = native::locks::FastList::new(); let mut saved = None; unsafe { L.with(&mut token, |l| saved = Some(l)) }; drop(saved);", Some("E0521")),
        ("fn check(mut dpc: RunToken<'_,token::Dispatch>) { static L: native::locks::FastList<()> = native::locks::FastList::new(); unsafe { L.with(&mut dpc, |_| ()) }; }", Some("E0277")),
        ("fn check(mut t: RunToken<'_,token::BelowDispatch>) { static S: native::saved::SavedProperties = native::saved::SavedProperties::new(); let mut saved = None; unsafe { S.read(&mut t, 0, |_, b| saved = Some(b)) }; drop(saved); }", Some("E0521")),
        ("let mut steps = token.into_waits(); unsafe { steps.step(|_| steps.step(|_| ())) };", Some("E0499")),
        ("let mut steps = token.into_waits(); let mut escaped = None; unsafe { steps.step(|t| escaped = Some(t)) }; drop(escaped);", Some("E0521")),
        ("let steps = token.into_waits(); drop(token);", Some("E0382")),
        ("fn passive(_: RunToken<'_, Passive>) {} fn upgrade(t: RunToken<'_, token::BelowDispatch>) { unsafe { t.into_waits().step(|u| passive(u)) } }", Some("E0308")),
        ("require_send(token.into_waits());", Some("E0277")),
        ("fn from_dpc(t: RunToken<'_, token::Dispatch>) { t.into_waits(); }", Some("E0599")),
        ("fn sample(mut t: RunToken<'_, token::AnyIrql>, p: *mut usize) { unsafe { t.acquire(p) }; }", Some("E0599")),
        ("fn sample(t: RunToken<'_, token::AnyIrql>) { unsafe { t.wait_event(std::ptr::null_mut(), |_| ()) }; }", Some("E0599")),
        ("let _ = unsafe { token::remint_at_ffi_entry::<Passive>() };", Some("E0425")),
        ("token.with_fast_mutex(word, || ());", Some("E0133")),
        ("unsafe { token.with_push_lock(word, Mode::Exclusive, || drop(token)) };", Some("E0505")),
        ("unsafe { token.with_resource(word, Mode::Shared, false, || drop(token)) };", Some("E0505")),
        ("unsafe { token.with_exclusive_resource(word, || drop(token)) };", Some("E0505")),
        ("unsafe { token.with_resource_then(word, Mode::Shared, true, || (), |_| drop(token)) };", Some("E0505")),
        ("unsafe { token.with_spin_lock(word, || drop(token)) };", Some("E0505")),
        ("unsafe { token.with_queued_spin_lock(word, || drop(token)) };", Some("E0505")),
        ("unsafe { token.with_fast_mutex(word, || drop(token)) };", Some("E0505")),
        ("unsafe { token.with_guarded_mutex(word, || drop(token)) };", Some("E0505")),
        ("fn check(mut dpc: RunToken<'_, token::AtMostDispatch>, word: *mut usize) { unsafe { dpc.with_push_lock(word, Mode::Shared, || ()) }; }", Some("E0599")),
        ("fn check(mut dpc: RunToken<'_, token::AtMostDispatch>, word: *mut usize) { unsafe { dpc.with_resource(word, Mode::Exclusive, true, || ()) }; }", Some("E0599")),
        ("fn check(mut dpc: RunToken<'_, token::AtMostDispatch>, word: *mut usize) { unsafe { dpc.with_exclusive_resource(word, || ()) }; }", Some("E0599")),
        ("fn check(mut dpc: RunToken<'_, token::AtMostDispatch>, word: *mut usize) { unsafe { dpc.with_resource_then(word, Mode::Exclusive, true, || (), |_| ()) }; }", Some("E0599")),
        ("fn check(mut dpc: RunToken<'_, token::AtMostDispatch>, word: *mut usize) { unsafe { dpc.with_fast_mutex(word, || ()) }; }", Some("E0599")),
        ("fn check(mut dpc: RunToken<'_, token::AtMostDispatch>, word: *mut usize) { unsafe { dpc.with_guarded_mutex(word, || ()) }; }", Some("E0599")),
        ("fn check(mut isr: RunToken<'_, token::Interrupt>, word: *mut usize) { unsafe { isr.acquire(word) }; }", Some("E0599")),
        ("fn check(mut isr: RunToken<'_, token::Interrupt>, word: *mut usize) { unsafe { isr.with_spin_lock(word, || ()) }; }", Some("E0599")),
        ("fn check(mut isr: RunToken<'_, token::Interrupt>, word: *mut usize) { unsafe { isr.with_queued_spin_lock(word, || ()) }; }", Some("E0599")),
        ("let item = unsafe { kernel_safety::Callback::<usize, _>::new(&pool, 0u8) }.unwrap(); unsafe { item.publish(|_| ()) }; drop(item);", Some("E0382")),
        ("let item = unsafe { kernel_safety::Callback::<usize, _>::new(&pool, 0u8) }.unwrap(); let data = item.payload(); drop(item); dbg!(data);", Some("E0505")),
        ("let _ = unsafe { kernel_safety::Callback::<usize, _>::new(&pool, std::rc::Rc::new(0)) };", Some("E0277")),
        ("let _ = unsafe { kernel_safety::Callback::<usize, _>::new(&pool, &cell) };", Some("E0597")),
        ("let _ = kernel_safety::Callback::<usize, u8>::reclaim(word);", Some("E0133")),
        ("fn duplicate<A: kernel_safety::Account>(entry: kernel_safety::Charge<A>) { drop(entry); drop(entry); }", Some("E0382")),
        ("token.with_permit(word, |_| ());", Some("E0133")),
        ("unsafe { token.with_mutant(word, |_, _| drop(token)) };", Some("E0382")),
        ("fn wait(t: RunToken<'_,token::Dispatch>) { unsafe { t.wait_event(std::ptr::null_mut(), |_| ()) } }", Some("E0599")),
        ("fn wait(t: RunToken<'_,token::AtMostDispatch>) { unsafe { t.with_permit(std::ptr::null_mut(), |_| ()) } }", Some("E0599")),
        ("unsafe { token.with_reports(&std::cell::Cell::new(0u8), |_| ()) };", Some("E0277")),
        ("let mut saved = None; unsafe { token.with_reports(&0usize, |batch| saved = Some(batch)) };", Some("E0521")),
        ("fn duplicate(r: native::dispatcher::Report<u8>) { drop(r); drop(r); }", Some("E0382")),
        ("fn claim(b: &native::dispatcher::Batch<'_,u8>) { let _ = b.try_report(); }", Some("E0133")),
        ("fn page(t: RunToken<'_,token::Dispatch>) { unsafe { t.page_io(std::ptr::null_mut(), false, |_,_,_| 0) }; }", Some("E0599")),
        ("token.page_io(std::ptr::null_mut(), false, |_,_,_| 0);", Some("E0133")),
        ("token.probe_capture_bytes::<4>(std::ptr::null(), 1, 1);", Some("E0133")),
        ("token.probe_write_bytes(std::ptr::null_mut(), 1, 1, || [1u8]);", Some("E0133")),
        ("fn capture(mut t: RunToken<'_,token::Dispatch>) { unsafe { t.probe_capture_bytes::<1>(std::ptr::null(),1,1) }; }", Some("E0599")),
        ("let mut saved = None; unsafe { native::uart::Uart::with(std::ptr::null_mut(), |port| saved = Some(port)) };", Some("E0521")),
        ("fn wrong(mut port: native::uart::Uart<'_>) { port.write(native::uart::Read::LineStatus, 1); }", Some("E0308")),
        ("fn send(port: native::uart::Uart<'_>) { require_send(port); }", Some("E0277")),
        ("native::cpu::CpuCounter::Interrupt.increment();", Some("E0133")),
        ("native::cpu::CpuCounter::SystemCall.sample(std::ptr::null_mut());", Some("E0133")),
        ("token.with_current_cpu(|cpu| cpu.times());", Some("E0133")),
        ("let mut saved = None; unsafe { token.with_current_cpu(|cpu| saved = Some(cpu)) }; drop(saved);", Some("E0521")),
        ("unsafe { token.with_current_cpu(|cpu| require_send(cpu)) };", Some("E0277")),
        ("unsafe { token.with_current_cpu(|_| drop(token)) };", Some("E0505")),
        ("unsafe { token.with_current_cpu(|cpu| cpu.prcb) };", Some("E0616")),
        ("let _ = objects.adopt(object);", Some("E0133")),
        ("let _ = objects.acquire(object);", Some("E0133")),
        ("let _ = pool.capture(p);", Some("E0133")),
        ("*boxed += 1; let moved = boxed; assert_eq!(*moved, 10);", None),
        ("let _ = pool.try_boxed(9u16);", Some("E0133")),
        ("let moved = buffer; assert_eq!(moved.as_ptr(), raw);", None),
        ("let _ = kernel_safety::PoolBuffer::adopt(std::ptr::null_mut::<u8>(), 1, free);", Some("E0133")),
        ("drop(buffer); let _ = buffer.as_ptr();", Some("E0382")),
        ("let _ = *buffer;", Some("E0614")),
        ("require_send(buffer);", Some("E0277")),
        ("drop(boxed); drop(boxed);", Some("E0382")),
        ("require_send(boxed);", Some("E0277")),
        ("let view = &*boxed; drop(boxed); assert_eq!(*view, 9);", Some("E0505")),
        ("let view = &*boxed; *boxed = 3; assert_eq!(*view, 9);", Some("E0502")),
        ("let _ = *guard;", Some("E0614")),
        ("drop(guard); drop(guard);", Some("E0382")),
        ("require_send(guard);", Some("E0277")),
        ("require_send(name);", Some("E0277")),
        ("name.units()[0] = 2;", Some("E0594")),
        ("let _ = name.into_parts(); drop(name);", Some("E0382")),
        ("let text = name.units(); drop(name); assert_eq!(text[0], 9);", Some("E0505")),
        ("let text = name.units(); let _ = name.into_parts(); assert_eq!(text[0], 9);", Some("E0505")),
        ("let _ = p.with_units(|s| s.len());", Some("E0133")),
        ("let _ = unsafe { p.with_units(|s| s[0] = 0) };", Some("E0594")),
        ("let mut saved = None; unsafe { p.with_units(|s| saved = Some(s)) }.unwrap(); drop(saved);", Some("E0521")),
        // An identity closure produces an uncoded lifetime diagnostic. A named
        // function ties the output to the input and tests the same escape
        // against the callback's independent result type.
        ("fn view(s: &[u16]) -> &[u16] { s } let _ = unsafe { p.with_units(view) };", Some("E0308")),
    ] {
        fs::write(dir.join("client.rs"), format!(r#"
            #[path = "{native}"]
            mod native;
            use native::{{base, bugcodes, constants, ddk, driver_ddk, guards, inline, intrusive, ke, probe, locks::{{Mode, PushLock}}, token::{{self, Passive, RunToken}}}};
            use kernel_safety::{{ObjectReferences, TaggedPool}};
            use std::ffi::c_void;
            extern "C" fn rejected(_: *mut c_void, _: *mut c_void, _: u32) -> i32 {{ -7 }}
            const IO: kernel_safety::UserBuffers = kernel_safety::UserBuffers {{ capture: rejected, publish: rejected }};
            fn handles<'b>() -> kernel_safety::KernelHandles<RunToken<'b,Passive>> {{
                extern "system" fn close(_: *mut c_void) -> i32 {{ 0 }}
                kernel_safety::KernelHandles {{ is_kernel: |_| true, current_irql: |_| ke::KeGetCurrentIrql(), close }}
            }}
            fn require_send<T: Send>(_: T) {{}}
            extern "system" fn allocate(_: u32, bytes: usize, _: u32) -> *mut c_void {{
                assert_eq!(bytes, 2);
                Box::into_raw(Box::new(0u16)).cast()
            }}
            unsafe extern "system" fn free(p: *mut c_void, _: u32) {{
                drop(Box::from_raw(p.cast::<u16>()));
            }}
            fn main() {{
                ke::enter(0);
                unsafe {{ token::with_token::<Passive, _>(client) }}
            }}
            fn client(mut token: RunToken<'_, Passive>) {{
                let data = [9u16];
                let p = kernel_safety::UnicodeParts {{ buffer: data.as_ptr(), length: 2, maximum_length: 2 }};
                let pool = TaggedPool {{ kind: 1, tag: 1, allocate, free }};
                let name = unsafe {{ pool.capture(p) }}.unwrap();
                let mut boxed = unsafe {{ pool.try_boxed(9u16) }}.unwrap();
                let raw = allocate(1, 2, 1).cast::<u16>();
                let buffer = unsafe {{ kernel_safety::PoolBuffer::adopt(raw, 1, free) }}.unwrap();
                let objects = ObjectReferences {{ reference: |_| {{}}, dereference: |_| {{}} }};
                let mut value = 0u8;
                let object = std::ptr::addr_of_mut!(value);
                let guard = unsafe {{ objects.acquire(object) }}.unwrap();
                ke::enter(0);
                let lock = kernel_safety::SpinLock::new(0u8);
                let mut cell = 0usize;
                let word = &raw mut cell;
                ddk::start(ddk::PUSH_SHARED, word, 0, false, true);
                {body}
            }}"#, native = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/native/mod.rs"))).unwrap();
        let build = rustc().args(["--extern", "kernel_safety=libkernel_safety.rlib", "client.rs"]).output().unwrap();
        let diagnostic = String::from_utf8_lossy(&build.stderr);
        if let Some(code) = error {
            assert!(
                !build.status.success() && diagnostic.contains(&format!("error[{code}]")),
                "expected {code} for {body}: {diagnostic}"
            );
        } else {
            assert!(build.status.success(), "{diagnostic}");
            assert!(Command::new(dir.join(format!("client{}", std::env::consts::EXE_SUFFIX))).status().unwrap().success());
        }
    }
    fs::remove_dir_all(dir).unwrap();
}
