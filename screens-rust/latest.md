# screens-rust: failure

- commit: eab4c67a6a0dfc418243e29028f4adafd5ca283c
- ref: rust
- run: https://github.com/plentysoftware/plenty-refuel/actions/runs/50244477283
- time: 2026-12-18T07:02:01Z

## Errors
```
error: failed to run custom build command for `plenty-refuel v0.22.0 (/home/runner/work/plenty-refuel/plenty-refuel/crates/app)`

Caused by:
  process didn't exit successfully: `/home/runner/work/plenty-refuel/plenty-refuel/crates/app/target/release/build/plenty-refuel/a0ecb3085890a9c5/out/build_script_build` (exit status: 1)
  --- stderr
--
  error: Cannot override property 'w-delete'
      --> /home/runner/work/plenty-refuel/plenty-refuel/crates/app/ui/refuel.slint:324:26
       |
   324 |     in property <string> w-delete: "Delete";
       |                          ^^^^^^^^
```
## End of the log
```
7 made-up records in seed
warning: Environment variable `ANDROID_NDK_HOME = "/usr/local/lib/android/sdk/ndk/30.0.16248370"` doesn't match `ANDROID_NDK_ROOT = "/usr/local/lib/android/sdk/ndk/27.3.13750724"`
    Building x86_64 (x86_64-linux-android)
    Updating crates.io index
     Locking 636 packages to highest compatible versions
      Adding crypto-common v0.1.6 (available: v0.1.7)
      Adding icu_collections v2.3.0 (available: v2.4.0)
      Adding icu_decimal v2.3.0 (available: v2.4.0)
      Adding icu_decimal_data v2.3.0 (available: v2.4.0)
      Adding icu_locale_fallback v2.3.0 (available: v2.4.0)
      Adding icu_locale_fallback_data v2.3.0 (available: v2.4.0)
      Adding icu_normalizer v2.3.0 (available: v2.4.0)
      Adding icu_normalizer_data v2.3.0 (available: v2.4.0)
      Adding icu_plurals v2.3.0 (available: v2.4.0)
      Adding icu_plurals_data v2.3.0 (available: v2.4.0)
      Adding icu_properties v2.3.0 (available: v2.4.0)
      Adding icu_properties_data v2.3.0 (available: v2.4.0)
      Adding icu_segmenter v2.3.0 (available: v2.4.0)
      Adding icu_segmenter_data v2.3.0 (available: v2.4.0)
      Adding jiff v0.2.46 (available: v1.1.1)
 Downloading crates ...
  Downloaded android-activity v0.6.2
  Downloaded field-offset v0.3.7
  Downloaded kurbo v0.13.2
  Downloaded toml_edit v0.25.22+spec-1.1.0
  Downloaded zip v9.10.0
   Compiling toml_edit v0.25.22+spec-1.1.0
   Compiling kurbo v0.13.2
   Compiling field-offset v0.3.7
   Compiling const-field-offset-macro v0.2.1 (/home/runner/work/plenty-refuel/slint/helper_crates/const-field-offset/macro)
   Compiling proc-macro-crate v3.5.0
   Compiling num_enum_derive v0.7.6
   Compiling svgtypes v0.16.2
   Compiling i-slint-compiler v1.20.0 (/home/runner/work/plenty-refuel/slint/internal/compiler)
   Compiling usvg v0.50.0
   Compiling num_enum v0.7.6
   Compiling const-field-offset v0.2.1 (/home/runner/work/plenty-refuel/slint/helper_crates/const-field-offset)
   Compiling plenty-crypto v0.31.2 (/home/runner/work/plenty-refuel/plenty-refuel/plenty-core/crates/plenty-crypto)
   Compiling resvg v0.50.0
   Compiling i-slint-common v1.20.0 (/home/runner/work/plenty-refuel/slint/internal/common)
   Compiling plenty-model v0.31.2 (/home/runner/work/plenty-refuel/plenty-refuel/plenty-core/crates/plenty-model)
   Compiling android-activity v0.6.2
   Compiling vtable-macro v0.5.2 (/home/runner/work/plenty-refuel/slint/helper_crates/vtable/macro)
   Compiling vtable v0.5.2 (/home/runner/work/plenty-refuel/slint/helper_crates/vtable)
   Compiling ndk v0.9.0
   Compiling i-slint-renderer-skia v1.20.0 (/home/runner/work/plenty-refuel/slint/internal/renderers/skia)
   Compiling i-slint-core-macros v1.20.0 (/home/runner/work/plenty-refuel/slint/internal/core-macros)
   Compiling i-slint-backend-android-activity v1.20.0 (/home/runner/work/plenty-refuel/slint/internal/backends/android-activity)
   Compiling ureq v3.6.0
   Compiling i-slint-core v1.20.0 (/home/runner/work/plenty-refuel/slint/internal/core)
   Compiling plenty-protocol v0.31.2 (/home/runner/work/plenty-refuel/plenty-refuel/plenty-core/crates/plenty-protocol)
   Compiling plenty-sync v0.31.2 (/home/runner/work/plenty-refuel/plenty-refuel/plenty-core/crates/plenty-sync)
   Compiling accesskit_android v0.9.1 (/home/runner/work/plenty-refuel/plenty-refuel/plenty-core/vendor/accesskit_android-0.9.1)
   Compiling plenty-pdf v0.31.2 (/home/runner/work/plenty-refuel/plenty-refuel/plenty-core/crates/plenty-pdf)
warning: i-slint-backend-android-activity@1.20.0: ANDROID_BUILD_TOOLS_VERSION environment variable is not set, using '37.0.0'.
   Compiling i-slint-backend-selector v1.20.0 (/home/runner/work/plenty-refuel/slint/internal/backends/selector)
   Compiling zip v9.10.0
   Compiling plenty-ui v0.31.2 (/home/runner/work/plenty-refuel/plenty-refuel/plenty-core/crates/plenty-ui)
   Compiling slint-build v1.20.0 (/home/runner/work/plenty-refuel/slint/api/rs/build)
   Compiling plenty-store v0.31.2 (/home/runner/work/plenty-refuel/plenty-refuel/plenty-core/crates/plenty-store)
   Compiling refuel v0.22.0 (/home/runner/work/plenty-refuel/plenty-refuel/crates/refuel)
   Compiling plenty-audio v0.31.2 (/home/runner/work/plenty-refuel/plenty-refuel/plenty-core/crates/plenty-audio)
   Compiling plenty-refuel v0.22.0 (/home/runner/work/plenty-refuel/plenty-refuel/crates/app)
   Compiling slint-macros v1.20.0 (/home/runner/work/plenty-refuel/slint/api/rs/macros)
   Compiling plenty-backup v0.31.2 (/home/runner/work/plenty-refuel/plenty-refuel/plenty-core/crates/plenty-backup)
   Compiling slint v1.20.0 (/home/runner/work/plenty-refuel/slint/api/rs/slint)
   Compiling refuel-logic v0.22.0 (/home/runner/work/plenty-refuel/plenty-refuel/crates/logic)
   Compiling plenty-shell v0.31.2 (/home/runner/work/plenty-refuel/plenty-refuel/plenty-core/crates/plenty-shell)
error: failed to run custom build command for `plenty-refuel v0.22.0 (/home/runner/work/plenty-refuel/plenty-refuel/crates/app)`

Caused by:
  process didn't exit successfully: `/home/runner/work/plenty-refuel/plenty-refuel/crates/app/target/release/build/plenty-refuel/a0ecb3085890a9c5/out/build_script_build` (exit status: 1)
  --- stderr
  warning: The property 'rotation-angle' has been deprecated: Please use 'transform-rotation' instead
      --> /home/runner/work/plenty-refuel/plenty-refuel/plenty-core/crates/plenty-ui/ui/plenty.slint:5898:175
       |
  5898 | ...px; height: 16px; y: (parent.height - self.height) / 2; rotation-angle: 90deg; accessible-role: none; }
       |                                                            ^^^^^^^^^^^^^^
       |
  warning: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
      --> /home/runner/work/plenty-refuel/plenty-refuel/plenty-core/crates/plenty-ui/ui/plenty.slint:5971:13
       |
  5971 |             viewport-height: rows.preferred-height;
       |             ^^^^^^^^^^^^^^^
  error: Cannot override property 'w-delete'
      --> /home/runner/work/plenty-refuel/plenty-refuel/crates/app/ui/refuel.slint:324:26
       |
   324 |     in property <string> w-delete: "Delete";
       |                          ^^^^^^^^
  ["/home/runner/work/plenty-refuel/plenty-refuel/plenty-core/crates/plenty-ui/ui/plenty.slint:5898: The property 'rotation-angle' has been deprecated: Please use 'transform-rotation' instead", "/home/runner/work/plenty-refuel/plenty-refuel/plenty-core/crates/plenty-ui/ui/plenty.slint:5971: The property 'viewport-height' has been deprecated: Please use 'content-height' instead", "/home/runner/work/plenty-refuel/plenty-refuel/crates/app/ui/refuel.slint:324: Cannot override property 'w-delete'"]
warning: build failed, waiting for other jobs to finish...
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install x86_64-linux-android
```
