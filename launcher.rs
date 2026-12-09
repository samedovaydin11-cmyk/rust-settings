//! Запуск экранов настроек. На Android вызывает Java API через JNI,
//! на других системах возвращает понятную ошибку (для проверки сборки).

use crate::catalog::Target;

pub fn open(target: Target) -> Result<(), String> {
    imp::open(target)
}

#[cfg(target_os = "android")]
mod imp {
    use super::Target;
    use jni::objects::{JObject, JValue};
    use jni::{JNIEnv, JavaVM};

    const FLAG_ACTIVITY_NEW_TASK: i32 = 0x1000_0000;

    fn with_env<R>(
        f: impl FnOnce(&mut JNIEnv, &JObject) -> jni::errors::Result<R>,
    ) -> Result<R, String> {
        let ctx = ndk_context::android_context();
        let vm = unsafe { JavaVM::from_raw(ctx.vm().cast()) }.map_err(|e| e.to_string())?;
        let mut env = vm.attach_current_thread().map_err(|e| e.to_string())?;
        let activity = unsafe { JObject::from_raw(ctx.context().cast()) };

        let result = f(&mut env, &activity);

        // Если Java бросила исключение (например, ActivityNotFoundException),
        // его нужно сбросить, иначе JNI останется в сломанном состоянии.
        if env.exception_check().unwrap_or(false) {
            let _ = env.exception_clear();
            return Err("На этом устройстве такого экрана настроек нет".to_string());
        }
        result.map_err(|e| e.to_string())
    }

    fn start_action(env: &mut JNIEnv, activity: &JObject, action: &str) -> jni::errors::Result<()> {
        let jaction = env.new_string(action)?;
        let intent = env.new_object(
            "android/content/Intent",
            "(Ljava/lang/String;)V",
            &[JValue::Object(&jaction)],
        )?;
        env.call_method(
            &intent,
            "addFlags",
            "(I)Landroid/content/Intent;",
            &[JValue::Int(FLAG_ACTIVITY_NEW_TASK)],
        )?;
        env.call_method(
            activity,
            "startActivity",
            "(Landroid/content/Intent;)V",
            &[JValue::Object(&intent)],
        )?;
        Ok(())
    }

    fn show_ime_picker(env: &mut JNIEnv, activity: &JObject) -> jni::errors::Result<()> {
        let name = env.new_string("input_method")?;
        let imm = env
            .call_method(
                activity,
                "getSystemService",
                "(Ljava/lang/String;)Ljava/lang/Object;",
                &[JValue::Object(&name)],
            )?
            .l()?;
        env.call_method(&imm, "showInputMethodPicker", "()V", &[])?;
        Ok(())
    }

    pub fn open(target: Target) -> Result<(), String> {
        with_env(|env, activity| match target {
            Target::Action(action) => start_action(env, activity, action),
            Target::InputMethodPicker => show_ime_picker(env, activity),
        })
    }
}

#[cfg(not(target_os = "android"))]
mod imp {
    use super::Target;

    pub fn open(_target: Target) -> Result<(), String> {
        Err("Открытие настроек работает только на Android".to_string())
    }
}
