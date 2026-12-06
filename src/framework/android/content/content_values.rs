use crate::dex::DexFieldId;
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, ACC_FINAL, ACC_PUBLIC,
};

// cite: frameworks-base ContentValues.java#ContentValues, put, clear
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/content/ContentValues;",
    superclass: Some("Ljava/lang/Object;"),
    interfaces: &["Landroid/os/Parcelable;"],
    modifiers: ACC_PUBLIC | ACC_FINAL,
    new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[
        MethodSpec {
            name: "<init>",
            proto: "()V",
            handler: noop_init,
        },
        MethodSpec {
            name: "put",
            proto: "(Ljava/lang/String;Ljava/lang/String;)V",
            handler: put_string,
        },
        MethodSpec {
            name: "put",
            proto: "(Ljava/lang/String;Ljava/lang/Long;)V",
            handler: put_long,
        },
        MethodSpec {
            name: "put",
            proto: "(Ljava/lang/String;Ljava/lang/Integer;)V",
            handler: put_integer,
        },
        MethodSpec {
            name: "put",
            proto: "(Ljava/lang/String;[B)V",
            handler: put_bytes,
        },
        MethodSpec {
            name: "clear",
            proto: "()V",
            handler: clear,
        },
    ],
}];

fn noop_init(_: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn put_string(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_content_values_string(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn put_long(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .write_content_values_long(invocation)
        .map(|()| DexExecutionResult::Void))
}

// cite: frameworks-base ContentValues.java#put
fn put_integer(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, key_val, int_obj]) = call.args() else {
        return Ok(None);
    };
    let Some(key_name) = call.vm().string_text(key_val) else {
        return Ok(Some(DexExecutionResult::Void));
    };
    let receiver_key = call.value_identity_key(receiver);
    let value = match int_obj {
        DexValue::Null => DexValue::Null,
        DexValue::Int(v) => DexValue::Int(*v),
        other => call
            .read_field(
                other,
                &DexFieldId {
                    class_descriptor: "Ljava/lang/Integer;".to_owned(),
                    name: "value".to_owned(),
                    type_descriptor: "I".to_owned(),
                },
            )
            .unwrap_or(DexValue::Int(0)),
    };
    call.collections_mut()
        .content_values_entries
        .insert((receiver_key, key_name), value);
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base ContentValues.java#put
fn put_bytes(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, key_val, bytes_val]) = call.args() else {
        return Ok(None);
    };
    let Some(key_name) = call.vm().string_text(key_val) else {
        return Ok(Some(DexExecutionResult::Void));
    };
    let receiver_key = call.value_identity_key(receiver);
    let value = bytes_val.clone();
    call.collections_mut()
        .content_values_entries
        .insert((receiver_key, key_name), value);
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base ContentValues.java#clear
fn clear(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let receiver_key = call.value_identity_key(receiver);
    call.collections_mut()
        .content_values_entries
        .retain(|(k, _), _| k != &receiver_key);
    Ok(Some(DexExecutionResult::Void))
}
