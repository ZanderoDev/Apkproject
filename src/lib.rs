//! JNI entry points called by `com.geminigo.shell.GeminiBridge`.
//!
//! Method names must stay in lockstep with the `@JvmStatic` natives in
//! `android/app/src/main/kotlin/com/geminigo/shell/GeminiBridge.kt`.

mod policy;

use jni::objects::{JClass, JString};
use jni::sys::{jboolean, jstring, JNI_FALSE, JNI_TRUE};
use jni::JNIEnv;

fn ensure_log() {
    #[cfg(target_os = "android")]
    {
        android_logger::init_once(
            android_logger::Config::default()
                .with_max_level(log::LevelFilter::Info)
                .with_tag("gemini-go"),
        );
    }
}

fn java_string(env: &mut JNIEnv, value: &str) -> jstring {
    match env.new_string(value) {
        Ok(value) => value.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_geminigo_shell_GeminiBridge_nativeStartUrl<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jstring {
    ensure_log();
    java_string(&mut env, policy::START_URL)
}

#[no_mangle]
pub extern "system" fn Java_com_geminigo_shell_GeminiBridge_nativeUserAgent<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jstring {
    ensure_log();
    java_string(&mut env, policy::USER_AGENT)
}

/// `JNI_TRUE` → `WebView.goBack()`. `JNI_FALSE` → finish the activity.
#[no_mangle]
pub extern "system" fn Java_com_geminigo_shell_GeminiBridge_nativeOnBack<'local>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
    can_go_back: jboolean,
) -> jboolean {
    ensure_log();
    if policy::should_go_back(can_go_back != JNI_FALSE) {
        JNI_TRUE
    } else {
        JNI_FALSE
    }
}

/// `JNI_TRUE` → WebView may load this main-frame URL.
#[no_mangle]
pub extern "system" fn Java_com_geminigo_shell_GeminiBridge_nativeAllowNavigation<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    url: JString<'local>,
) -> jboolean {
    ensure_log();
    let owned = match env.get_string(&url) {
        Ok(value) => value,
        Err(_) => return JNI_FALSE,
    };
    let url: String = owned.into();
    if policy::allow_navigation(&url) {
        JNI_TRUE
    } else {
        log::info!("blocked navigation to {}", policy::host_for_log(&url));
        JNI_FALSE
    }
}
