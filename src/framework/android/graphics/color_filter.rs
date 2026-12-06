use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, ACC_FINAL, ACC_PUBLIC,
};

// cite: frameworks-base ColorFilter.java#ColorFilter
// cite: frameworks-base BlendModeColorFilter.java#BlendModeColorFilter
// cite: frameworks-base PorterDuffColorFilter.java#PorterDuffColorFilter
// cite: frameworks-base ColorMatrix.java#ColorMatrix, reset, setScale
// cite: frameworks-base ColorMatrixColorFilter.java#ColorMatrixColorFilter
// cite: frameworks-base MaskFilter.java#MaskFilter
// cite: frameworks-base BlurMaskFilter.java#BlurMaskFilter, Blur
// cite: frameworks-base DrawFilter.java#DrawFilter
// cite: frameworks-base PaintFlagsDrawFilter.java#PaintFlagsDrawFilter
// cite: frameworks-base Xfermode.java#Xfermode
// cite: frameworks-base PorterDuffXfermode.java#PorterDuffXfermode
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/ColorFilter;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/BlendModeColorFilter;",
        superclass: Some("Landroid/graphics/ColorFilter;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base BlendModeColorFilter.java#BlendModeColorFilter
            MethodSpec {
                name: "<init>",
                proto: "(ILandroid/graphics/BlendMode;)V",
                handler: blend_mode_init,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/PorterDuffColorFilter;",
        superclass: Some("Landroid/graphics/ColorFilter;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base PorterDuffColorFilter.java#PorterDuffColorFilter
            MethodSpec {
                name: "<init>",
                proto: "(ILandroid/graphics/PorterDuff$Mode;)V",
                handler: porter_duff_color_filter_init,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/Xfermode;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/PorterDuffXfermode;",
        superclass: Some("Landroid/graphics/Xfermode;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base PorterDuffXfermode.java#PorterDuffXfermode
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/graphics/PorterDuff$Mode;)V",
                handler: porter_duff_xfermode_init,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/DrawFilter;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/PaintFlagsDrawFilter;",
        superclass: Some("Landroid/graphics/DrawFilter;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base PaintFlagsDrawFilter.java#PaintFlagsDrawFilter
            MethodSpec {
                name: "<init>",
                proto: "(II)V",
                handler: paint_flags_draw_filter_init,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/ColorMatrix;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base ColorMatrix.java#ColorMatrix
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: color_matrix_init,
            },
            // cite: frameworks-base ColorMatrix.java#reset
            MethodSpec {
                name: "reset",
                proto: "()V",
                handler: color_matrix_init,
            },
            // cite: frameworks-base ColorMatrix.java#setScale
            MethodSpec {
                name: "setScale",
                proto: "(FFFF)V",
                handler: color_matrix_set_scale,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/ColorMatrixColorFilter;",
        superclass: Some("Landroid/graphics/ColorFilter;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base ColorMatrixColorFilter.java#ColorMatrixColorFilter
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/graphics/ColorMatrix;)V",
                handler: color_matrix_color_filter_init,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/MaskFilter;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/BlurMaskFilter;",
        superclass: Some("Landroid/graphics/MaskFilter;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base BlurMaskFilter.java#BlurMaskFilter
            MethodSpec {
                name: "<init>",
                proto: "(FLandroid/graphics/BlurMaskFilter$Blur;)V",
                handler: blur_mask_filter_init,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/BlurMaskFilter$Blur;",
        superclass: Some("Ljava/lang/Enum;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &["NORMAL", "SOLID", "OUTER", "INNER"],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
];

fn blend_mode_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .blend_mode_color_filter_init(invocation)
        .map(|()| DexExecutionResult::Void))
}

// cite: frameworks-base PorterDuffColorFilter.java#PorterDuffColorFilter
fn porter_duff_color_filter_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .blend_mode_color_filter_init(invocation)
        .map(|()| DexExecutionResult::Void))
}

// cite: frameworks-base PorterDuffXfermode.java#PorterDuffXfermode
fn porter_duff_xfermode_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, mode]) = call.args() else {
        return Ok(None);
    };
    let (receiver, mode) = (receiver.clone(), mode.clone());
    call.write_field(
        &receiver,
        &crate::dex::DexFieldId {
            class_descriptor: "Landroid/graphics/PorterDuffXfermode;".to_owned(),
            type_descriptor: "Landroid/graphics/PorterDuff$Mode;".to_owned(),
            name: "mode".to_owned(),
        },
        mode,
    );
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base PaintFlagsDrawFilter.java#PaintFlagsDrawFilter
fn paint_flags_draw_filter_init(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, clear_bits, set_bits]) = call.args() else {
        return Ok(None);
    };
    let (receiver, clear_bits, set_bits) =
        (receiver.clone(), clear_bits.clone(), set_bits.clone());
    for (name, value) in [("clearBits", clear_bits), ("setBits", set_bits)] {
        if !call.write_field(
            &receiver,
            &crate::dex::DexFieldId {
                class_descriptor: "Landroid/graphics/PaintFlagsDrawFilter;".to_owned(),
                type_descriptor: "I".to_owned(),
                name: name.to_owned(),
            },
            value,
        ) {
            return Ok(None);
        }
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base ColorMatrix.java#ColorMatrix, reset
fn color_matrix_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver]) = call.args() else {
        return Ok(None);
    };
    let receiver = receiver.clone();
    for name in ["rScale", "gScale", "bScale", "aScale"] {
        if !call.write_field(
            &receiver,
            &crate::dex::DexFieldId {
                class_descriptor: "Landroid/graphics/ColorMatrix;".to_owned(),
                type_descriptor: "F".to_owned(),
                name: name.to_owned(),
            },
            DexValue::Float(1.0),
        ) {
            return Ok(None);
        }
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base ColorMatrix.java#setScale
fn color_matrix_set_scale(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, r, g, b, a]) = call.args() else {
        return Ok(None);
    };
    let (receiver, r, g, b, a) = (receiver.clone(), r.clone(), g.clone(), b.clone(), a.clone());
    for (name, value) in [("rScale", r), ("gScale", g), ("bScale", b), ("aScale", a)] {
        if !call.write_field(
            &receiver,
            &crate::dex::DexFieldId {
                class_descriptor: "Landroid/graphics/ColorMatrix;".to_owned(),
                type_descriptor: "F".to_owned(),
                name: name.to_owned(),
            },
            value,
        ) {
            return Ok(None);
        }
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base ColorMatrixColorFilter.java#ColorMatrixColorFilter
fn color_matrix_color_filter_init(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, matrix]) = call.args() else {
        return Ok(None);
    };
    let (receiver, matrix) = (receiver.clone(), matrix.clone());
    if !call.write_field(
        &receiver,
        &crate::dex::DexFieldId {
            class_descriptor: "Landroid/graphics/ColorMatrixColorFilter;".to_owned(),
            type_descriptor: "Landroid/graphics/ColorMatrix;".to_owned(),
            name: "matrix".to_owned(),
        },
        matrix,
    ) {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base BlurMaskFilter.java#BlurMaskFilter
fn blur_mask_filter_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, radius, style]) = call.args() else {
        return Ok(None);
    };
    let (receiver, radius, style) = (receiver.clone(), radius.clone(), style.clone());
    if !call.write_field(
        &receiver,
        &crate::dex::DexFieldId {
            class_descriptor: "Landroid/graphics/BlurMaskFilter;".to_owned(),
            type_descriptor: "F".to_owned(),
            name: "radius".to_owned(),
        },
        radius,
    ) || !call.write_field(
        &receiver,
        &crate::dex::DexFieldId {
            class_descriptor: "Landroid/graphics/BlurMaskFilter;".to_owned(),
            type_descriptor: "Landroid/graphics/BlurMaskFilter$Blur;".to_owned(),
            name: "style".to_owned(),
        },
        style,
    ) {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}
