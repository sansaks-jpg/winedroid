use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::android::graphics::raster::{
    skia_matrix_from_values, values_from_skia_matrix,
};
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, ACC_PUBLIC,
};

// cite: frameworks-base Matrix.java#Matrix
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/graphics/Matrix;",
    superclass: Some("Ljava/lang/Object;"),
    interfaces: &[],
    modifiers: ACC_PUBLIC,
    new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[
        // cite: frameworks-base Matrix.java#Matrix
        MethodSpec {
            name: "<init>",
            proto: "()V",
            handler: init_empty,
        },
        MethodSpec {
            name: "<init>",
            proto: "(Landroid/graphics/Matrix;)V",
            handler: set_from_matrix,
        },
        // cite: frameworks-base Matrix.java#set, reset
        MethodSpec {
            name: "set",
            proto: "(Landroid/graphics/Matrix;)V",
            handler: set_from_matrix,
        },
        MethodSpec {
            name: "reset",
            proto: "()V",
            handler: reset,
        },
        // cite: frameworks-base Matrix.java#preTranslate, postTranslate, setTranslate
        MethodSpec {
            name: "preTranslate",
            proto: "(FF)Z",
            handler: pre_translate,
        },
        MethodSpec {
            name: "postTranslate",
            proto: "(FF)Z",
            handler: post_translate,
        },
        MethodSpec {
            name: "setTranslate",
            proto: "(FF)V",
            handler: set_translate,
        },
        // cite: frameworks-base Matrix.java#setValues, getValues
        MethodSpec {
            name: "setValues",
            proto: "([F)V",
            handler: set_values,
        },
        MethodSpec {
            name: "getValues",
            proto: "([F)V",
            handler: get_values,
        },
        // cite: frameworks-base Matrix.java#setScale, preScale, postScale
        MethodSpec {
            name: "setScale",
            proto: "(FF)V",
            handler: set_scale,
        },
        MethodSpec {
            name: "setScale",
            proto: "(FFFF)V",
            handler: set_scale,
        },
        MethodSpec {
            name: "preScale",
            proto: "(FFFF)Z",
            handler: pre_scale,
        },
        MethodSpec {
            name: "preScale",
            proto: "(FF)Z",
            handler: pre_scale,
        },
        MethodSpec {
            name: "postScale",
            proto: "(FFFF)Z",
            handler: post_scale,
        },
        MethodSpec {
            name: "postScale",
            proto: "(FF)Z",
            handler: post_scale,
        },
        // cite: frameworks-base Matrix.java#setRotate, preRotate, postRotate
        MethodSpec {
            name: "setRotate",
            proto: "(F)V",
            handler: set_rotate,
        },
        MethodSpec {
            name: "setRotate",
            proto: "(FFF)V",
            handler: set_rotate,
        },
        MethodSpec {
            name: "preRotate",
            proto: "(FFF)Z",
            handler: pre_rotate,
        },
        MethodSpec {
            name: "preRotate",
            proto: "(F)Z",
            handler: pre_rotate,
        },
        MethodSpec {
            name: "postRotate",
            proto: "(FFF)Z",
            handler: post_rotate,
        },
        MethodSpec {
            name: "postRotate",
            proto: "(F)Z",
            handler: post_rotate,
        },
        // cite: frameworks-base Matrix.java#preConcat, postConcat, setConcat
        MethodSpec {
            name: "preConcat",
            proto: "(Landroid/graphics/Matrix;)Z",
            handler: pre_concat,
        },
        MethodSpec {
            name: "postConcat",
            proto: "(Landroid/graphics/Matrix;)Z",
            handler: post_concat,
        },
        MethodSpec {
            name: "setConcat",
            proto: "(Landroid/graphics/Matrix;Landroid/graphics/Matrix;)Z",
            handler: set_concat,
        },
        // cite: frameworks-base Matrix.java#setPolyToPoly
        MethodSpec {
            name: "setPolyToPoly",
            proto: "([FI[FII)Z",
            handler: set_poly_to_poly,
        },
        // cite: frameworks-base Matrix.java#mapPoints, mapVectors
        MethodSpec {
            name: "mapPoints",
            proto: "([F)V",
            handler: map_points_in_place,
        },
        MethodSpec {
            name: "mapPoints",
            proto: "([F[F)V",
            handler: map_points_dst_src,
        },
        MethodSpec {
            name: "mapVectors",
            proto: "([F)V",
            handler: map_vectors_in_place,
        },
        MethodSpec {
            name: "mapVectors",
            proto: "([F[F)V",
            handler: map_vectors_dst_src,
        },
    ],
}];

fn init_empty(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .initialize_matrix(invocation)
        .map(|()| DexExecutionResult::Void))
}

// cite: frameworks-base Matrix.java#set
fn set_from_matrix(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0).cloned() else {
        return Ok(None);
    };
    let src_values = match call.arg(1) {
        Some(src) if !matches!(src, DexValue::Null | DexValue::Int(0)) => {
            let src_key = call.value_identity_key(src);
            call.vm()
                .framework()
                .graphics
                .borrow()
                .matrix_values
                .get(&src_key)
                .cloned()
                .unwrap_or_else(crate::framework::state::AndroidMatrixState::identity)
        }
        _ => crate::framework::state::AndroidMatrixState::identity(),
    };
    let dst_key = call.value_identity_key(&receiver);
    call.vm()
        .framework()
        .graphics
        .borrow_mut()
        .matrix_values
        .insert(dst_key, src_values);
    Ok(Some(DexExecutionResult::Void))
}

fn reset(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .matrix_reset(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_translate(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .matrix_set_translate(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn set_values(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .matrix_set_values(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_values(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .matrix_get_values(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn mat_mul(a: [f32; 9], b: [f32; 9]) -> [f32; 9] {
    let mut out = [0.0f32; 9];
    for r in 0..3 {
        for c in 0..3 {
            out[r * 3 + c] = a[r * 3] * b[c] + a[r * 3 + 1] * b[3 + c] + a[r * 3 + 2] * b[6 + c];
        }
    }
    out
}

fn float_arg(v: Option<&DexValue>) -> f32 {
    match v {
        Some(DexValue::Float(f)) => *f,
        Some(DexValue::Int(i)) => f32::from_bits(*i as u32),
        _ => 0.0,
    }
}

fn scale_matrix(sx: f32, sy: f32, px: f32, py: f32) -> [f32; 9] {
    [sx, 0.0, px - sx * px, 0.0, sy, py - sy * py, 0.0, 0.0, 1.0]
}

fn rotate_matrix(deg: f32, px: f32, py: f32) -> [f32; 9] {
    let rad = deg.to_radians();
    let (sin, cos) = rad.sin_cos();
    [
        cos,
        -sin,
        px - cos * px + sin * py,
        sin,
        cos,
        py - sin * px - cos * py,
        0.0,
        0.0,
        1.0,
    ]
}

// cite: frameworks-base Matrix.java#preTranslate
fn pre_translate(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0).cloned() else {
        return Ok(None);
    };
    let dx = float_arg(call.arg(1));
    let dy = float_arg(call.arg(2));
    let t = [1.0, 0.0, dx, 0.0, 1.0, dy, 0.0, 0.0, 1.0];
    let key = call.value_identity_key(&receiver);
    let mut graphics = call.vm().framework().graphics.borrow_mut();
    let entry = graphics
        .matrix_values
        .entry(key)
        .or_insert_with(crate::framework::state::AndroidMatrixState::identity);
    entry.values = mat_mul(entry.values, t);
    Ok(Some(DexExecutionResult::Int(1)))
}

// cite: frameworks-base Matrix.java#postTranslate
fn post_translate(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0).cloned() else {
        return Ok(None);
    };
    let dx = float_arg(call.arg(1));
    let dy = float_arg(call.arg(2));
    let t = [1.0, 0.0, dx, 0.0, 1.0, dy, 0.0, 0.0, 1.0];
    let key = call.value_identity_key(&receiver);
    let mut graphics = call.vm().framework().graphics.borrow_mut();
    let entry = graphics
        .matrix_values
        .entry(key)
        .or_insert_with(crate::framework::state::AndroidMatrixState::identity);
    entry.values = mat_mul(t, entry.values);
    Ok(Some(DexExecutionResult::Int(1)))
}

// cite: frameworks-base Matrix.java#setScale
fn set_scale(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0).cloned() else {
        return Ok(None);
    };
    let sx = float_arg(call.arg(1));
    let sy = float_arg(call.arg(2));
    let px = float_arg(call.arg(3));
    let py = float_arg(call.arg(4));
    let key = call.value_identity_key(&receiver);
    call.vm()
        .framework()
        .graphics
        .borrow_mut()
        .matrix_values
        .insert(
            key,
            crate::framework::state::AndroidMatrixState {
                values: scale_matrix(sx, sy, px, py),
            },
        );
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base Matrix.java#preScale
fn pre_scale(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0).cloned() else {
        return Ok(None);
    };
    let sx = float_arg(call.arg(1));
    let sy = float_arg(call.arg(2));
    let px = float_arg(call.arg(3));
    let py = float_arg(call.arg(4));
    let s = scale_matrix(sx, sy, px, py);
    let key = call.value_identity_key(&receiver);
    let mut graphics = call.vm().framework().graphics.borrow_mut();
    let entry = graphics
        .matrix_values
        .entry(key)
        .or_insert_with(crate::framework::state::AndroidMatrixState::identity);
    entry.values = mat_mul(entry.values, s);
    Ok(Some(DexExecutionResult::Int(1)))
}

// cite: frameworks-base Matrix.java#postScale
fn post_scale(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0).cloned() else {
        return Ok(None);
    };
    let sx = float_arg(call.arg(1));
    let sy = float_arg(call.arg(2));
    let px = float_arg(call.arg(3));
    let py = float_arg(call.arg(4));
    let s = scale_matrix(sx, sy, px, py);
    let key = call.value_identity_key(&receiver);
    let mut graphics = call.vm().framework().graphics.borrow_mut();
    let entry = graphics
        .matrix_values
        .entry(key)
        .or_insert_with(crate::framework::state::AndroidMatrixState::identity);
    entry.values = mat_mul(s, entry.values);
    Ok(Some(DexExecutionResult::Int(1)))
}

// cite: frameworks-base Matrix.java#setRotate
fn set_rotate(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0).cloned() else {
        return Ok(None);
    };
    let deg = float_arg(call.arg(1));
    let px = float_arg(call.arg(2));
    let py = float_arg(call.arg(3));
    let key = call.value_identity_key(&receiver);
    call.vm()
        .framework()
        .graphics
        .borrow_mut()
        .matrix_values
        .insert(
            key,
            crate::framework::state::AndroidMatrixState {
                values: rotate_matrix(deg, px, py),
            },
        );
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base Matrix.java#preRotate
fn pre_rotate(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0).cloned() else {
        return Ok(None);
    };
    let deg = float_arg(call.arg(1));
    let px = float_arg(call.arg(2));
    let py = float_arg(call.arg(3));
    let r = rotate_matrix(deg, px, py);
    let key = call.value_identity_key(&receiver);
    let mut graphics = call.vm().framework().graphics.borrow_mut();
    let entry = graphics
        .matrix_values
        .entry(key)
        .or_insert_with(crate::framework::state::AndroidMatrixState::identity);
    entry.values = mat_mul(entry.values, r);
    Ok(Some(DexExecutionResult::Int(1)))
}

// cite: frameworks-base Matrix.java#postRotate
fn post_rotate(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0).cloned() else {
        return Ok(None);
    };
    let deg = float_arg(call.arg(1));
    let px = float_arg(call.arg(2));
    let py = float_arg(call.arg(3));
    let r = rotate_matrix(deg, px, py);
    let key = call.value_identity_key(&receiver);
    let mut graphics = call.vm().framework().graphics.borrow_mut();
    let entry = graphics
        .matrix_values
        .entry(key)
        .or_insert_with(crate::framework::state::AndroidMatrixState::identity);
    entry.values = mat_mul(r, entry.values);
    Ok(Some(DexExecutionResult::Int(1)))
}

// cite: frameworks-base Matrix.java#preConcat
fn pre_concat(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0).cloned() else {
        return Ok(None);
    };
    let other_vals = match call.arg(1) {
        Some(other) if !matches!(other, DexValue::Null | DexValue::Int(0)) => {
            let k = call.value_identity_key(other);
            call.vm()
                .framework()
                .graphics
                .borrow()
                .matrix_values
                .get(&k)
                .cloned()
                .unwrap_or_else(crate::framework::state::AndroidMatrixState::identity)
                .values
        }
        _ => crate::framework::state::AndroidMatrixState::identity().values,
    };
    let key = call.value_identity_key(&receiver);
    let mut graphics = call.vm().framework().graphics.borrow_mut();
    let entry = graphics
        .matrix_values
        .entry(key)
        .or_insert_with(crate::framework::state::AndroidMatrixState::identity);
    entry.values = mat_mul(entry.values, other_vals);
    Ok(Some(DexExecutionResult::Int(1)))
}

// cite: frameworks-base Matrix.java#postConcat
fn post_concat(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0).cloned() else {
        return Ok(None);
    };
    let other_vals = match call.arg(1) {
        Some(other) if !matches!(other, DexValue::Null | DexValue::Int(0)) => {
            let k = call.value_identity_key(other);
            call.vm()
                .framework()
                .graphics
                .borrow()
                .matrix_values
                .get(&k)
                .cloned()
                .unwrap_or_else(crate::framework::state::AndroidMatrixState::identity)
                .values
        }
        _ => crate::framework::state::AndroidMatrixState::identity().values,
    };
    let key = call.value_identity_key(&receiver);
    let mut graphics = call.vm().framework().graphics.borrow_mut();
    let entry = graphics
        .matrix_values
        .entry(key)
        .or_insert_with(crate::framework::state::AndroidMatrixState::identity);
    entry.values = mat_mul(other_vals, entry.values);
    Ok(Some(DexExecutionResult::Int(1)))
}

// cite: frameworks-base Matrix.java#setConcat
fn set_concat(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0).cloned() else {
        return Ok(None);
    };
    let read_m = |arg: Option<&DexValue>| match arg {
        Some(m) if !matches!(m, DexValue::Null | DexValue::Int(0)) => {
            let k = call.value_identity_key(m);
            call.vm()
                .framework()
                .graphics
                .borrow()
                .matrix_values
                .get(&k)
                .cloned()
                .unwrap_or_else(crate::framework::state::AndroidMatrixState::identity)
                .values
        }
        _ => crate::framework::state::AndroidMatrixState::identity().values,
    };
    let a = read_m(call.arg(1));
    let b = read_m(call.arg(2));
    let key = call.value_identity_key(&receiver);
    call.vm()
        .framework()
        .graphics
        .borrow_mut()
        .matrix_values
        .insert(
            key,
            crate::framework::state::AndroidMatrixState {
                values: mat_mul(a, b),
            },
        );
    Ok(Some(DexExecutionResult::Int(1)))
}

// cite: frameworks-base Matrix.java#setPolyToPoly
fn set_poly_to_poly(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(
        [receiver, src_arr, DexValue::Int(src_index), dst_arr, DexValue::Int(dst_index), DexValue::Int(point_count)],
    ) = call.args()
    else {
        return Ok(None);
    };
    let point_count = *point_count;
    if !(0..=4).contains(&point_count) {
        let ex = call.alloc_object("Ljava/lang/IllegalArgumentException;");
        return Ok(Some(DexExecutionResult::Throw(ex)));
    }
    let src_index = *src_index;
    let dst_index = *dst_index;
    if src_index < 0 || dst_index < 0 {
        let ex = call.alloc_object("Ljava/lang/ArrayIndexOutOfBoundsException;");
        return Ok(Some(DexExecutionResult::Throw(ex)));
    }
    let receiver = receiver.clone();
    let count = point_count as usize;
    let Some(src_vec) = call.vm().array_to_vec(src_arr) else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };
    let Some(dst_vec) = call.vm().array_to_vec(dst_arr) else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };
    let si = src_index as usize;
    let di = dst_index as usize;
    if si + count * 2 > src_vec.len() || di + count * 2 > dst_vec.len() {
        let ex = call.alloc_object("Ljava/lang/ArrayIndexOutOfBoundsException;");
        return Ok(Some(DexExecutionResult::Throw(ex)));
    }
    let mut src_pts = Vec::with_capacity(count);
    let mut dst_pts = Vec::with_capacity(count);
    for i in 0..count {
        let sx = float_arg(src_vec.get(si + i * 2));
        let sy = float_arg(src_vec.get(si + i * 2 + 1));
        let dx = float_arg(dst_vec.get(di + i * 2));
        let dy = float_arg(dst_vec.get(di + i * 2 + 1));
        src_pts.push(skia_safe::Point::new(sx, sy));
        dst_pts.push(skia_safe::Point::new(dx, dy));
    }
    let Some(sk_m) = skia_safe::Matrix::from_poly_to_poly(&src_pts, &dst_pts) else {
        return Ok(Some(DexExecutionResult::Int(0)));
    };
    let values = values_from_skia_matrix(&sk_m);
    let key = call.value_identity_key(&receiver);
    call.vm()
        .framework()
        .graphics
        .borrow_mut()
        .matrix_values
        .insert(key, crate::framework::state::AndroidMatrixState { values });
    Ok(Some(DexExecutionResult::Int(1)))
}

fn map_pairs(call: &mut FrameworkCall<'_>, receiver: &DexValue, dst: &DexValue, src: &DexValue, vectors: bool) -> Option<()> {
    let key = call.value_identity_key(receiver);
    let values = call
        .vm()
        .framework()
        .graphics
        .borrow()
        .matrix_values
        .get(&key)
        .cloned()
        .unwrap_or_else(crate::framework::state::AndroidMatrixState::identity)
        .values;
    let sk_m = skia_matrix_from_values(&values);
    let src_vec = call.vm().array_to_vec(src)?;
    let dst_len = call.vm().array_len(dst)?;
    let pairs = src_vec.len().min(dst_len) / 2;
    let mut pts = Vec::with_capacity(pairs);
    for i in 0..pairs {
        pts.push(skia_safe::Point::new(
            float_arg(src_vec.get(i * 2)),
            float_arg(src_vec.get(i * 2 + 1)),
        ));
    }
    let mut out = vec![skia_safe::Point::default(); pairs];
    if vectors {
        sk_m.map_vectors(&mut out, &pts);
    } else {
        sk_m.map_points(&mut out, &pts);
    }
    for (i, pt) in out.iter().enumerate() {
        call.vm().array_set(dst, i * 2, DexValue::Float(pt.x));
        call.vm().array_set(dst, i * 2 + 1, DexValue::Float(pt.y));
    }
    Some(())
}

// cite: frameworks-base Matrix.java#mapPoints
fn map_points_in_place(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, pts]) = call.args() else {
        return Ok(None);
    };
    let (receiver, pts) = (receiver.clone(), pts.clone());
    Ok(map_pairs(call, &receiver, &pts, &pts, false).map(|()| DexExecutionResult::Void))
}

// cite: frameworks-base Matrix.java#mapPoints
fn map_points_dst_src(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, dst, src]) = call.args() else {
        return Ok(None);
    };
    let (receiver, dst, src) = (receiver.clone(), dst.clone(), src.clone());
    Ok(map_pairs(call, &receiver, &dst, &src, false).map(|()| DexExecutionResult::Void))
}

// cite: frameworks-base Matrix.java#mapVectors
fn map_vectors_in_place(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, vecs]) = call.args() else {
        return Ok(None);
    };
    let (receiver, vecs) = (receiver.clone(), vecs.clone());
    Ok(map_pairs(call, &receiver, &vecs, &vecs, true).map(|()| DexExecutionResult::Void))
}

// cite: frameworks-base Matrix.java#mapVectors
fn map_vectors_dst_src(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, dst, src]) = call.args() else {
        return Ok(None);
    };
    let (receiver, dst, src) = (receiver.clone(), dst.clone(), src.clone());
    Ok(map_pairs(call, &receiver, &dst, &src, true).map(|()| DexExecutionResult::Void))
}
