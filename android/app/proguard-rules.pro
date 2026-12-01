# JNI methods are resolved by name. Do not shrink or rename them.
-keep class com.geminigo.shell.GeminiBridge {
    native <methods>;
}
