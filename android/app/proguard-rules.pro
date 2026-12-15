# plenty-shell's classes are called from Rust over JNI by name (PlentySensor for the light meter, the widget, the
# tile, the reminder): never renamed or dropped. The app's own stubs (CareWidget, IdentifyTile, ReminderReceiver,
# SettingsEntry, LabelOpen) are named in the manifest.
-keep class org.plentysoftware.shell.** { *; }
-keep class org.plentysoftware.plants.** { *; }
