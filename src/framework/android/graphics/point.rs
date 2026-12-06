use crate::dex::DexFieldId;
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, ACC_PUBLIC,
};

// cite: frameworks-base Point.java#Point, set
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/graphics/Point;",
    superclass: Some("Ljava/lang/Object;"),
    interfaces: &["Landroid/os/Parcelable;"],
    modifiers: ACC_PUBLIC,
    new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[
        // cite: frameworks-base Point.java#Point
        MethodSpec {
            name: "<init>",
            proto: "()V",
            handler: init_empty,
        },
        // cite: frameworks-base Point.java#Point
        MethodSpec {
            name: "<init>",
            proto: "(II)V",
            handler: init_coords,
        },
        MethodSpec {
            name: "<init>",
            proto: "(Landroid/graphics/Point;)V",
            handler: init_copy,
        },
        // cite: frameworks-base Point.java#set
        MethodSpec {
            name: "set",
            proto: "(II)V",
            handler: init_coords,
        },
    ],
}];

fn init_empty(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn init_coords(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(x), DexValue::Int(y)]) = call.args() else {
        return Ok(None);
    };
    let (receiver, x, y) = (receiver.clone(), *x, *y);
    for (name, value) in [("x", x), ("y", y)] {
        if !call.write_field(
            &receiver,
            &DexFieldId {
                class_descriptor: "Landroid/graphics/Point;".to_owned(),
                type_descriptor: "I".to_owned(),
                name: name.to_owned(),
            },
            DexValue::Int(value),
        ) {
            return Ok(None);
        }
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base Point.java#Point
fn init_copy(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, src]) = call.args() else {
        return Ok(None);
    };
    let (receiver, src) = (receiver.clone(), src.clone());
    for name in ["x", "y"] {
        let field = DexFieldId {
            class_descriptor: "Landroid/graphics/Point;".to_owned(),
            type_descriptor: "I".to_owned(),
            name: name.to_owned(),
        };
        let value = call.read_field(&src, &field).unwrap_or(DexValue::Int(0));
        call.write_field(&receiver, &field, value);
    }
    Ok(Some(DexExecutionResult::Void))
}
