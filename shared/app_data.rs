//! Where the app keeps its files. Private to the app on phones.

use std::path::PathBuf;

#[cfg(target_os = "android")]
pub fn app_data_dir() -> PathBuf {
    files_dir().expect("Android provides a files directory")
}

/// `Context.getFilesDir()`, which is only available through Java.
#[cfg(target_os = "android")]
fn files_dir() -> jni::errors::Result<PathBuf> {
    use jni::{
        JavaVM,
        objects::{JObject, JString},
    };

    let android = ndk_context::android_context();
    // SAFETY: Dioxus sets both pointers before the app starts and keeps them valid.
    let vm = unsafe { JavaVM::from_raw(android.vm().cast()) }?;
    let context = unsafe { JObject::from_raw(android.context().cast()) };

    let mut env = vm.attach_current_thread()?;
    let dir = env
        .call_method(&context, "getFilesDir", "()Ljava/io/File;", &[])?
        .l()?;
    let path: JString = env
        .call_method(&dir, "getAbsolutePath", "()Ljava/lang/String;", &[])?
        .l()?
        .into();
    let path: String = env.get_string(&path)?.into();
    Ok(path.into())
}

#[cfg(not(target_os = "android"))]
pub fn app_data_dir() -> PathBuf {
    dirs::data_dir()
        .expect("the system provides a data directory")
        .join(env!("CARGO_PKG_NAME"))
}
