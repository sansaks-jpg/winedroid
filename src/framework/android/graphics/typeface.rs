use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkFieldContext, MethodSpec, StaticFieldSpec,
    StaticFieldValue, ACC_PUBLIC,
};

// cite: frameworks-base Typeface.java#Typeface, DEFAULT, DEFAULT_BOLD, SANS_SERIF, SERIF, MONOSPACE, defaultFromStyle, create
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/graphics/Typeface;",
    superclass: Some("Ljava/lang/Object;"),
    interfaces: &[],
    modifiers: ACC_PUBLIC,
    new_instance: None,
    enum_constants: &[],
    static_fields: &[
        StaticFieldSpec {
            name: "DEFAULT",
            type_descriptor: "Landroid/graphics/Typeface;",
            value: StaticFieldValue::Dynamic(default_ref),
        },
        StaticFieldSpec {
            name: "DEFAULT_BOLD",
            type_descriptor: "Landroid/graphics/Typeface;",
            value: StaticFieldValue::Dynamic(default_bold_ref),
        },
        StaticFieldSpec {
            name: "SANS_SERIF",
            type_descriptor: "Landroid/graphics/Typeface;",
            value: StaticFieldValue::Dynamic(default_ref),
        },
        StaticFieldSpec {
            name: "SERIF",
            type_descriptor: "Landroid/graphics/Typeface;",
            value: StaticFieldValue::Dynamic(serif_ref),
        },
        StaticFieldSpec {
            name: "MONOSPACE",
            type_descriptor: "Landroid/graphics/Typeface;",
            value: StaticFieldValue::Dynamic(monospace_ref),
        },
    ],
    instance_fields: &[],
    methods: &[
        MethodSpec {
            name: "defaultFromStyle",
            proto: "(I)Landroid/graphics/Typeface;",
            handler: default_from_style,
        },
        MethodSpec {
            name: "create",
            proto: "(Ljava/lang/String;I)Landroid/graphics/Typeface;",
            handler: create_from_family,
        },
        MethodSpec {
            name: "create",
            proto: "(Landroid/graphics/Typeface;IZ)Landroid/graphics/Typeface;",
            handler: create_from_typeface,
        },
        // cite: frameworks-base Typeface.java#createFromAsset
        MethodSpec {
            name: "createFromAsset",
            proto: "(Landroid/content/res/AssetManager;Ljava/lang/String;)Landroid/graphics/Typeface;",
            handler: create_from_asset,
        },
    ],
}];

fn default_ref(_: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(Rc::from(
        "Landroid/graphics/Typeface;:family/sans-serif:style/0",
    )))
}

fn default_bold_ref(_: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(Rc::from(
        "Landroid/graphics/Typeface;:family/sans-serif:style/1",
    )))
}

fn serif_ref(_: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(Rc::from(
        "Landroid/graphics/Typeface;:family/serif:style/0",
    )))
}

fn monospace_ref(_: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(Rc::from(
        "Landroid/graphics/Typeface;:family/monospace:style/0",
    )))
}

// cite: frameworks-base Typeface.java#defaultFromStyle
fn default_from_style(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(DexValue::Int(style)) = call.arg(0) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from(format!(
            "Landroid/graphics/Typeface;:family/sans-serif:style/{style}"
        )),
    ))))
}

// cite: frameworks-base Typeface.java#create
fn create_from_family(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([DexValue::String(family), DexValue::Int(style)]) = call.args() else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from(format!(
            "Landroid/graphics/Typeface;:family/{family}:style/{style}"
        )),
    ))))
}

// cite: frameworks-base Typeface.java#create
fn create_from_typeface(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([base, DexValue::Int(weight), DexValue::Int(italic)]) = call.args() else {
        return Ok(None);
    };
    if !call.value_is_object_like(base) {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from(format!(
            "Landroid/graphics/Typeface;:base/{}:weight/{weight}:italic/{}",
            call.value_identity_key(base),
            i32::from(*italic != 0)
        )),
    ))))
}

// cite: frameworks-base Typeface.java#createFromAsset
fn create_from_asset(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([_mgr, path_arg]) = call.args() else {
        return Ok(None);
    };
    let Some(relative) = call.vm().string_text(path_arg) else {
        let ex = call.alloc_object("Ljava/lang/NullPointerException;");
        return Ok(Some(DexExecutionResult::Throw(ex)));
    };
    let trimmed = relative.trim_start_matches('/');
    let apk_path = format!("assets/{trimmed}");
    let tf_ref = DexValue::Reference(Rc::from(format!(
        "Landroid/graphics/Typeface;:asset/{trimmed}"
    )));
    let key = call.value_identity_key(&tf_ref);
    if !call
        .vm()
        .framework()
        .graphics
        .borrow()
        .typeface_assets
        .contains_key(&key)
    {
        if let Some(apk) = call.vm().cached_apk() {
            if let Ok(Some(bytes)) = apk.read_optional_file(&apk_path) {
                if let Some(tf) = skia_safe::FontMgr::new().new_from_data(&bytes, None) {
                    call.vm()
                        .framework()
                        .graphics
                        .borrow_mut()
                        .typeface_assets
                        .insert(key, tf);
                }
            }
        }
    }
    Ok(Some(DexExecutionResult::Value(tf_ref)))
}
