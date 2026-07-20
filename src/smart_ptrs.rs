use std::alloc::Layout;
use std::cell::RefCell;
use std::marker::PhantomData;
use std::num::NonZeroUsize;
use std::ops::Deref;
use std::ptr::{addr_of, NonNull};
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering::SeqCst;
use std::thread::available_parallelism;

use fast_smr::smr;
use fast_smr::smr::{Reclaimer, ThreadContext};

pub(crate) static RECLAIMER: Reclaimer = Reclaimer::new();

thread_local! {
    pub(crate) static CTX: RefCell<ThreadContext<'static>> = RefCell::new(
        RECLAIMER.get_ctx(available_parallelism().map_or(8usize, NonZeroUsize::get)));
}

pub struct Guard<'a, T> {
    pub(crate) guard: smr::Guard<'a, ArcInner<T>>,
}

impl<'a, T> Guard<'a, T> {
    pub(crate) fn inner_ptr(this: &Self) -> *const ArcInner<T> { panic!("STUB: not implemented") }
    pub(crate) fn data_ptr(this: &Self) -> *const T { panic!("STUB: not implemented") }
}

impl<'a, T> Deref for Guard<'a, T> {
    type Target = T;

    fn deref(&self) -> &Self::Target { panic!("STUB: not implemented") }
}

pub struct Arc<T> {
    pub(crate) ptr: NonNull<ArcInner<T>>,
    pub(crate) phantom: PhantomData<ArcInner<T>>,
}

impl<T> Arc<T> {
    
    pub fn new(data: T) -> Self { panic!("STUB: not implemented") }

    pub unsafe fn get_mut_unchecked(this: &mut Self) -> &mut T { panic!("STUB: not implemented") }

    pub unsafe fn from_raw(ptr: *const T) -> Self { panic!("STUB: not implemented") }

    pub fn ref_count(this: &Arc<T>) -> usize { panic!("STUB: not implemented") }

    pub(crate) fn inner_ptr(this: &Self) -> *const ArcInner<T> { panic!("STUB: not implemented") }
    pub(crate) fn data_ptr(this: &Self) -> *const T { panic!("STUB: not implemented") }
}

impl<T> Clone for Arc<T> {
    fn clone(&self) -> Self { panic!("STUB: not implemented") }
}

impl<T> Deref for Arc<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target { panic!("STUB: not implemented") }
}

impl<T> Drop for Arc<T> {
    fn drop(&mut self) { panic!("STUB: not implemented") }
}

impl<'a, T> From<&Guard<'a, T>> for Arc<T> {
    fn from(value: &Guard<'a, T>) -> Self { panic!("STUB: not implemented") }
}

impl<'a, T> From<&Arc<T>> for Guard<'a, T> {
    fn from(value: &Arc<T>) -> Self { panic!("STUB: not implemented") }
}

pub(crate) unsafe fn find_inner_ptr<T>(ptr: *const T) -> *const ArcInner<T> { panic!("STUB: not implemented") }

fn padding_needed_for(layout: &Layout, align: usize) -> usize { panic!("STUB: not implemented") }

#[repr(C)]
pub(crate) struct ArcInner<T> {
    pub(crate) birth_epoch: u64,
    pub(crate) ref_count: AtomicUsize,
    pub(crate) data: T,
}

impl<T> ArcInner<T> {
    pub(crate) fn new(data: T) -> *mut Self { panic!("STUB: not implemented") }

    pub(crate) unsafe fn increment(ptr: *mut Self) { panic!("STUB: not implemented") }

    pub(crate) unsafe fn delayed_decrement(ptr: *mut ArcInner<T>) { panic!("STUB: not implemented") }

    unsafe fn decrement(ptr: *mut u8, _layout: Layout) { panic!("STUB: not implemented") }
}

impl<T> From<&Arc<T>> for NonNull<T> {
    fn from(value: &Arc<T>) -> Self { panic!("STUB: not implemented") }
}

impl<'a, T> From<&Guard<'a, T>> for NonNull<T> {
    fn from(value: &Guard<'a, T>) -> Self { panic!("STUB: not implemented") }
}

#[cfg(test)]
mod tests {
    use crate::{Arc, Guard};

    #[test]
    fn basic_test() {
        let x = Arc::new(55usize);
        assert_eq!(*x, 55);
        assert_eq!(Arc::ref_count(&x), 1);
        let y = Guard::from(&x);
        assert_eq!(*x, *y);
        drop(x);
        assert_eq!(*y, 55);
        drop(y);
    }
}
