package com.geminigo.shell

/**
 * Static JNI surface. Implementations live in `libgemini_shell.so`
 * (`Java_com_geminigo_shell_GeminiBridge_*` in `src/lib.rs`).
 */
class GeminiBridge private constructor() {
    companion object {
        init {
            System.loadLibrary("gemini_shell")
        }

        @JvmStatic
        external fun nativeStartUrl(): String

        @JvmStatic
        external fun nativeUserAgent(): String

        /** True: WebView.goBack(). False: leave the activity. */
        @JvmStatic
        external fun nativeOnBack(canGoBack: Boolean): Boolean

        /** True: main-frame navigation may proceed. */
        @JvmStatic
        external fun nativeAllowNavigation(url: String): Boolean
    }
}
