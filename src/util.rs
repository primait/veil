/// HACK! This function is used to generate a struct that gives us quick access
/// to a `&mut core::fmt::Formatter` which is used extensively throughout the `private` module.
///
/// This allows us to design & expose an API that can return `String` directly, but reuses the same
/// code we've already written that writes to a `&mut core::fmt::Formatter` internally, thereby
/// avoiding code duplication from generics.
pub fn give_me_a_formatter<F>(op: F) -> impl core::fmt::Display
where
    F: Fn(&mut core::fmt::Formatter<'_>) -> core::fmt::Result,
{
    struct GiveMeAFormatter<F>(F)
    where
        F: Fn(&mut core::fmt::Formatter<'_>) -> core::fmt::Result;

    impl<F> core::fmt::Display for GiveMeAFormatter<F>
    where
        F: Fn(&mut core::fmt::Formatter<'_>) -> core::fmt::Result,
    {
        #[inline(always)]
        fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            (self.0)(f)
        }
    }

    GiveMeAFormatter(op)
}
