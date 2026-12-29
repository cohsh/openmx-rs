/// Retain the function addresses used only by a separately linked C observer.
macro_rules! Port_retain {
    (@run $Port_main:ident; $($Port_symbols:tt)*) => {{
        unsafe extern "C" {
            fn $Port_main(
                Port_argc: ::core::ffi::c_int,
                Port_argv: *mut *mut ::core::ffi::c_char,
            ) -> ::core::ffi::c_int;
        }
        $crate::Port_observer::Port_retain! { $($Port_symbols)* }
        // Each fixture uses the same C entry signature and the original process arguments.
        unsafe {
            $crate::Port_utility_main::Port_run(|Port_argc, Port_argv| {
                $Port_main(Port_argc, Port_argv)
            })
        }
    }};
    ($($Port_module:ident::{ $($Port_entry:ident),+ $(,)? }),+ $(,)?) => {
        ::std::hint::black_box([$($($Port_module::$Port_entry as *const (),)+)+]);
    };
}
pub(crate) use Port_retain;
