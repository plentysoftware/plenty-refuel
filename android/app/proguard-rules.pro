# The classes Android or Rust find by name (the release build's R8 must keep them): plenty-shell's (the map's too),
# and the manifest's own (the widgets).
-keep class org.plentysoftware.shell.** { *; }
-keep class org.plentysoftware.refuel.** { *; }
-keepclasseswithmembernames class * { native <methods>; }
-dontwarn androidx.activity.result.contract.ActivityResultContract
