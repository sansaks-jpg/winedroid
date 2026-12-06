use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, ACC_ENUM, ACC_FINAL,
    ACC_PUBLIC,
};

// cite: frameworks-base Paint.java#Paint, Style, Cap, Join, Align, FontMetrics, FontMetricsInt
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/Paint;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base Paint.java#Paint
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: init_default,
            },
            // cite: frameworks-base Paint.java#Paint
            MethodSpec {
                name: "<init>",
                proto: "(I)V",
                handler: init_with_flags,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/graphics/Paint;)V",
                handler: init_copy,
            },
            // cite: frameworks-base Paint.java#getTextBounds
            MethodSpec {
                name: "getTextBounds",
                proto: "(Ljava/lang/String;IILandroid/graphics/Rect;)V",
                handler: get_text_bounds,
            },
            // cite: frameworks-base Paint.java#getTextBounds
            MethodSpec {
                name: "getTextBounds",
                proto: "(Ljava/lang/CharSequence;IILandroid/graphics/Rect;)V",
                handler: get_text_bounds,
            },
            // cite: frameworks-base Paint.java#getFlags
            MethodSpec {
                name: "getFlags",
                proto: "()I",
                handler: get_flags,
            },
            // cite: frameworks-base Paint.java#getColor
            MethodSpec {
                name: "getColor",
                proto: "()I",
                handler: get_color,
            },
            // cite: frameworks-base Paint.java#getColorLong
            MethodSpec {
                name: "getColorLong",
                proto: "()J",
                handler: get_color_long,
            },
            // cite: frameworks-base Paint.java#getAlpha
            MethodSpec {
                name: "getAlpha",
                proto: "()I",
                handler: get_alpha,
            },
            // cite: frameworks-base Paint.java#isFilterBitmap
            MethodSpec {
                name: "isFilterBitmap",
                proto: "()Z",
                handler: is_filter_bitmap,
            },
            // cite: frameworks-base Paint.java#getTextSize
            MethodSpec {
                name: "getTextSize",
                proto: "()F",
                handler: get_text_size,
            },
            // cite: frameworks-base Paint.java#getTextScaleX
            MethodSpec {
                name: "getTextScaleX",
                proto: "()F",
                handler: get_text_scale_x,
            },
            // cite: frameworks-base Paint.java#getLetterSpacing
            MethodSpec {
                name: "getLetterSpacing",
                proto: "()F",
                handler: get_letter_spacing,
            },
            // cite: frameworks-base Paint.java#getTextLocale
            MethodSpec {
                name: "getTextLocale",
                proto: "()Ljava/util/Locale;",
                handler: get_text_locale,
            },
            // cite: frameworks-base Paint.java#getStrokeWidth
            MethodSpec {
                name: "getStrokeWidth",
                proto: "()F",
                handler: get_stroke_width,
            },
            // cite: frameworks-base Paint.java#getStrokeMiter
            MethodSpec {
                name: "getStrokeMiter",
                proto: "()F",
                handler: get_stroke_miter,
            },
            // cite: frameworks-base Paint.java#getStrokeCap
            MethodSpec {
                name: "getStrokeCap",
                proto: "()Landroid/graphics/Paint$Cap;",
                handler: get_stroke_cap,
            },
            // cite: frameworks-base Paint.java#getStrokeJoin
            MethodSpec {
                name: "getStrokeJoin",
                proto: "()Landroid/graphics/Paint$Join;",
                handler: get_stroke_join,
            },
            // cite: frameworks-base Paint.java#setFlags
            MethodSpec {
                name: "setFlags",
                proto: "(I)V",
                handler: set_flags,
            },
            // cite: frameworks-base Paint.java#setHinting
            MethodSpec {
                name: "setHinting",
                proto: "(I)V",
                handler: set_hinting,
            },
            // cite: frameworks-base Paint.java#setColor
            MethodSpec {
                name: "setColor",
                proto: "(I)V",
                handler: set_color,
            },
            // cite: frameworks-base Paint.java#setColor
            MethodSpec {
                name: "setColor",
                proto: "(J)V",
                handler: set_color_long,
            },
            // cite: frameworks-base Paint.java#setAlpha
            MethodSpec {
                name: "setAlpha",
                proto: "(I)V",
                handler: set_alpha,
            },
            // cite: frameworks-base Paint.java#setTextSize
            MethodSpec {
                name: "setTextSize",
                proto: "(F)V",
                handler: set_text_size,
            },
            // cite: frameworks-base Paint.java#setTextScaleX
            MethodSpec {
                name: "setTextScaleX",
                proto: "(F)V",
                handler: set_text_scale_x,
            },
            // cite: frameworks-base Paint.java#setLetterSpacing
            MethodSpec {
                name: "setLetterSpacing",
                proto: "(F)V",
                handler: set_letter_spacing,
            },
            // cite: frameworks-base Paint.java#setStrokeWidth
            MethodSpec {
                name: "setStrokeWidth",
                proto: "(F)V",
                handler: set_stroke_width,
            },
            // cite: frameworks-base Paint.java#setStrokeMiter
            MethodSpec {
                name: "setStrokeMiter",
                proto: "(F)V",
                handler: set_stroke_miter,
            },
            // cite: frameworks-base Paint.java#setStrokeCap
            MethodSpec {
                name: "setStrokeCap",
                proto: "(Landroid/graphics/Paint$Cap;)V",
                handler: set_stroke_cap,
            },
            // cite: frameworks-base Paint.java#setStrokeJoin
            MethodSpec {
                name: "setStrokeJoin",
                proto: "(Landroid/graphics/Paint$Join;)V",
                handler: set_stroke_join,
            },
            // cite: frameworks-base Paint.java#setShader
            MethodSpec {
                name: "setShader",
                proto: "(Landroid/graphics/Shader;)Landroid/graphics/Shader;",
                handler: set_shader,
            },
            // cite: frameworks-base Paint.java#setStyle
            MethodSpec {
                name: "setStyle",
                proto: "(Landroid/graphics/Paint$Style;)V",
                handler: set_style,
            },
            // cite: frameworks-base Paint.java#setBlendMode
            MethodSpec {
                name: "setBlendMode",
                proto: "(Landroid/graphics/BlendMode;)V",
                handler: set_blend_mode,
            },
            // cite: frameworks-base Paint.java#setColorFilter, getColorFilter, setXfermode, getXfermode
            MethodSpec {
                name: "setColorFilter",
                proto: "(Landroid/graphics/ColorFilter;)Landroid/graphics/ColorFilter;",
                handler: set_color_filter,
            },
            MethodSpec {
                name: "getColorFilter",
                proto: "()Landroid/graphics/ColorFilter;",
                handler: get_color_filter,
            },
            MethodSpec {
                name: "setXfermode",
                proto: "(Landroid/graphics/Xfermode;)Landroid/graphics/Xfermode;",
                handler: set_xfermode,
            },
            MethodSpec {
                name: "getXfermode",
                proto: "()Landroid/graphics/Xfermode;",
                handler: get_xfermode,
            },
            // cite: frameworks-base Paint.java#setMaskFilter, getMaskFilter
            MethodSpec {
                name: "setMaskFilter",
                proto: "(Landroid/graphics/MaskFilter;)Landroid/graphics/MaskFilter;",
                handler: set_mask_filter,
            },
            MethodSpec {
                name: "getMaskFilter",
                proto: "()Landroid/graphics/MaskFilter;",
                handler: get_mask_filter,
            },
            // cite: frameworks-base Paint.java#getTextAlign
            MethodSpec {
                name: "getTextAlign",
                proto: "()Landroid/graphics/Paint$Align;",
                handler: get_text_align,
            },
            // cite: frameworks-base Paint.java#setTextAlign
            MethodSpec {
                name: "setTextAlign",
                proto: "(Landroid/graphics/Paint$Align;)V",
                handler: set_text_align,
            },
            // cite: frameworks-base Paint.java#setTypeface
            MethodSpec {
                name: "setTypeface",
                proto: "(Landroid/graphics/Typeface;)Landroid/graphics/Typeface;",
                handler: set_typeface,
            },
            // cite: frameworks-base Paint.java#setAntiAlias, setSubpixelText, setFilterBitmap, setDither, measureText, getFontMetrics
            MethodSpec {
                name: "setAntiAlias",
                proto: "(Z)V",
                handler: set_flag_noop,
            },
            MethodSpec {
                name: "setSubpixelText",
                proto: "(Z)V",
                handler: set_flag_noop,
            },
            MethodSpec {
                name: "setFilterBitmap",
                proto: "(Z)V",
                handler: set_flag_noop,
            },
            MethodSpec {
                name: "setDither",
                proto: "(Z)V",
                handler: set_flag_noop,
            },
            MethodSpec {
                name: "measureText",
                proto: "(Ljava/lang/String;)F",
                handler: measure_text,
            },
            MethodSpec {
                name: "measureText",
                proto: "(Ljava/lang/String;II)F",
                handler: measure_text_range,
            },
            MethodSpec {
                name: "getFontMetrics",
                proto: "()Landroid/graphics/Paint$FontMetrics;",
                handler: get_font_metrics,
            },
            MethodSpec {
                name: "getFontMetrics",
                proto: "(Landroid/graphics/Paint$FontMetrics;)F",
                handler: get_font_metrics_into,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/Paint$Style;",
        superclass: Some("Ljava/lang/Enum;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL | ACC_ENUM,
        new_instance: None,
        enum_constants: &["FILL", "STROKE", "FILL_AND_STROKE"],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base Paint.java#Style
            MethodSpec {
                name: "values",
                proto: "()[Landroid/graphics/Paint$Style;",
                handler: style_values,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/Paint$Cap;",
        superclass: Some("Ljava/lang/Enum;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL | ACC_ENUM,
        new_instance: None,
        enum_constants: &["BUTT", "ROUND", "SQUARE"],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base Paint.java#Cap
            MethodSpec {
                name: "values",
                proto: "()[Landroid/graphics/Paint$Cap;",
                handler: cap_values,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/Paint$Join;",
        superclass: Some("Ljava/lang/Enum;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL | ACC_ENUM,
        new_instance: None,
        enum_constants: &["MITER", "ROUND", "BEVEL"],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base Paint.java#Join
            MethodSpec {
                name: "values",
                proto: "()[Landroid/graphics/Paint$Join;",
                handler: join_values,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/Paint$Align;",
        superclass: Some("Ljava/lang/Enum;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL | ACC_ENUM,
        new_instance: None,
        enum_constants: &["LEFT", "CENTER", "RIGHT"],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base Paint.java#Align
            MethodSpec {
                name: "values",
                proto: "()[Landroid/graphics/Paint$Align;",
                handler: align_values,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/Paint$FontMetrics;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[
            crate::framework::InstanceFieldSpec {
                name: "top",
                type_descriptor: "F",
                default: default_float_zero,
                writable: true,
            },
            crate::framework::InstanceFieldSpec {
                name: "ascent",
                type_descriptor: "F",
                default: default_float_zero,
                writable: true,
            },
            crate::framework::InstanceFieldSpec {
                name: "descent",
                type_descriptor: "F",
                default: default_float_zero,
                writable: true,
            },
            crate::framework::InstanceFieldSpec {
                name: "bottom",
                type_descriptor: "F",
                default: default_float_zero,
                writable: true,
            },
            crate::framework::InstanceFieldSpec {
                name: "leading",
                type_descriptor: "F",
                default: default_float_zero,
                writable: true,
            },
        ],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/graphics/Paint$FontMetricsInt;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
];

fn style_values(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(
        call.vm().paint_style_values(),
    )))
}

fn cap_values(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(
        call.vm().paint_cap_values(),
    )))
}

fn join_values(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(
        call.vm().paint_join_values(),
    )))
}

fn align_values(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(
        call.vm().paint_align_values(),
    )))
}

fn default_float_zero(
    _ctx: &crate::framework::FrameworkFieldContext<'_>,
    _object: &DexValue,
) -> Option<DexValue> {
    Some(DexValue::Float(0.0))
}

fn set_flag_noop(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn write_font_metrics_fields(call: &mut FrameworkCall<'_>, paint: &DexValue, metrics: &DexValue) {
    let font = call.vm().build_paint_font(paint);
    let (_, m) = font.metrics();
    for (name, val) in [
        ("top", m.top),
        ("ascent", m.ascent),
        ("descent", m.descent),
        ("bottom", m.bottom),
        ("leading", m.leading),
    ] {
        call.write_field(
            metrics,
            &crate::dex::DexFieldId {
                class_descriptor: "Landroid/graphics/Paint$FontMetrics;".to_owned(),
                name: name.to_owned(),
                type_descriptor: "F".to_owned(),
            },
            DexValue::Float(val),
        );
    }
}

// cite: frameworks-base Paint.java#measureText
fn measure_text(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([paint, text_arg]) = call.args() else {
        return Ok(None);
    };
    let text = call.vm().string_text(text_arg).unwrap_or_default();
    let width = call.vm().measure_paint_text(paint, &text);
    Ok(Some(DexExecutionResult::Value(DexValue::Float(width))))
}

// cite: frameworks-base Paint.java#measureText
fn measure_text_range(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([paint, text_arg, DexValue::Int(start), DexValue::Int(end)]) = call.args() else {
        return Ok(None);
    };
    let text = call.vm().string_text(text_arg).unwrap_or_default();
    let units: Vec<u16> = text.encode_utf16().collect();
    let s = (*start).max(0) as usize;
    let e = (*end).max(0) as usize;
    let slice = if s <= e && e <= units.len() {
        String::from_utf16_lossy(&units[s..e])
    } else {
        String::new()
    };
    let width = call.vm().measure_paint_text(paint, &slice);
    Ok(Some(DexExecutionResult::Value(DexValue::Float(width))))
}

// cite: frameworks-base Paint.java#getFontMetrics
fn get_font_metrics(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(paint) = call.arg(0).cloned() else {
        return Ok(None);
    };
    let metrics = call.alloc_object("Landroid/graphics/Paint$FontMetrics;");
    write_font_metrics_fields(call, &paint, &metrics);
    Ok(Some(DexExecutionResult::Value(metrics)))
}

// cite: frameworks-base Paint.java#getFontMetrics
fn get_font_metrics_into(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([paint, metrics]) = call.args() else {
        return Ok(None);
    };
    let paint = paint.clone();
    let metrics = metrics.clone();
    let font = call.vm().build_paint_font(&paint);
    let (spacing, _) = font.metrics();
    if !matches!(metrics, DexValue::Null) {
        write_font_metrics_fields(call, &paint, &metrics);
    }
    Ok(Some(DexExecutionResult::Value(DexValue::Float(spacing))))
}

// cite: frameworks-base Paint.java#Paint
fn init_copy(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([dst, src]) = call.args() else {
        return Ok(None);
    };
    let (dst, src) = (dst.clone(), src.clone());
    if matches!(src, DexValue::Null | DexValue::Int(0)) {
        return Ok(Some(DexExecutionResult::Void));
    }
    let fields = [
        ("flags", "I"),
        ("hinting", "I"),
        ("color", "I"),
        ("colorLong", "J"),
        ("alpha", "I"),
        ("textSize", "F"),
        ("textScaleX", "F"),
        ("letterSpacing", "F"),
        ("strokeWidth", "F"),
        ("strokeMiter", "F"),
        ("strokeCap", "Landroid/graphics/Paint$Cap;"),
        ("strokeJoin", "Landroid/graphics/Paint$Join;"),
        ("shader", "Landroid/graphics/Shader;"),
        ("style", "Landroid/graphics/Paint$Style;"),
        ("blendMode", "Landroid/graphics/BlendMode;"),
        ("colorFilter", "Landroid/graphics/ColorFilter;"),
        ("typeface", "Landroid/graphics/Typeface;"),
        ("textAlign", "Landroid/graphics/Paint$Align;"),
        ("xfermode", "Landroid/graphics/Xfermode;"),
    ];
    for (name, ty) in fields {
        let field = crate::dex::DexFieldId {
            class_descriptor: "Landroid/graphics/Paint;".to_owned(),
            name: name.to_owned(),
            type_descriptor: ty.to_owned(),
        };
        if let Some(val) = call.read_field(&src, &field) {
            call.write_field(&dst, &field, val);
        }
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base Paint.java#getColorFilter
fn get_color_filter(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(paint) = call.arg(0) else {
        return Ok(None);
    };
    let val = call
        .read_field(
            paint,
            &crate::dex::DexFieldId {
                class_descriptor: "Landroid/graphics/Paint;".to_owned(),
                name: "colorFilter".to_owned(),
                type_descriptor: "Landroid/graphics/ColorFilter;".to_owned(),
            },
        )
        .unwrap_or(DexValue::Null);
    Ok(Some(DexExecutionResult::Value(val)))
}

// cite: frameworks-base Paint.java#setXfermode
fn set_xfermode(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([paint, xfermode]) = call.args() else {
        return Ok(None);
    };
    let (paint, xfermode) = (paint.clone(), xfermode.clone());
    call.write_field(
        &paint,
        &crate::dex::DexFieldId {
            class_descriptor: "Landroid/graphics/Paint;".to_owned(),
            name: "xfermode".to_owned(),
            type_descriptor: "Landroid/graphics/Xfermode;".to_owned(),
        },
        xfermode.clone(),
    );
    Ok(Some(DexExecutionResult::Value(xfermode)))
}

// cite: frameworks-base Paint.java#getXfermode
fn get_xfermode(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(paint) = call.arg(0) else {
        return Ok(None);
    };
    let val = call
        .read_field(
            paint,
            &crate::dex::DexFieldId {
                class_descriptor: "Landroid/graphics/Paint;".to_owned(),
                name: "xfermode".to_owned(),
                type_descriptor: "Landroid/graphics/Xfermode;".to_owned(),
            },
        )
        .unwrap_or(DexValue::Null);
    Ok(Some(DexExecutionResult::Value(val)))
}

fn init_default(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_init_default(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn init_with_flags(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_init_with_flags(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_text_bounds(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_get_text_bounds(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_flags(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_get_flags(invocation)
        .map(DexExecutionResult::Int))
}

fn get_color(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_get_color(invocation)
        .map(DexExecutionResult::Int))
}

fn get_color_long(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_get_color_long(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::Long(value))))
}

fn get_alpha(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_get_alpha(invocation)
        .map(DexExecutionResult::Int))
}

fn is_filter_bitmap(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_is_filter_bitmap(invocation)
        .map(DexExecutionResult::Int))
}

fn get_text_size(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_get_text_size(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::Float(value))))
}

fn get_text_scale_x(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_get_text_scale_x(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::Float(value))))
}

fn get_letter_spacing(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_get_letter_spacing(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::Float(value))))
}

fn get_text_locale(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_get_text_locale(invocation)
        .map(DexExecutionResult::Value))
}

fn get_stroke_width(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_get_stroke_width(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::Float(value))))
}

fn get_stroke_miter(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_get_stroke_miter(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::Float(value))))
}

fn get_stroke_cap(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_get_stroke_cap(invocation)
        .map(DexExecutionResult::Value))
}

fn get_stroke_join(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_get_stroke_join(invocation)
        .map(DexExecutionResult::Value))
}

fn set_flags(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_set_flags(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_hinting(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_set_hinting(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_color(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_set_color(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_color_long(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_set_color_long(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_alpha(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_set_alpha(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_text_size(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_set_text_size(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_text_scale_x(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_set_text_scale_x(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_letter_spacing(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_set_letter_spacing(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_stroke_width(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_set_stroke_width(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_stroke_miter(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_set_stroke_miter(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_stroke_cap(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_set_stroke_cap(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_stroke_join(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_set_stroke_join(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_shader(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_set_shader(invocation)
        .map(DexExecutionResult::Value))
}

fn set_style(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_set_style(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_blend_mode(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_set_blend_mode(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_color_filter(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_set_color_filter(invocation)
        .map(DexExecutionResult::Value))
}

// cite: frameworks-base Paint.java#setMaskFilter
fn set_mask_filter(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, mask_filter]) = call.args() else {
        return Ok(None);
    };
    if !call.value_is_object_like(receiver) {
        return Ok(None);
    }
    let mask_filter = match mask_filter {
        DexValue::Null | DexValue::Int(0) => DexValue::Null,
        value if call.value_is_object_like(value) => value.clone(),
        _ => return Ok(None),
    };
    let receiver = receiver.clone();
    if !call.write_field(
        &receiver,
        &crate::dex::DexFieldId {
            class_descriptor: "Landroid/graphics/Paint;".to_owned(),
            type_descriptor: "Landroid/graphics/MaskFilter;".to_owned(),
            name: "maskFilter".to_owned(),
        },
        mask_filter.clone(),
    ) {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Value(mask_filter)))
}

// cite: frameworks-base Paint.java#getMaskFilter
fn get_mask_filter(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver]) = call.args() else {
        return Ok(None);
    };
    if !call.value_is_object_like(receiver) {
        return Ok(None);
    }
    let value = call
        .read_field(
            receiver,
            &crate::dex::DexFieldId {
                class_descriptor: "Landroid/graphics/Paint;".to_owned(),
                type_descriptor: "Landroid/graphics/MaskFilter;".to_owned(),
                name: "maskFilter".to_owned(),
            },
        )
        .unwrap_or(DexValue::Null);
    Ok(Some(DexExecutionResult::Value(value)))
}

fn get_text_align(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_get_text_align(invocation)
        .map(DexExecutionResult::Value))
}

fn set_text_align(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_set_text_align(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_typeface(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .paint_set_typeface(invocation)
        .map(DexExecutionResult::Value))
}
