# household: success

- commit: e76c21b3f4f46c05fdb3a5bb22f267dc2b19bb36
- ref: main
- run: https://github.com/plentysoftware/plenty-plants/actions/runs/52526756653
- time: 2026-12-29T13:27:04Z

## Errors
```
```
## End of the log
```
> Task :shell:parseDebugLocalResources
> Task :app:generateDebugRFile
> Task :shell:generateDebugRFile
> Task :shell:javaPreCompileDebug
> Task :shell:compileDebugKotlin NO-SOURCE

> Task :shell:compileDebugJavaWithJavac
Note: Some input files use or override a deprecated API.
Note: Recompile with -Xlint:deprecation for details.

> Task :app:javaPreCompileDebug
> Task :app:generateDebugAssets UP-TO-DATE
> Task :shell:generateDebugAssets UP-TO-DATE
> Task :shell:mergeDebugAssets
> Task :shell:bundleLibCompileToJarDebug
> Task :app:mergeDebugAssets
> Task :app:compileDebugKotlin NO-SOURCE
> Task :app:compileDebugJavaWithJavac
> Task :app:compressDebugAssets
> Task :app:generateDebugGlobalSynthetics
> Task :app:compressDebugJavaRes NO-SOURCE
> Task :shell:compressDebugJavaRes NO-SOURCE
> Task :app:mergeDebugJavaResource
> Task :app:checkDebugDuplicateClasses
> Task :app:desugarDebugFileDependencies
> Task :shell:bundleLibRuntimeToDirDebug
> Task :app:mergeExtDexDebug
> Task :shell:writeDebugAarMetadata
> Task :app:checkDebugAarMetadata
> Task :app:mapDebugSourceSetPaths
> Task :app:compileDebugNavigationResources
> Task :app:mergeDebugResources
> Task :app:createDebugCompatibleScreenManifests
> Task :app:extractDeepLinksDebug
> Task :shell:extractDeepLinksDebug
> Task :app:mergeLibDexDebug
> Task :shell:mapDebugSourceSetPaths
> Task :shell:compileDebugLibraryResources

> Task :shell:processDebugManifest
/home/runner/work/plenty-plants/plenty-plants/.household/plenty-connect/app/plenty-core/crates/plenty-shell/android/src/main/AndroidManifest.xml:139:9-140:96 Warning:
	activity#com.journeyapps.barcodescanner.CaptureActivity@android:screenOrientation was tagged at AndroidManifest.xml:139 to replace other declarations but no other declaration present

> Task :app:mergeDebugJniLibFolders

> Task :app:processDebugMainManifest
/home/runner/work/plenty-plants/plenty-plants/.household/plenty-connect/app/android/app/src/main/AndroidManifest.xml:7:86-119 Warning:
	android:extractNativeLibs should not be specified in this source AndroidManifest.xml file. See https://d.android.com/guide/topics/manifest/application-element#extractNativeLibs for more information.
The AGP Upgrade Assistant can remove the attribute from the AndroidManifest.xml file and update the build file accordingly. See https://d.android.com/studio/build/agp-upgrade-assistant for more information.

> Task :app:processDebugManifest
> Task :shell:mergeDebugJniLibFolders
> Task :app:processDebugManifestForPackage
> Task :shell:mergeDebugNativeLibs NO-SOURCE
> Task :shell:copyDebugJniLibsProjectOnly
> Task :app:mergeDebugNativeLibs

> Task :app:stripDebugDebugSymbols
Unable to strip the following libraries, packaging them as they are: libplenty_connect.so. Run with --info option to learn more.

> Task :app:validateSigningDebug
> Task :app:writeDebugAppMetadata
> Task :app:writeDebugSigningConfigVersions
> Task :shell:checkDebugAarMetadata
> Task :shell:stripDebugDebugSymbols NO-SOURCE
> Task :shell:copyDebugJniLibsProjectAndLocalJars
> Task :shell:extractDebugAnnotations
> Task :shell:extractDeepLinksForAarDebug
> Task :shell:mergeDebugGeneratedProguardFiles
> Task :shell:mergeDebugConsumerProguardFiles
> Task :shell:prepareDebugArtProfile
> Task :shell:prepareLintJarForPublish
> Task :shell:mergeDebugJavaResource
> Task :app:processDebugResources
> Task :shell:syncDebugLibJars
> Task :app:dexBuilderDebug
> Task :app:mergeProjectDexDebug
> Task :shell:bundleDebugAar
> Task :shell:assembleDebug

> Task :app:packageDebug
There are no .so files available to package in the APK for armeabi-v7a.
There are no .so files available to package in the APK for arm64-v8a.

> Task :app:createDebugApkListingFileRedirect
> Task :app:assembleDebug
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_4-1798550089310.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-plants/plenty-plants/.household/plenty-connect/app/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 17s
63 actionable tasks: 63 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
- screenshots allowed in org.plentysoftware.plants.debug before its first start (run-as)
Screen: normal, 1080x2400, text 1x (set up by the workflow)

## Plenty Connect app first

- screenshots allowed in org.plentysoftware.connect.debug before its first start (run-as)

## light

- light: tab Scan: opened Diagnose a plant. Work out what's wrong and how to fix it
- light: tab Tools: opened Pet and kid safety
- Settings > Plenty Connect: opened a new screen
- Settings > Plenty Connect > Join Plenty Connect: opened a new screen
- Settings > Plenty Connect > Join Plenty Connect > Yes, use Plenty Connect: opened a new screen

## Scenarios (checked on the server)

- first install, after the Plenty Connect app: {"devices": [["s1:FZ5ZgnEjit0ugNJPEDW-E9Dc4AN9dIWB-6b9MyiapdlkxUfwAg", "dev_EBKSbdxH.", "removed", null], ["s1:_wM76e1xOujuyBjcfSiwP2WVzEB1b2bKYewSc4-C6RsLSNoxKgg", "dev_AT561dQK.", "on", null], ["s1:48NYkLRH5zuAZpEPeXIeViNugdtnNtxYbS65oKZDBX30ycr2qmsABzrsWzFEYPf4eEytZDEO", "dev_jElletkK.", "on", null]], "records": {"planthomes": {"dev_AT561dQK.": 1, "dev_EBKSbdxH.": 1}, "plants": {"dev_AT561dQK.": 1, "dev_EBKSbdxH.": 1}}}
- screenshots allowed in org.plentysoftware.plants.debug before its first start (run-as)
- uninstalled and installed again: {"devices": [["s1:FZ5ZgnEjit0ugNJPEDW-E9Dc4AN9dIWB-6b9MyiapdlkxUfwAg", "dev_EBKSbdxH.", "removed", null], ["s1:_wM76e1xOujuyBjcfSiwP2WVzEB1b2bKYewSc4-C6RsLSNoxKgg", "dev_AT561dQK.", "on", null], ["s1:48NYkLRH5zuAZpEPeXIeViNugdtnNtxYbS65oKZDBX30ycr2qmsABzrsWzFEYPf4eEytZDEO", "dev_jElletkK.", "on", null]], "records": {"planthomes": {"dev_AT561dQK.": 1, "dev_EBKSbdxH.": 1}, "plants": {"dev_AT561dQK.": 1, "dev_EBKSbdxH.": 1}}}
4 problems
```
