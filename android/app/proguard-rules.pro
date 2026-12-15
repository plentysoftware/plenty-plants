# plenty-shell's classes are called from Rust over JNI by name (PlentySensor for the light meter, the widget, the
# tile, the reminder): never renamed or dropped. The app's own stubs (CareWidget, IdentifyTile, ReminderReceiver,
# SettingsEntry, LabelOpen) are named in the manifest.
-keep class org.plentysoftware.shell.** { *; }
-keep class org.plentysoftware.plants.** { *; }
# zxing-android-embedded's ScanContract names androidx.activity's ActivityResultContract, which isn't in the app
# (Plenty Core's shell starts the scanner by intent, never through ScanContract); R8 stopped the release build on it.
-dontwarn androidx.activity.result.contract.ActivityResultContract
