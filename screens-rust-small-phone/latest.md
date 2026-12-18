# screens-rust-small-phone: success

- commit: b4475ee7c561773dac005dc83be80f07186b9df0
- ref: rust
- run: https://github.com/plentysoftware/plenty-refuel/actions/runs/50245239509
- time: 2026-12-18T08:37:32Z

## Errors
```
```
## End of the log
```
Note: Some input files use or override a deprecated API.
Note: Recompile with -Xlint:deprecation for details.

> Task :shell-map:compileDebugKotlin NO-SOURCE
> Task :shell:bundleLibCompileToJarDebug
> Task :shell-map:compileDebugJavaWithJavac
> Task :shell-map:bundleLibCompileToJarDebug
> Task :app:mergeDebugAssets
> Task :app:compileDebugKotlin NO-SOURCE
> Task :app:compileDebugJavaWithJavac
> Task :app:compressDebugAssets
> Task :app:generateDebugGlobalSynthetics
> Task :app:compressDebugJavaRes NO-SOURCE
> Task :shell:compressDebugJavaRes NO-SOURCE
> Task :shell-map:compressDebugJavaRes NO-SOURCE
> Task :app:mergeDebugJavaResource
> Task :app:desugarDebugFileDependencies
> Task :shell-map:bundleLibRuntimeToDirDebug
> Task :app:checkDebugDuplicateClasses
> Task :shell:writeDebugAarMetadata
> Task :shell:bundleLibRuntimeToDirDebug
> Task :shell-map:writeDebugAarMetadata
> Task :app:checkDebugAarMetadata
> Task :app:mapDebugSourceSetPaths
> Task :app:compileDebugNavigationResources
> Task :app:createDebugCompatibleScreenManifests
> Task :app:extractDeepLinksDebug
> Task :shell:extractDeepLinksDebug

> Task :shell:processDebugManifest
/home/runner/work/plenty-refuel/plenty-refuel/plenty-core/crates/plenty-shell/android/src/main/AndroidManifest.xml:95:9-96:96 Warning:
	activity#com.journeyapps.barcodescanner.CaptureActivity@android:screenOrientation was tagged at AndroidManifest.xml:95 to replace other declarations but no other declaration present

> Task :shell-map:extractDeepLinksDebug
> Task :shell-map:processDebugManifest
> Task :app:mergeDebugResources

> Task :app:processDebugMainManifest
/home/runner/work/plenty-refuel/plenty-refuel/android/app/src/main/AndroidManifest.xml:23:37-70 Warning:
	android:extractNativeLibs should not be specified in this source AndroidManifest.xml file. See https://d.android.com/guide/topics/manifest/application-element#extractNativeLibs for more information.
The AGP Upgrade Assistant can remove the attribute from the AndroidManifest.xml file and update the build file accordingly. See https://d.android.com/studio/build/agp-upgrade-assistant for more information.
/home/runner/work/plenty-refuel/plenty-refuel/android/app/src/debug/AndroidManifest.xml Warning:
	uses-permission#android.permission.ACCESS_BACKGROUND_LOCATION was tagged at AndroidManifest.xml:0 to remove other declarations but no other declaration present
/home/runner/work/plenty-refuel/plenty-refuel/android/app/src/debug/AndroidManifest.xml Warning:
	uses-permission#android.permission.READ_CONTACTS was tagged at AndroidManifest.xml:0 to remove other declarations but no other declaration present
/home/runner/work/plenty-refuel/plenty-refuel/android/app/src/debug/AndroidManifest.xml Warning:
	uses-permission#android.permission.READ_EXTERNAL_STORAGE was tagged at AndroidManifest.xml:0 to remove other declarations but no other declaration present
/home/runner/work/plenty-refuel/plenty-refuel/android/app/src/debug/AndroidManifest.xml Warning:
	uses-permission#android.permission.REQUEST_IGNORE_BATTERY_OPTIMIZATIONS was tagged at AndroidManifest.xml:0 to remove other declarations but no other declaration present

> Task :app:processDebugManifest
> Task :shell:mapDebugSourceSetPaths
> Task :app:processDebugManifestForPackage
> Task :shell:compileDebugLibraryResources
> Task :shell-map:mapDebugSourceSetPaths
> Task :shell-map:compileDebugLibraryResources
> Task :app:mergeDebugJniLibFolders
> Task :shell:mergeDebugJniLibFolders
> Task :shell:mergeDebugNativeLibs NO-SOURCE
> Task :shell:copyDebugJniLibsProjectOnly
> Task :shell-map:mergeDebugJniLibFolders
> Task :shell-map:mergeDebugNativeLibs NO-SOURCE
> Task :shell-map:copyDebugJniLibsProjectOnly
> Task :app:mergeDebugNativeLibs
> Task :app:processDebugResources

> Task :app:stripDebugDebugSymbols
Unable to strip the following libraries, packaging them as they are: libmaplibre.so, libplenty_refuel.so. Run with --info option to learn more.

> Task :app:dexBuilderDebug
> Task :app:mergeProjectDexDebug
> Task :app:mergeExtDexDebug
> Task :app:validateSigningDebug
> Task :app:writeDebugAppMetadata
> Task :app:writeDebugSigningConfigVersions
> Task :shell:stripDebugDebugSymbols NO-SOURCE
> Task :shell:checkDebugAarMetadata
> Task :shell:copyDebugJniLibsProjectAndLocalJars
> Task :app:mergeLibDexDebug
> Task :shell:extractDebugAnnotations
> Task :shell:extractDeepLinksForAarDebug
> Task :shell:mergeDebugGeneratedProguardFiles
> Task :shell:mergeDebugConsumerProguardFiles
> Task :shell:prepareDebugArtProfile
> Task :shell:prepareLintJarForPublish
> Task :shell:mergeDebugJavaResource
> Task :shell:syncDebugLibJars
> Task :shell:bundleDebugAar
> Task :shell:assembleDebug
> Task :shell-map:stripDebugDebugSymbols NO-SOURCE
> Task :shell-map:extractDebugAnnotations
> Task :shell-map:extractDeepLinksForAarDebug
> Task :shell-map:mergeDebugGeneratedProguardFiles
> Task :shell-map:mergeDebugConsumerProguardFiles
> Task :shell-map:prepareDebugArtProfile
> Task :shell-map:checkDebugAarMetadata
> Task :shell-map:prepareLintJarForPublish
> Task :shell-map:copyDebugJniLibsProjectAndLocalJars
> Task :shell-map:mergeDebugJavaResource
> Task :shell-map:syncDebugLibJars
> Task :shell-map:bundleDebugAar
> Task :shell-map:assembleDebug
> Task :app:packageDebug
> Task :app:createDebugApkListingFileRedirect
> Task :app:assembleDebug
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_5-1797577695579.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-refuel/plenty-refuel/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 25s
91 actionable tasks: 91 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
made-up person seeded and screenshots allowed (files/rust: 2 files)
163 screenshots, 0 problems: out/report.md
```
