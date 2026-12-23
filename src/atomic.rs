//! Atomic non-max types.

use super::*;

macro_rules! atomic_nonmax {
    ($primitive:ty, $nonmax:ty, $atomic:ty, $atomic_nonmax:ident, $atomic_option_nonmax:ident) => {
        /// An atomic integer that stores a value known not to equal the primitive maximum.
        pub struct $atomic_nonmax($atomic);

        impl $atomic_nonmax {
            /// Creates an atomic non-max integer initialized to `value`.
            #[inline]
            pub const fn new(value: $nonmax) -> Self {
                Self(<$atomic>::new(encode_nonmax!($primitive, $nonmax, value)))
            }

            /// Loads the value from the atomic non-max integer.
            #[inline]
            pub fn load(&self, order: core::sync::atomic::Ordering) -> $nonmax {
                decode_nonmax!($primitive, $nonmax, self.0.load(order))
            }

            /// Stores `value` to the atomic non-max integer.
            #[inline]
            pub fn store(&self, value: $nonmax, order: core::sync::atomic::Ordering) {
                self.0
                    .store(encode_nonmax!($primitive, $nonmax, value), order)
            }

            /// Stores `value` and returns the previous value.
            #[inline]
            pub fn swap(&self, value: $nonmax, order: core::sync::atomic::Ordering) -> $nonmax {
                decode_nonmax!(
                    $primitive,
                    $nonmax,
                    self.0
                        .swap(encode_nonmax!($primitive, $nonmax, value), order)
                )
            }

            /// Stores `new` if the current value equals `current`.
            ///
            /// Returns `Ok(current)` if the exchange succeeds, or `Err(actual)` with the
            /// observed value if it fails.
            #[inline]
            pub fn compare_exchange(
                &self,
                current: $nonmax,
                new: $nonmax,
                success: core::sync::atomic::Ordering,
                failure: core::sync::atomic::Ordering,
            ) -> Result<$nonmax, $nonmax> {
                self.0
                    .compare_exchange(
                        encode_nonmax!($primitive, $nonmax, current),
                        encode_nonmax!($primitive, $nonmax, new),
                        success,
                        failure,
                    )
                    // SAFETY: all stored encodings are nonzero.
                    .map(|value| decode_nonmax!($primitive, $nonmax, value))
                    .map_err(|value| decode_nonmax!($primitive, $nonmax, value))
            }

            /// Weak version of [`compare_exchange`](Self::compare_exchange).
            #[inline]
            pub fn compare_exchange_weak(
                &self,
                current: $nonmax,
                new: $nonmax,
                success: core::sync::atomic::Ordering,
                failure: core::sync::atomic::Ordering,
            ) -> Result<$nonmax, $nonmax> {
                self.0
                    .compare_exchange_weak(
                        encode_nonmax!($primitive, $nonmax, current),
                        encode_nonmax!($primitive, $nonmax, new),
                        success,
                        failure,
                    )
                    // SAFETY: all stored encodings are nonzero.
                    .map(|value| decode_nonmax!($primitive, $nonmax, value))
                    .map_err(|value| decode_nonmax!($primitive, $nonmax, value))
            }

            /// Updates the value with a closure, retrying if another thread changed it.
            #[inline]
            pub fn fetch_update<F>(
                &self,
                set_order: core::sync::atomic::Ordering,
                fetch_order: core::sync::atomic::Ordering,
                mut f: F,
            ) -> Result<$nonmax, $nonmax>
            where
                F: FnMut($nonmax) -> Option<$nonmax>,
            {
                self.0
                    .fetch_update(set_order, fetch_order, |encoded| {
                        let current = decode_nonmax!($primitive, $nonmax, encoded);
                        f(current).map(|value| encode_nonmax!($primitive, $nonmax, value))
                    })
                    // SAFETY: all stored encodings are nonzero.
                    .map(|value| decode_nonmax!($primitive, $nonmax, value))
                    .map_err(|value| decode_nonmax!($primitive, $nonmax, value))
            }

            /// Consumes the value and returns the underlying value.
            #[inline]
            pub fn into_inner(self) -> $nonmax {
                decode_nonmax!($primitive, $nonmax, self.0.into_inner())
            }
        }

        impl Default for $atomic_nonmax {
            fn default() -> Self {
                Self::new(<$nonmax>::ZERO)
            }
        }

        /// An atomic optional non-max integer.
        pub struct $atomic_option_nonmax($atomic);

        impl $atomic_option_nonmax {
            /// Creates an atomic optional non-max integer initialized to `value`.
            #[inline]
            pub const fn new(value: Option<$nonmax>) -> Self {
                Self(<$atomic>::new(encode_option_nonmax!(
                    $primitive, $nonmax, value
                )))
            }

            /// Loads the value from the atomic optional non-max integer.
            #[inline]
            pub fn load(&self, order: core::sync::atomic::Ordering) -> Option<$nonmax> {
                decode_option_nonmax!($primitive, $nonmax, self.0.load(order))
            }

            /// Stores `value` to the atomic optional non-max integer.
            #[inline]
            pub fn store(&self, value: Option<$nonmax>, order: core::sync::atomic::Ordering) {
                self.0
                    .store(encode_option_nonmax!($primitive, $nonmax, value), order)
            }

            /// Stores `value` and returns the previous value.
            #[inline]
            pub fn swap(
                &self,
                value: Option<$nonmax>,
                order: core::sync::atomic::Ordering,
            ) -> Option<$nonmax> {
                decode_option_nonmax!(
                    $primitive,
                    $nonmax,
                    self.0
                        .swap(encode_option_nonmax!($primitive, $nonmax, value), order)
                )
            }

            /// Stores `new` if the current value equals `current`.
            ///
            /// Returns `Ok(current)` if the exchange succeeds, or `Err(actual)` with the
            /// observed value if it fails.
            #[inline]
            pub fn compare_exchange(
                &self,
                current: Option<$nonmax>,
                new: Option<$nonmax>,
                success: core::sync::atomic::Ordering,
                failure: core::sync::atomic::Ordering,
            ) -> Result<Option<$nonmax>, Option<$nonmax>> {
                self.0
                    .compare_exchange(
                        encode_option_nonmax!($primitive, $nonmax, current),
                        encode_option_nonmax!($primitive, $nonmax, new),
                        success,
                        failure,
                    )
                    .map(|value| decode_option_nonmax!($primitive, $nonmax, value))
                    .map_err(|value| decode_option_nonmax!($primitive, $nonmax, value))
            }

            /// Weak version of [`compare_exchange`](Self::compare_exchange).
            #[inline]
            pub fn compare_exchange_weak(
                &self,
                current: Option<$nonmax>,
                new: Option<$nonmax>,
                success: core::sync::atomic::Ordering,
                failure: core::sync::atomic::Ordering,
            ) -> Result<Option<$nonmax>, Option<$nonmax>> {
                self.0
                    .compare_exchange_weak(
                        encode_option_nonmax!($primitive, $nonmax, current),
                        encode_option_nonmax!($primitive, $nonmax, new),
                        success,
                        failure,
                    )
                    .map(|value| decode_option_nonmax!($primitive, $nonmax, value))
                    .map_err(|value| decode_option_nonmax!($primitive, $nonmax, value))
            }

            /// Updates the value with a closure, retrying if another thread changed it.
            #[inline]
            pub fn fetch_update<F>(
                &self,
                set_order: core::sync::atomic::Ordering,
                fetch_order: core::sync::atomic::Ordering,
                mut f: F,
            ) -> Result<Option<$nonmax>, Option<$nonmax>>
            where
                F: FnMut(Option<$nonmax>) -> Option<Option<$nonmax>>,
            {
                self.0
                    .fetch_update(set_order, fetch_order, |encoded| {
                        let current = decode_option_nonmax!($primitive, $nonmax, encoded);
                        f(current).map(|value| encode_option_nonmax!($primitive, $nonmax, value))
                    })
                    .map(|value| decode_option_nonmax!($primitive, $nonmax, value))
                    .map_err(|value| decode_option_nonmax!($primitive, $nonmax, value))
            }

            /// Consumes the value and returns the underlying value.
            #[inline]
            pub fn into_inner(self) -> Option<$nonmax> {
                decode_option_nonmax!($primitive, $nonmax, self.0.into_inner())
            }
        }

        impl Default for $atomic_option_nonmax {
            fn default() -> Self {
                Self::new(None)
            }
        }
    };
}

macro_rules! encode_nonmax {
    ($primitive:ty, $nonmax:ty, $value:expr) => {{
        let value: $nonmax = $value;
        // SAFETY: NonMax is repr(transparent) over NonZero, which has the same
        // layout and bit validity as its primitive, except that zero is invalid.
        unsafe { core::mem::transmute::<$nonmax, $primitive>(value) }
    }};
}

macro_rules! decode_nonmax {
    ($primitive:ty, $nonmax:ty, $encoded:expr) => {{
        let encoded: $primitive = $encoded;
        // SAFETY: this encoding is nonzero because it comes from a valid NonMax
        // or from an atomic value previously written through this type.
        unsafe { core::mem::transmute::<$primitive, $nonmax>(encoded) }
    }};
}

macro_rules! decode_option_nonmax {
    ($primitive:ty, $nonmax:ty, $encoded:expr) => {{
        let encoded: $primitive = $encoded;
        // SAFETY: NonMax is repr(transparent) over `NonZero`. Rust guarantees the
        // Option niche layout for transparent wrappers around NonZero: zero becomes `None`,
        // and every other integer encoding is a valid `NonMax` representation.
        unsafe { core::mem::transmute::<$primitive, Option<$nonmax>>(encoded) }
    }};
}

macro_rules! encode_option_nonmax {
    ($primitive:ty, $nonmax:ty, $value:expr) => {{
        let value: Option<$nonmax> = $value;
        // SAFETY: NonMax is repr(transparent) over `NonZero`. Rust guarantees the
        // Option niche layout for transparent wrappers around NonZero: zero becomes `None`,
        // and every other integer encoding is a valid `NonMax` representation.
        unsafe { core::mem::transmute::<Option<$nonmax>, $primitive>(value) }
    }};
}

#[cfg(target_has_atomic = "8")]
atomic_nonmax!(
    i8,
    NonMaxI8,
    core::sync::atomic::AtomicI8,
    AtomicNonMaxI8,
    AtomicOptionNonMaxI8
);
#[cfg(target_has_atomic = "16")]
atomic_nonmax!(
    i16,
    NonMaxI16,
    core::sync::atomic::AtomicI16,
    AtomicNonMaxI16,
    AtomicOptionNonMaxI16
);
#[cfg(target_has_atomic = "32")]
atomic_nonmax!(
    i32,
    NonMaxI32,
    core::sync::atomic::AtomicI32,
    AtomicNonMaxI32,
    AtomicOptionNonMaxI32
);
#[cfg(target_has_atomic = "64")]
atomic_nonmax!(
    i64,
    NonMaxI64,
    core::sync::atomic::AtomicI64,
    AtomicNonMaxI64,
    AtomicOptionNonMaxI64
);
#[cfg(target_has_atomic = "128")]
atomic_nonmax!(
    i128,
    NonMaxI128,
    core::sync::atomic::AtomicI128,
    AtomicNonMaxI128,
    AtomicOptionNonMaxI128
);
#[cfg(target_has_atomic = "ptr")]
atomic_nonmax!(
    isize,
    NonMaxIsize,
    core::sync::atomic::AtomicIsize,
    AtomicNonMaxIsize,
    AtomicOptionNonMaxIsize
);
#[cfg(target_has_atomic = "8")]
atomic_nonmax!(
    u8,
    NonMaxU8,
    core::sync::atomic::AtomicU8,
    AtomicNonMaxU8,
    AtomicOptionNonMaxU8
);
#[cfg(target_has_atomic = "16")]
atomic_nonmax!(
    u16,
    NonMaxU16,
    core::sync::atomic::AtomicU16,
    AtomicNonMaxU16,
    AtomicOptionNonMaxU16
);
#[cfg(target_has_atomic = "32")]
atomic_nonmax!(
    u32,
    NonMaxU32,
    core::sync::atomic::AtomicU32,
    AtomicNonMaxU32,
    AtomicOptionNonMaxU32
);
#[cfg(target_has_atomic = "64")]
atomic_nonmax!(
    u64,
    NonMaxU64,
    core::sync::atomic::AtomicU64,
    AtomicNonMaxU64,
    AtomicOptionNonMaxU64
);
#[cfg(target_has_atomic = "128")]
atomic_nonmax!(
    u128,
    NonMaxU128,
    core::sync::atomic::AtomicU128,
    AtomicNonMaxU128,
    AtomicOptionNonMaxU128
);
#[cfg(target_has_atomic = "ptr")]
atomic_nonmax!(
    usize,
    NonMaxUsize,
    core::sync::atomic::AtomicUsize,
    AtomicNonMaxUsize,
    AtomicOptionNonMaxUsize
);

#[cfg(test)]
mod atomic_tests {
    use super::*;
    use core::sync::atomic::Ordering;

    #[test]
    fn atomic_nonmax_load_store_compare_exchange_and_update() {
        let zero = NonMaxU8::ZERO;
        let one = NonMaxU8::ONE;
        let atomic = AtomicNonMaxU8::new(zero);

        assert_eq!(atomic.load(Ordering::SeqCst), zero);
        atomic.store(one, Ordering::SeqCst);
        assert_eq!(atomic.swap(zero, Ordering::SeqCst), one);
        assert_eq!(
            atomic.compare_exchange(zero, one, Ordering::SeqCst, Ordering::SeqCst),
            Ok(zero)
        );
        assert_eq!(
            atomic.fetch_update(Ordering::SeqCst, Ordering::SeqCst, |current| {
                (current == one).then_some(NonMaxU8::MAX)
            }),
            Ok(one)
        );
        assert_eq!(atomic.load(Ordering::SeqCst), NonMaxU8::MAX);
    }

    #[test]
    fn atomic_option_nonmax_preserves_none_and_some() {
        let one = NonMaxU8::ONE;
        let atomic = AtomicOptionNonMaxU8::new(None);

        assert_eq!(atomic.load(Ordering::SeqCst), None);
        atomic.store(Some(one), Ordering::SeqCst);
        assert_eq!(atomic.swap(None, Ordering::SeqCst), Some(one));
        assert_eq!(
            atomic.compare_exchange(None, Some(one), Ordering::SeqCst, Ordering::SeqCst),
            Ok(None)
        );
        assert_eq!(
            atomic.fetch_update(Ordering::SeqCst, Ordering::SeqCst, |current| {
                (current == Some(one)).then_some(None)
            }),
            Ok(Some(one))
        );
        assert_eq!(atomic.load(Ordering::SeqCst), None);
    }
}
